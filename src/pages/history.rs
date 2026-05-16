use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::{
    ActiveTheme, IconName, StyledExt,
    button::{Button, ButtonVariants as _},
    dialog::{Dialog, DialogButtonProps},
    h_flex, v_flex,
    input::InputState,
    *,
};

use crate::{
    components::history::{
        history_list_item::history_list_item,
        history_preview::history_preview,
    },
    db::{self, Db},
    models::{AppSettings, HistoryEntry},
};

pub enum HistoryEvent {
    CopyToConsole(String),
}

impl EventEmitter<HistoryEvent> for HistoryPage {}

pub struct HistoryPage {
    pub db: Db,
    pub entries: Vec<HistoryEntry>,
    pub selected: Option<usize>,
    pub settings: AppSettings,
    preview_input: Entity<InputState>,
}

impl HistoryPage {
    pub fn new(db: Db, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = db::load_settings(&db).unwrap_or_default();
        let entries = db::list_history(&db, settings.history_max_count).unwrap_or_default();
        let preview_input = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .placeholder("Select a query to preview it")
        });
        Self { db, entries, selected: None, settings, preview_input }
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.entries =
            db::list_history(&self.db, self.settings.history_max_count).unwrap_or_default();
        if let Some(sel) = self.selected {
            if sel >= self.entries.len() {
                self.selected = None;
            }
        }
        cx.notify();
    }

    pub fn update_settings(&mut self, settings: AppSettings, cx: &mut Context<Self>) {
        self.settings = settings;
        self.reload(cx);
    }

    pub fn select(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.selected = Some(index);
        if let Some(entry) = self.entries.get(index) {
            let sql = entry.sql.clone();
            self.preview_input
                .update(cx, |s, cx| s.set_value(sql, window, cx));
        }
        cx.notify();
    }

    pub fn delete(&mut self, id: i64, cx: &mut Context<Self>) {
        let db = self.db.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move { db::delete_history_entry(&db, id) })
                .await
                .ok();
            this.update(cx, |page, cx| page.reload(cx)).ok();
        })
        .detach();
    }

    fn clear_all(&mut self, cx: &mut Context<Self>) {
        let db = self.db.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move { db::clear_history(&db) })
                .await
                .ok();
            this.update(cx, |page, cx| {
                page.selected = None;
                page.reload(cx);
            })
            .ok();
        })
        .detach();
    }
}

impl Render for HistoryPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries: Vec<_> = self.entries.iter().cloned().enumerate().collect();
        let selected = self.selected;
        let preview = self.preview_input.clone();
        let is_empty = entries.is_empty();
        let count = entries.len();
        let has_entries = !is_empty;

        let weak = cx.weak_entity();

        h_flex()
            .size_full()
            .child(
                // Left: list
                v_flex()
                    .w(px(300.))
                    .flex_shrink_0()
                    .h_full()
                    .border_r_1()
                    .border_color(cx.theme().border)
                    .child(
                        h_flex()
                            .px_4()
                            .py_3()
                            .border_b_1()
                            .border_color(cx.theme().border)
                            .items_center()
                            .justify_between()
                            .bg(cx.theme().background)
                            .child(
                                div()
                                    .text_sm()
                                    .font_semibold()
                                    .text_color(cx.theme().foreground)
                                    .child("History"),
                            )
                            .child(
                                h_flex().gap_2()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(format!("{count} queries")),
                                    )
                                    .when(has_entries, |el| {
                                        el.child(
                                            Dialog::new(cx)
                                                .trigger(
                                                    Button::new("clear-all-btn")
                                                        .ghost()
                                                        .xsmall()
                                                        .icon(IconName::Delete)
                                                        .label("Clear All"),
                                                )
                                                .title("Clear History")
                                                .content(|content, _, _| {
                                                    content.child(
                                                        div()
                                                            .p_4()
                                                            .child("Are you sure you want to clear all query history?"),
                                                    )
                                                })
                                                .button_props(
                                                    DialogButtonProps::default()
                                                        .ok_text("Clear All"),
                                                )
                                                .on_ok(move |_, _, cx| {
                                                    weak.update(cx, |page, cx| page.clear_all(cx)).ok();
                                                    true
                                                }),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .id("history-list-scroll")
                            .flex_1()
                            .overflow_y_scroll()
                            .child(
                                v_flex()
                                    .when(is_empty, |el| {
                                        el.child(
                                            v_flex()
                                                .items_center()
                                                .justify_center()
                                                .gap_2()
                                                .mt_12()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .size_12()
                                                        .rounded_full()
                                                        .bg(cx.theme().muted)
                                                        .text_color(cx.theme().muted_foreground)
                                                        .child(IconName::LoaderCircle),
                                                )
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .text_color(cx.theme().muted_foreground)
                                                        .child("No query history"),
                                                ),
                                        )
                                    })
                                    .children(
                                        entries
                                            .iter()
                                            .map(|(i, entry)| {
                                                history_list_item(entry, selected == Some(*i), *i, cx)
                                            })
                                            .collect::<Vec<_>>(),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .child(history_preview(
                        selected.map(|i| &self.entries[i]),
                        &preview,
                        cx,
                    )),
            )
    }
}

