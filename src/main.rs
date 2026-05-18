use gpui::*;
use gpui_component::{Root, Theme, ThemeMode, h_flex};
use std::sync::Arc;
use std::time::Duration;

mod assets;
mod components;
mod db;
mod lsp;
mod models;
mod pages;
mod pg;

use pages::{
    Page,
    collection::CollectionPage,
    connections::{ConnectionsEvent, ConnectionsPage},
    console::{ConsoleEvent, ConsolePage},
    history::{HistoryEvent, HistoryPage},
    settings::SettingsPage,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

gpui::actions!(
    puffin,
    [
        ToggleSidebar,
        NavConsole,
        NavConnections,
        NavCollection,
        NavHistory,
        NavSettings,
    ]
);

pub struct PuffinApp {
    focus_handle: FocusHandle,
    active_page: Page,
    sidebar_collapsed: bool,
    sidebar_toggle_count: u32,
    console: Entity<ConsolePage>,
    connections: Entity<ConnectionsPage>,
    collection: Entity<CollectionPage>,
    history: Entity<HistoryPage>,
    settings: Entity<SettingsPage>,
    // Holds the pending debounced workspace-save task; replaced on every console change.
    save_task: Option<Task<()>>,
}

impl PuffinApp {
    fn new(db: db::Db, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);

        let console = cx.new(|cx| ConsolePage::new(db.clone(), window, cx));
        let connections = cx.new(|cx| ConnectionsPage::new(db.clone(), window, cx));
        let collection = cx.new(|cx| CollectionPage::new(db.clone(), window, cx));
        let history = cx.new(|cx| HistoryPage::new(db.clone(), window, cx));
        let settings = cx.new(|cx| SettingsPage::new(db.clone(), window, cx));

        // When active connection changes, propagate to console and persist immediately
        cx.subscribe(&connections, {
            let console = console.clone();
            let db = db.clone();
            move |_this, _, evt: &ConnectionsEvent, cx| {
                let ConnectionsEvent::ActiveConnectionChanged(conn) = evt;
                console.update(cx, |c, cx| c.set_active_connection(conn.clone(), cx));

                let active_id = conn.as_ref().map(|c| c.id);
                let db = db.clone();
                let editor = console.read(cx).editor_state.clone();
                let sql = editor.read(cx).value().to_string();
                cx.background_executor()
                    .spawn(async move { db::save_workspace(&db, active_id, &sql).ok() })
                    .detach();
            }
        })
        .detach();

        // Debounced save of console SQL on every keystroke (1 s after last change)
        // We observe the InputState directly because ConsolePage doesn't re-notify on typing.
        let editor_state = console.read(cx).editor_state.clone();
        cx.observe(&editor_state, {
            let connections = connections.clone();
            let db = db.clone();
            move |this, editor_entity, cx| {
                let db = db.clone();
                let active_id = connections.read(cx).active_id;
                let sql = editor_entity.read(cx).value().to_string();
                let executor = cx.background_executor().clone();
                this.save_task = Some(executor.spawn({
                    let executor = executor.clone();
                    async move {
                        executor.timer(Duration::from_secs(1)).await;
                        db::save_workspace(&db, active_id, &sql).ok();
                    }
                }));
            }
        })
        .detach();

        // When a query runs, reload history
        cx.subscribe(&console, {
            let history = history.clone();
            let collection = collection.clone();
            move |_this, _, evt: &ConsoleEvent, cx| match evt {
                ConsoleEvent::QueryExecuted => {
                    history.update(cx, |h, cx| h.reload(cx));
                }
                ConsoleEvent::SaveToCollection { name, sql } => {
                    collection.update(cx, |c, cx| c.add_entry(name.clone(), sql.clone(), cx));
                }
            }
        })
        .detach();

        // Copy from collection to console
        cx.subscribe(&collection, {
            let console = console.clone();
            move |this, _, evt: &pages::collection::CollectionEvent, cx| {
                let pages::collection::CollectionEvent::CopyToConsole(sql) = evt;
                console.update(cx, |c, _| c.set_pending_text(sql.clone()));
                this.active_page = Page::Console;
                cx.notify();
            }
        })
        .detach();

        // Copy from history to console
        cx.subscribe(&history, {
            let console = console.clone();
            move |this, _, evt: &HistoryEvent, cx| {
                let HistoryEvent::CopyToConsole(sql) = evt;
                console.update(cx, |c, _| c.set_pending_text(sql.clone()));
                this.active_page = Page::Console;
                cx.notify();
            }
        })
        .detach();

        // When settings change, propagate to console and history
        cx.subscribe(&settings, {
            let console = console.clone();
            let history = history.clone();
            move |_this, _, evt: &pages::settings::SettingsEvent, cx| {
                let pages::settings::SettingsEvent::SettingsChanged(s) = evt;
                console.update(cx, |c, _| c.update_settings(s.clone()));
                history.update(cx, |h, cx| h.update_settings(s.clone(), cx));
            }
        })
        .detach();

        // Restore last workspace (console SQL + active connection)
        let (saved_conn_id, saved_sql) = db::load_workspace(&db).unwrap_or_default();
        if !saved_sql.is_empty() {
            console.update(cx, |p, _| p.set_pending_text(saved_sql));
        }
        if let Some(id) = saved_conn_id {
            let saved_conn = connections.read(cx).connections.iter().find(|c| c.id == id).cloned();
            if let Some(conn) = saved_conn {
                connections.update(cx, |p, _| p.active_id = Some(id));
                console.update(cx, |p, cx| p.set_active_connection(Some(conn), cx));
            }
        }

        // Save workspace state on quit (fallback for changes within the last debounce window)
        cx.on_app_quit(|this, cx| {
            let db = this.connections.read(cx).db.clone();
            let active_id = this.connections.read(cx).active_id;
            let editor = this.console.read(cx).editor_state.clone();
            let sql = editor.read(cx).value().to_string();
            async move {
                db::save_workspace(&db, active_id, &sql).ok();
            }
        })
        .detach();

        Self {
            focus_handle,
            active_page: Page::Console,
            sidebar_collapsed: false,
            sidebar_toggle_count: 0,
            console,
            connections,
            collection,
            history,
            settings,
            save_task: None,
        }
    }

    fn on_toggle_sidebar(&mut self, _: &ToggleSidebar, _: &mut Window, cx: &mut Context<Self>) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        self.sidebar_toggle_count += 1;
        cx.notify();
    }

    fn nav(&mut self, page: Page, cx: &mut Context<Self>) {
        self.active_page = page;
        cx.notify();
    }
}

