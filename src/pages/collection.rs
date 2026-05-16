use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::{
    ActiveTheme, StyledExt,
    h_flex, v_flex,
    input::InputState,
    *,
};

use crate::{
    components::collection::{
        query_list_item::query_list_item,
        query_preview::query_preview,
    },
    db::{self, Db},
    models::CollectionEntry,
};

pub enum CollectionEvent {
    CopyToConsole(String),
}

impl EventEmitter<CollectionEvent> for CollectionPage {}

pub struct CollectionPage {
    pub db: Db,
    pub entries: Vec<CollectionEntry>,
    pub selected: Option<usize>,
    preview_input: Entity<InputState>,
}

impl CollectionPage {
    pub fn new(db: Db, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let entries = db::list_collection(&db).unwrap_or_default();
        let preview_input = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .placeholder("Hover a query to preview it")
        });
        Self { db, entries, selected: None, preview_input }
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.entries = db::list_collection(&self.db).unwrap_or_default();
        if let Some(sel) = self.selected {
            if sel >= self.entries.len() {
                self.selected = None;
            }
        }
        cx.notify();
    }

    pub fn add_entry(&mut self, name: String, sql: String, cx: &mut Context<Self>) {
        let db = self.db.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move { db::insert_collection(&db, &name, &sql) })
                .await
                .ok();
            this.update(cx, |page, cx| page.reload(cx)).ok();
        })
        .detach();
    }

    pub fn delete(&mut self, id: i64, cx: &mut Context<Self>) {
        let db = self.db.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move { db::delete_collection(&db, id) })
                .await
                .ok();
            this.update(cx, |page, cx| page.reload(cx)).ok();
        })
        .detach();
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
}

impl Render for CollectionPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries: Vec<_> = self
            .entries
            .iter()
            .cloned()
            .enumerate()
            .collect();
        let selected = self.selected;
        let preview = self.preview_input.clone();
        let is_empty = entries.is_empty();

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
                                    .child("Collection"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(format!("{} queries", entries.len())),
                            ),
                    )
                    .child(
                        div()
                            .id("collection-list-scroll")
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
                                                        .child(IconName::BookOpen),
                                                )
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .text_color(cx.theme().muted_foreground)
                                                        .child("No saved queries"),
                                                ),
                                        )
                                    })
                                    .children(
                                        entries.iter().map(|(i, entry)| {
                                            query_list_item(entry, selected == Some(*i), *i, cx)
                                        }).collect::<Vec<_>>()
                                    ),
                            ),
                    ),
            )
            .child(
                // Right: preview
                div()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .child(query_preview(selected.map(|i| &self.entries[i]), &preview, cx)),
            )
    }
}

