use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use futures::StreamExt as _;
use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::{
    ActiveTheme, IconName,
    button::{Button, ButtonVariants as _},
    dialog::{Dialog, DialogButtonProps},
    h_flex,
    input::{Input, InputState},
    resizable::{ResizableState, resizable_panel, v_resizable},
    table::{Column, DataTable, TableDelegate, TableState},
    v_flex, *,
};

use crate::{
    components::console::{results_fallback::results_fallback, results_header::results_header},
    db::{self, Db},
    lsp::{
        client::{LspClient, LspNotification, apply_text_edits},
        local_completions::{LocalCompletionProvider, SchemaCache},
        providers::PostgresLspHoverProvider,
    },
    models::{AppSettings, Connection, QueryOutcome},
    pg,
};

gpui::actions!(puffin, [RunQuery, FormatSql]);

pub enum ConsoleEvent {
    QueryExecuted,
    SaveToCollection { name: String, sql: String },
}

impl EventEmitter<ConsoleEvent> for ConsolePage {}

pub struct QueryResultDelegate {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub visible_count: usize,
    pub loading: bool,
}

impl TableDelegate for QueryResultDelegate {
    fn columns_count(&self, _cx: &App) -> usize {
        if self.columns.is_empty() {
            0
        } else {
            self.columns.len() + 1
        }
    }

    fn rows_count(&self, _cx: &App) -> usize {
        self.visible_count
    }

    fn column(&self, col_ix: usize, _cx: &App) -> Column {
        if col_ix == 0 {
            return Column::new("#", "#")
                .width(px(48.))
                .resizable(true)
                .min_width(px(32.))
                .max_width(px(80.))
                .movable(false)
                .selectable(false)
                .p_0();
        }
        Column::new(
            self.columns[col_ix - 1].clone(),
            self.columns[col_ix - 1].clone(),
        )
        .resizable(true)
        .movable(false)
        .p_0()
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let name = if col_ix == 0 {
            "#".to_string()
        } else {
            self.columns.get(col_ix - 1).cloned().unwrap_or_default()
        };

        div()
            .w_full()
            .h_full()
            .flex()
            .items_center()
            .pl(px(8.))
            .text_xs()
            .text_color(cx.theme().table_head_foreground)
            .truncate()
            .child(name)
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let (text, is_row_num, is_null, is_unsupported) = if col_ix == 0 {
            (format!("{}", row_ix + 1), true, false, false)
        } else {
            let cell = self
                .rows
                .get(row_ix)
                .and_then(|r| r.get(col_ix - 1))
                .cloned()
                .unwrap_or_default();
            let is_null = cell == "NULL";
            let is_unsupported = cell == "[NOT SUPPORTED]";
            (cell, false, is_null, is_unsupported)
        };

        let color = if is_row_num || is_null || is_unsupported {
            cx.theme().muted_foreground
        } else {
            cx.theme().foreground
        };

        div()
            .w_full()
            .h_full()
            .border_r_1()
            .border_color(cx.theme().border.opacity(0.3))
            .flex()
            .items_center()
            .pl(px(8.))
            .pr(px(7.))
            .py(px(4.))
            .text_xs()
            .text_color(color)
            .truncate()
            .when(is_null, |el| el.italic())
            .when(is_unsupported, |el| el.italic())
            .child(text)
    }

    fn has_more(&self, _cx: &App) -> bool {
        self.visible_count < self.rows.len()
    }

    fn load_more(&mut self, _window: &mut Window, cx: &mut Context<TableState<Self>>) {
        self.visible_count = (self.visible_count + 200).min(self.rows.len());
        cx.notify();
    }

    fn loading(&self, _cx: &App) -> bool {
        self.loading
    }
}

pub struct ConsolePage {
    pub editor_state: Entity<InputState>,
    resizable_state: Entity<ResizableState>,
    result_state: Entity<TableState<QueryResultDelegate>>,
    save_name_input: Entity<InputState>,
    pub outcome: Option<QueryOutcome>,
    pub is_loading: bool,
    pub active_connection: Option<Connection>,
    pub db: Db,
    pub settings: AppSettings,
    pub pending_text: Option<String>,
    pub pending_format: Option<String>,
    lsp_client: Option<Arc<LspClient>>,
    doc_version: u64,
    schema_cache: Arc<std::sync::RwLock<SchemaCache>>,
}

