use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::{
    ActiveTheme, IconName, StyledExt,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex,
    input::InputState,
    *,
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
            name:     cx.new(|cx| InputState::new(window, cx).placeholder("My Database")),
            grp:      cx.new(|cx| InputState::new(window, cx).placeholder("Group (optional)")),
            host:     cx.new(|cx| InputState::new(window, cx).default_value("localhost")),
            port:     cx.new(|cx| InputState::new(window, cx).default_value("5432")),
            database: cx.new(|cx| InputState::new(window, cx).placeholder("postgres")),
            username: cx.new(|cx| InputState::new(window, cx).placeholder("postgres")),
            password: cx.new(|cx| InputState::new(window, cx).placeholder("password").masked(true)),
        }
    }

    pub fn reset(&self, window: &mut Window, cx: &mut Context<ConnectionsPage>) {
        self.name.update(cx, |s, cx| s.set_value("", window, cx));
        self.grp.update(cx, |s, cx| s.set_value("", window, cx));
        self.host.update(cx, |s, cx| s.set_value("localhost", window, cx));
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

        let connection_items: Vec<_> = self
            .connections
            .iter()
            .map(|conn| connection_card(conn, Some(conn.id) == self.active_id, cx))
            .collect();

        let is_empty = self.connections.is_empty();

        v_flex()
            .size_full()
            .child(
                h_flex()
                    .px_6()
                    .py_4()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().background)
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(cx.theme().foreground)
                            .child("Connections"),
                    )
                    .child(
                        Button::new("btn-new-conn")
                            .primary()
                            .small()
                            .icon(IconName::Plus)
                            .label("New Connection")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_form = !this.show_form;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .id("connections-scroll")
                    .flex_1()
                    .overflow_y_scroll()
                    .child(
                        v_flex()
                            .p_4()
                            .gap_2()
                            .when(show_form, |el| {
                                el.child(connection_form(
                                    f_name, f_grp, f_host, f_port, f_db, f_user, f_pass, cx,
                                ))
                            })
                            .children(connection_items)
                            .when(is_empty && !show_form, |el| {
                                el.child(connections_empty_state(cx))
                            }),
                    ),
            )
    }
}