impl Render for PuffinApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let active = self.active_page;
        let collapsed = self.sidebar_collapsed;

        h_flex()
            .id("app-root")
            .size_full()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::on_toggle_sidebar))
            .on_action(cx.listener(|this, _: &NavConsole, _, cx| this.nav(Page::Console, cx)))
            .on_action(
                cx.listener(|this, _: &NavConnections, _, cx| this.nav(Page::Connections, cx)),
            )
            .on_action(cx.listener(|this, _: &NavCollection, _, cx| this.nav(Page::Collection, cx)))
            .on_action(cx.listener(|this, _: &NavHistory, _, cx| this.nav(Page::History, cx)))
            .on_action(cx.listener(|this, _: &NavSettings, _, cx| this.nav(Page::Settings, cx)))
            .child(components::navbar::render_navbar(
                active,
                collapsed,
                self.sidebar_toggle_count,
                cx,
            ))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .overflow_hidden()
                    .child(match active {
                        Page::Console => self.console.clone().into_any_element(),
                        Page::Connections => self.connections.clone().into_any_element(),
                        Page::Collection => self.collection.clone().into_any_element(),
                        Page::History => self.history.clone().into_any_element(),
                        Page::Settings => self.settings.clone().into_any_element(),
                    }),
            )
    }
}

