use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::{
    IconName, Sizable, StyledExt,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex,
    input::InputState,
};

use crate::{
    components::connections::{
        connection_card::connection_card,
        connection_form::{connection_form, connections_empty_state},
    },
    db::{self, Db},
    models::{Connection, NewConnection},
};

pub struct ConnectionFormState {
    pub name: Entity<InputState>,
    pub grp: Entity<InputState>,
    pub host: Entity<InputState>,
    pub port: Entity<InputState>,
    pub database: Entity<InputState>,
    pub username: Entity<InputState>,
    pub password: Entity<InputState>,
}

impl ConnectionFormState {
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            name:     cx.new(|cx| InputState::new(window, cx).placeholder("e.g. Production")),
            grp:      cx.new(|cx| InputState::new(window, cx).placeholder("e.g. Capybara")),
            host:     cx.new(|cx| InputState::new(window, cx).placeholder("localhost or domain")),
            port:     cx.new(|cx| InputState::new(window, cx).default_value("5432")),
            database: cx.new(|cx| InputState::new(window, cx).placeholder("postgres")),
            username: cx.new(|cx| InputState::new(window, cx).placeholder("admin")),
            password: cx.new(|cx| InputState::new(window, cx).placeholder("••••••••").masked(true)),
        }
    }

    pub fn reset(&self, window: &mut Window, cx: &mut Context<ConnectionsPage>) {
        self.name.update(cx, |s, cx| s.set_value("", window, cx));
        self.grp.update(cx, |s, cx| s.set_value("", window, cx));
        self.host.update(cx, |s, cx| s.set_value("", window, cx));
        self.port.update(cx, |s, cx| s.set_value("5432", window, cx));
        self.database.update(cx, |s, cx| s.set_value("", window, cx));
        self.username.update(cx, |s, cx| s.set_value("", window, cx));
        self.password.update(cx, |s, cx| s.set_value("", window, cx));
    }

    pub fn to_new_connection(&self, cx: &App) -> NewConnection {
        NewConnection {
            name:     self.name.read(cx).value().to_string(),
            grp:      self.grp.read(cx).value().to_string(),
            host:     self.host.read(cx).value().to_string(),
            port:     self.port.read(cx).value().to_string().parse().unwrap_or(5432),
            database: self.database.read(cx).value().to_string(),
            username: self.username.read(cx).value().to_string(),
            password: self.password.read(cx).value().to_string(),
            color:    "#6366f1".into(),
        }
    }
}

pub enum ConnectionsEvent {
    ActiveConnectionChanged(Option<Connection>),
}

impl EventEmitter<ConnectionsEvent> for ConnectionsPage {}

pub struct ConnectionsPage {
    pub db: Db,
    pub connections: Vec<Connection>,
    pub active_id: Option<i64>,
    pub show_form: bool,
    pub form: ConnectionFormState,
}

impl ConnectionsPage {
    pub fn new(db: Db, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let form = ConnectionFormState::new(window, cx);
        let connections = db::list_connections(&db).unwrap_or_default();
        Self { db, connections, active_id: None, show_form: false, form }
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.connections = db::list_connections(&self.db).unwrap_or_default();
        cx.notify();
    }

    pub fn connect(&mut self, id: i64, cx: &mut Context<Self>) {
        let conn = self.connections.iter().find(|c| c.id == id).cloned();
        self.active_id = conn.as_ref().map(|c| c.id);
        cx.emit(ConnectionsEvent::ActiveConnectionChanged(conn));
        cx.notify();
    }

    pub fn delete(&mut self, id: i64, cx: &mut Context<Self>) {
        let db = self.db.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move { db::delete_connection(&db, id) })
                .await
                .ok();
            this.update(cx, |page, cx| page.reload(cx)).ok();
        })
        .detach();
    }

    pub fn save_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let new_conn = self.form.to_new_connection(cx);
        if new_conn.name.is_empty() {
            return;
        }
        self.form.reset(window, cx);
        let db = self.db.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move { db::insert_connection(&db, &new_conn) })
                .await
                .ok();
            this.update(cx, |page, cx| {
                page.show_form = false;
                page.reload(cx);
            })
            .ok();
        })
        .detach();
    }
}