impl ConsolePage {
    pub fn new(db: Db, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let editor_state = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .code_editor("sql")
                .line_number(true)
        });
        let save_name_input = cx.new(|cx| InputState::new(window, cx).placeholder("Query name…"));
        let delegate = QueryResultDelegate {
            columns: vec![],
            rows: vec![],
            visible_count: 0,
            loading: false,
        };
        let result_state = cx.new(|cx| TableState::new(delegate, window, cx));
        let settings = db::load_settings(&db).unwrap_or_default();

        // Shared schema cache — populated when a connection is active
        let schema_cache = Arc::new(std::sync::RwLock::new(SchemaCache::default()));

        // Attach local completion provider immediately (keywords always work)
        editor_state.update(cx, |state, _| {
            state.lsp.completion_provider =
                Some(Rc::new(LocalCompletionProvider::new(Arc::clone(&schema_cache))));
        });

        // Forward editor content changes to the LSP server
        cx.observe(&editor_state, |this, _, cx| {
            if let Some(client) = &this.lsp_client {
                let text = this.editor_state.read(cx).value().to_string();
                this.doc_version += 1;
                client.did_change(this.doc_version, &text);
            }
        })
        .detach();

        Self {
            editor_state,
            resizable_state: cx.new(|_| ResizableState::default()),
            result_state,
            save_name_input,
            outcome: None,
            is_loading: false,
            active_connection: None,
            db,
            settings,
            pending_text: None,
            pending_format: None,
            lsp_client: None,
            doc_version: 1,
            schema_cache,
        }
    }

    pub fn set_active_connection(&mut self, conn: Option<Connection>, cx: &mut Context<Self>) {
        // Shut down previous LSP if any
        if let Some(old) = self.lsp_client.take() {
            old.shutdown();
        }

        self.active_connection = conn.clone();

        // Clear stale schema from the previous connection
        if let Ok(mut cache) = self.schema_cache.write() {
            *cache = SchemaCache::default();
        }

        match conn {
            Some(ref c) => {
                // Refresh the local completion schema in the background
                let bg_conn = c.clone();
                let cache_handle = Arc::clone(&self.schema_cache);
                cx.background_executor()
                    .spawn(async move {
                        if let Ok(schema) = SchemaCache::fetch(&bg_conn) {
                            if let Ok(mut guard) = cache_handle.write() {
                                *guard = schema;
                            }
                        }
                    })
                    .detach();

                // Attempt to start the external LSP (hover + diagnostics + formatting)
                let db_url = c.conn_url();
                let initial_text = self.editor_state.read(cx).value().to_string();

                match LspClient::start(&db_url) {
                    Ok((client, notification_rx)) => {
                        let client = Arc::new(client);
                        client.did_open(&initial_text);

                        // LSP provides hover and diagnostics; local provider handles completions
                        let hover = Rc::new(PostgresLspHoverProvider {
                            client: Arc::clone(&client),
                        });
                        self.editor_state.update(cx, |state, _| {
                            state.lsp.hover_provider = Some(hover);
                        });

                        // Forward diagnostics from LSP into the editor
                        let editor = self.editor_state.clone();
                        cx.spawn(async move |_this, cx| {
                            let mut rx = notification_rx;
                            while let Some(notif) = rx.next().await {
                                let LspNotification::Diagnostics(diags) = notif;
                                editor.update(cx, |state, cx| {
                                    if let Some(set) = state.diagnostics_mut() {
                                        set.clear();
                                        for d in diags {
                                            set.push(d);
                                        }
                                    }
                                    cx.notify();
                                });
                            }
                        })
                        .detach();

                        self.lsp_client = Some(client);
                    }
                    Err(_) => {
                        // LSP binary not available — completions still work via local provider
                        self.editor_state.update(cx, |state, _| {
                            state.lsp.hover_provider = None;
                        });
                    }
                }
            }
            None => {
                self.editor_state.update(cx, |state, _| {
                    state.lsp.hover_provider = None;
                });
            }
        }
    }

    pub fn set_pending_text(&mut self, text: String) {
        self.pending_text = Some(text);
    }

    pub fn update_settings(&mut self, settings: AppSettings) {
        self.settings = settings;
    }

    fn run_query(&mut self, _: &RunQuery, _window: &mut Window, cx: &mut Context<Self>) {
        let conn = match &self.active_connection {
            Some(c) => c.clone(),
            None => {
                self.outcome = Some(QueryOutcome::Error(
                    "No active connection. Please connect to a database first.".into(),
                ));
                cx.notify();
                return;
            }
        };
        let sql = self
            .editor_state
            .read(cx)
            .value()
            .to_string()
            .trim()
            .to_string();
        if sql.is_empty() {
            return;
        }
        self.is_loading = true;
        self.outcome = None;
        cx.notify();

        let db = self.db.clone();
        let settings = self.settings.clone();
        let sql_for_hist = sql.clone();

        cx.spawn(async move |this, cx| {
            let start = Instant::now();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    let result = pg::run_query(&conn, &sql);
                    // Always record to history (success or error)
                    db::insert_history(&db, &sql_for_hist).ok();
                    db::prune_history(
                        &db,
                        settings.history_max_count,
                        settings.history_retention_days,
                    )
                    .ok();
                    result
                })
                .await;
            let _ = start.elapsed();

            this.update(cx, |page, cx| {
                page.is_loading = false;
                match &outcome {
                    QueryOutcome::Results(r) => {
                        let cols = r.columns.clone();
                        let rows = r.rows.clone();
                        let initial_visible = 200.min(rows.len());
                        page.result_state.update(cx, |state, cx| {
                            state.delegate_mut().columns = cols;
                            state.delegate_mut().rows = rows;
                            state.delegate_mut().visible_count = initial_visible;
                            state.delegate_mut().loading = false;
                            state.refresh(cx);
                        });
                    }
                    _ => {
                        page.result_state.update(cx, |state, cx| {
                            state.delegate_mut().columns = vec![];
                            state.delegate_mut().rows = vec![];
                            state.delegate_mut().visible_count = 0;
                            state.delegate_mut().loading = false;
                            state.refresh(cx);
                        });
                    }
                }
                page.outcome = Some(outcome);
                cx.emit(ConsoleEvent::QueryExecuted);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn format_sql(&mut self, _: &FormatSql, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(client) = &self.lsp_client else {
            return;
        };
        let client = Arc::clone(client);
        let current = self.editor_state.read(cx).value().to_string();
        if current.trim().is_empty() {
            return;
        }

        cx.spawn(async move |this, cx| {
            let edits = client.formatting().await;
            if edits.is_empty() {
                return;
            }
            let formatted = apply_text_edits(&current, &edits);
            this.update(cx, |page, cx| {
                page.pending_format = Some(formatted);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Render for ConsolePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Apply any pending text (set by copy-to-console from history/collection)
        if let Some(text) = self.pending_text.take() {
            self.editor_state
                .update(cx, |s, cx| s.set_value(text, window, cx));
        }
        // Apply LSP-formatted text
        if let Some(text) = self.pending_format.take() {
            self.editor_state
                .update(cx, |s, cx| s.set_value(text, window, cx));
        }

        let outcome = self.outcome.clone();
        let is_loading = self.is_loading;
        let result_state = self.result_state.clone();
        let save_input = self.save_name_input.clone();
        let save_input_weak = self.save_name_input.downgrade();
        let console_weak = cx.weak_entity();

        let has_results = matches!(&self.outcome, Some(QueryOutcome::Results(_)));
        let conn_name = self
            .active_connection
            .as_ref()
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "No active connection".into());
        let is_connected = self.active_connection.is_some();

        let copy_btn: Option<AnyElement> = if let Some(QueryOutcome::Results(r)) = &self.outcome {
            let csv = build_csv(&r.columns, &r.rows);
            Some(
                Button::new("btn-copy-results")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Copy)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(csv.clone()));
                    }))
                    .into_any_element(),
            )
        } else {
            None
        };

        v_flex()
            .size_full()
            .on_action(cx.listener(Self::run_query))
            .on_action(cx.listener(Self::format_sql))
            .child(
                // Toolbar
                h_flex()
                    .px_4()
                    .py_2()
                    .gap_2()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().background)
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(cx.theme().foreground)
                            .child("SQL Console"),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("btn-format")
                            .ghost()
                            .small()
                            .icon(IconName::Settings2)
                            .label("Format")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.format_sql(&FormatSql, window, cx);
                            })),
                    )
                    .child(
                        Dialog::new(cx)
                            .trigger(
                                Button::new("btn-save-trigger")
                                    .ghost()
                                    .small()
                                    .icon(IconName::BookOpen)
                                    .label("Save"),
                            )
                            .title("Save Query")
                            .content({
                                let save_input = save_input.clone();
                                move |content, _, _| {
                                    content.child(
                                        v_flex()
                                            .p_4()
                                            .gap_2()
                                            .child(div().text_sm().child("Query name"))
                                            .child(Input::new(&save_input)),
                                    )
                                }
                            })
                            .button_props(DialogButtonProps::default().ok_text("Save"))
                            .on_ok(move |_, _, cx| {
                                let name = save_input_weak
                                    .upgrade()
                                    .map(|e| e.read(cx).value().to_string())
                                    .unwrap_or_default();
                                if !name.is_empty() {
                                    console_weak
                                        .update(cx, |page, cx| {
                                            let sql =
                                                page.editor_state.read(cx).value().to_string();
                                            cx.emit(ConsoleEvent::SaveToCollection { name, sql });
                                        })
                                        .ok();
                                }
                                true
                            }),
                    )
                    .child(
                        Button::new("btn-run")
                            .primary()
                            .small()
                            .icon(IconName::Play)
                            .label("Run")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.run_query(&RunQuery, window, cx);
                            })),
                    )
                    .child(
                        Button::new("btn-clear")
                            .ghost()
                            .small()
                            .icon(IconName::Close)
                            .label("Clear")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.editor_state
                                    .update(cx, |s, cx| s.set_value("", window, cx));
                                this.outcome = None;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div().flex_1().min_h_0().child(
                    v_resizable("console-split")
                        .with_state(&self.resizable_state)
                        .child(
                            resizable_panel().size(px(300.)).child(
                                Input::new(&self.editor_state)
                                    .h_full()
                                    .appearance(false)
                                    .px_0(),
                            ),
                        )
                        .child(
                            resizable_panel().bg(cx.theme().background).child(
                                v_flex()
                                    .size_full()
                                    .child(results_header(&outcome, is_loading, copy_btn, cx))
                                    .child(if has_results && !is_loading {
                                        div()
                                            .flex_1()
                                            .min_h_0()
                                            .child(DataTable::new(&result_state).bordered(false))
                                            .into_any_element()
                                    } else {
                                        results_fallback(&outcome, is_loading, cx)
                                            .into_any_element()
                                    }),
                            ),
                        ),
                ),
            )
            .child(
                // Status bar
                h_flex()
                    .h(px(28.))
                    .px_4()
                    .flex_shrink_0()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().background)
                    .gap_2()
                    .child(div().size_2().rounded_full().bg(if is_connected {
                        cx.theme().primary
                    } else {
                        cx.theme().muted_foreground
                    }))
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(conn_name),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child("PostgreSQL"),
                    ),
            )
    }
}

fn build_csv(columns: &[String], rows: &[Vec<String>]) -> String {
    let escape = |s: &str| -> String {
        if s.contains(',') || s.contains('"') || s.contains('\n') {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    };

    let mut out = columns
        .iter()
        .map(|c| escape(c))
        .collect::<Vec<_>>()
        .join(",");
    out.push('\n');
    for row in rows {
        out.push_str(&row.iter().map(|c| escape(c)).collect::<Vec<_>>().join(","));
        out.push('\n');
    }
    out
}