fn apply_puffin_theme(cx: &mut App) {
    let bg = hsla(0.622, 0.714, 0.041, 0.55);
    let bg2 = hsla(0.617, 0.470, 0.110, 0.82);
    let surface = hsla(0.603, 0.330, 0.170, 0.85);
    let surface2 = hsla(0.597, 0.250, 0.270, 0.90);
    let fg_dim = hsla(0.597, 0.160, 0.350, 1.0);
    let fg_mid = hsla(0.606, 0.110, 0.650, 1.0);
    let fg = hsla(0.611, 0.140, 0.930, 1.0);
    let pure_white: Hsla = hsla(0.0, 0.0, 1.0, 1.0);

    let emerald = hsla(0.444, 0.840, 0.394, 1.0);
    let emerald_hover = hsla(0.447, 0.950, 0.300, 1.0);
    let emerald_active = hsla(0.453, 0.940, 0.240, 1.0);
    let emerald_dim = hsla(0.444, 0.840, 0.394, 0.1);
    let emerald_dim2 = hsla(0.444, 0.840, 0.394, 0.2);
    let emerald_light = hsla(0.439, 0.640, 0.520, 1.0);

    let transparent = Hsla::transparent_black();

    let t = Theme::global_mut(cx);

    t.font_family = "JetBrainsMono Nerd Font".into();
    t.mono_font_family = "JetBrainsMono Nerd Font".into();

    t.background = bg;
    t.foreground = fg;
    t.border = surface;
    t.input = transparent;
    t.muted = surface;
    t.muted_foreground = fg_dim;
    t.caret = emerald;
    t.ring = transparent;
    t.selection = emerald_dim2;

    t.primary = emerald;
    t.primary_hover = emerald_hover;
    t.primary_active = emerald_active;
    t.primary_foreground = pure_white;
    t.button_primary = emerald;
    t.button_primary_hover = emerald_hover;
    t.button_primary_active = emerald_active;
    t.button_primary_foreground = pure_white;

    t.secondary = surface;
    t.secondary_hover = surface2;
    t.secondary_active = surface2;
    t.secondary_foreground = fg_mid;

    t.accent = emerald_dim2;
    t.accent_foreground = emerald;

    t.sidebar = bg;
    t.sidebar_border = surface;
    t.sidebar_foreground = fg_mid;
    t.sidebar_accent = transparent;
    t.sidebar_accent_foreground = emerald;
    t.sidebar_primary = emerald;
    t.sidebar_primary_foreground = pure_white;

    t.popover = bg2;
    t.popover_foreground = fg;

    t.colors.list = bg;
    t.colors.list_hover = surface;
    t.colors.list_active = emerald_dim;
    t.colors.list_active_border = emerald;
    t.colors.list_even = transparent;
    t.colors.list_head = bg2;

    t.table = transparent;
    t.table_hover = surface;
    t.table_active = emerald_dim;
    t.table_active_border = emerald;
    t.table_even = transparent;
    t.table_head = transparent;
    t.table_head_foreground = fg_dim;
    t.table_row_border = surface;

    t.tab = bg;
    t.tab_bar = bg;
    t.tab_active = surface;
    t.tab_active_foreground = fg;
    t.tab_foreground = fg_dim;

    t.scrollbar = transparent;
    t.scrollbar_thumb = surface2;
    t.scrollbar_thumb_hover = fg_dim;

    t.title_bar = bg;
    t.title_bar_border = surface;

    t.link = emerald_light;
    t.link_hover = emerald;
    t.link_active = emerald_active;

    t.overlay = hsla(0.0, 0.0, 0.0, 0.5);
    t.window_border = surface;
    t.drag_border = emerald;
    t.drop_target = emerald_dim;

    let ht = Arc::make_mut(&mut t.highlight_theme);
    ht.style.editor_background = Some(transparent);
    ht.style.editor_active_line = None;
    ht.style.editor_active_line_number = None;
}

fn main() {
    let db_path = dirs::data_local_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("puffin")
        .join("puffin.db");

    let db = db::open(&db_path).expect("Failed to open SQLite database");
    db::migrate(&db).expect("Failed to run database migrations");

    gpui_platform::application()
        .with_assets(assets::Assets)
        .run(move |cx| {
            gpui_component::init(cx);
            Theme::change(ThemeMode::Dark, None, cx);
            apply_puffin_theme(cx);

            cx.bind_keys([
                KeyBinding::new("ctrl-b", ToggleSidebar, None),
                KeyBinding::new("ctrl-shift-e", NavConsole, None),
                KeyBinding::new("ctrl-shift-d", NavConnections, None),
                KeyBinding::new("ctrl-shift-c", NavCollection, None),
                KeyBinding::new("ctrl-shift-x", NavHistory, None),
                KeyBinding::new("ctrl-shift-s", NavSettings, None),
                KeyBinding::new("ctrl-enter", pages::console::RunQuery, None),
                KeyBinding::new("ctrl-shift-f", pages::console::FormatSql, None),
            ]);

            let window_options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(size(px(1200.), px(800.)), cx)),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("Puffin")),
                    appears_transparent: true,
                    ..Default::default()
                }),
                window_background: WindowBackgroundAppearance::Blurred,
                ..Default::default()
            };

            let db = db.clone();
            cx.spawn(async move |cx| {
                cx.open_window(window_options, |window, cx| {
                    let view = cx.new(|cx| PuffinApp::new(db, window, cx));
                    cx.new(|cx| Root::new(view, window, cx))
                })
                .expect("Failed to open window");
            })
            .detach();
        });
}