/// Groups connections by their `grp` field, preserving first-seen order.
/// Returns (group_name, [(global_index, &Connection)]) pairs.
fn grouped_connections(connections: &[Connection]) -> Vec<(String, Vec<(usize, &Connection)>)> {
    let mut groups: Vec<(String, Vec<(usize, &Connection)>)> = Vec::new();
    for (idx, conn) in connections.iter().enumerate() {
        let group = if conn.grp.is_empty() { "Ungrouped".to_string() } else { conn.grp.clone() };
        if let Some(entry) = groups.iter_mut().find(|(g, _)| g == &group) {
            entry.1.push((idx, conn));
        } else {
            groups.push((group, vec![(idx, conn)]));
        }
    }
    groups
}

impl Render for ConnectionsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let show_form = self.show_form;
        let f_name = self.form.name.clone();
        let f_grp  = self.form.grp.clone();
        let f_host = self.form.host.clone();
        let f_port = self.form.port.clone();
        let f_db   = self.form.database.clone();
        let f_user = self.form.username.clone();
        let f_pass = self.form.password.clone();
        let active_id = self.active_id;

        let groups = grouped_connections(&self.connections);
        let is_empty = self.connections.is_empty();

        let fg = hsla(0.611, 0.140, 0.930, 1.0);
        let fg_dim = hsla(0.597, 0.160, 0.350, 1.0);
        let muted_fg = hsla(0.606, 0.110, 0.650, 1.0);
        let border = hsla(0.603, 0.330, 0.170, 0.85);

        div()
            .id("connections-page")
            .size_full()
            .overflow_y_scroll()
            .child(
                v_flex()
                    .max_w(px(720.))
                    .mx_auto()
                    .px_8()
                    .py_8()
                    .gap_6()
                    // Page header
                    .child(
                        h_flex()
                            .justify_between()
                            .items_start()
                            .child(
                                v_flex()
                                    .gap(px(4.))
                                    .child(
                                        div()
                                            .text_xl()
                                            .font_semibold()
                                            .text_color(fg)
                                            .child("Database Connections"),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(muted_fg)
                                            .child("Manage your PostgreSQL connections"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .when(!show_form, |el| {
                                        el.child(
                                            Button::new("btn-new-conn")
                                                .primary()
                                                .small()
                                                .icon(IconName::Plus)
                                                .label("New Connection")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.show_form = true;
                                                    cx.notify();
                                                })),
                                        )
                                    })
                                    .when(show_form, |el| {
                                        el.child(
                                            Button::new("btn-cancel-conn")
                                                .ghost()
                                                .small()
                                                .label("Cancel")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.show_form = false;
                                                    cx.notify();
                                                })),
                                        )
                                    }),
                            ),
                    )
                    // New connection form
                    .when(show_form, |el| {
                        el.child(connection_form(
                            f_name, f_grp, f_host, f_port, f_db, f_user, f_pass, cx,
                        ))
                    })
                    // Connection groups
                    .when(!is_empty, |el| {
                        el.children(groups.into_iter().map(|(group_name, conns)| {
                            let count = conns.len();
                            v_flex()
                                .gap_3()
                                // Group header
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap_4()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_semibold()
                                                .text_color(fg_dim)
                                                .child(group_name.to_uppercase()),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .h(px(1.))
                                                .bg(border),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(muted_fg)
                                                .font_semibold()
                                                .child(count.to_string()),
                                        ),
                                )
                                // Connection cards
                                .children(conns.into_iter().map(|(idx, conn)| {
                                    connection_card(conn, Some(conn.id) == active_id, idx, cx)
                                }))
                        }))
                    })
                    // Empty state
                    .when(is_empty && !show_form, |el| {
                        el.child(connections_empty_state(cx))
                    }),
            )
    }
}
