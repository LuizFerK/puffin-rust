use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::{
    ActiveTheme, IconName,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex, *,
};

use crate::{models::CollectionEntry, pages::collection::CollectionPage};

pub fn query_list_item(
    entry: &CollectionEntry,
    is_selected: bool,
    index: usize,
    cx: &Context<CollectionPage>,
) -> impl IntoElement {
    let id = entry.id;
    let name = entry.name.clone();
    let sql_preview: String = entry.sql.chars().take(60).collect();
    let date = format_date(entry.created_at);

    div()
        .id(ElementId::Name(format!("col-item-{id}").into()))
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(cx.theme().border)
        .bg(if is_selected {
            cx.theme().colors.list_active
        } else {
            cx.theme().colors.list
        })
        .when(is_selected, |el| {
            el.border_l_2().border_color(cx.theme().primary)
        })
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, window, cx| this.select(index, window, cx)))
        .child(
            h_flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .truncate()
                                .child(name),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .truncate()
                                .child(sql_preview),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(date),
                        ),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .child(
                            Button::new(ElementId::Name(format!("col-copy-{id}").into()))
                                .ghost()
                                .xsmall()
                                .icon(IconName::Copy)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(entry) = this.entries.iter().find(|e| e.id == id) {
                                        cx.emit(crate::pages::collection::CollectionEvent::CopyToConsole(
                                            entry.sql.clone(),
                                        ));
                                    }
                                })),
                        )
                        .child(
                            Button::new(ElementId::Name(format!("col-del-{id}").into()))
                                .ghost()
                                .xsmall()
                                .icon(IconName::Delete)
                                .on_click(cx.listener(move |this, _, _, cx| this.delete(id, cx))),
                        ),
                ),
        )
}

pub fn format_date(unix_secs: i64) -> String {
    let secs_per_day = 86400i64;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let age = now - unix_secs;
    if age < secs_per_day {
        "Today".to_string()
    } else if age < 2 * secs_per_day {
        "Yesterday".to_string()
    } else {
        format!("{} days ago", age / secs_per_day)
    }
}
