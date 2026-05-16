use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::{
    ActiveTheme, IconName,
    button::{Button, ButtonVariants as _},
    h_flex, *,
};

use crate::{models::HistoryEntry, pages::history::HistoryPage};

pub fn history_list_item(
    entry: &HistoryEntry,
    is_selected: bool,
    index: usize,
    cx: &Context<HistoryPage>,
) -> impl IntoElement {
    let id = entry.id;
    let sql_preview: String = entry.sql.chars().take(60).collect();
    let ago = super::time_ago(entry.executed_at);

    div()
        .id(ElementId::Name(format!("hist-item-{id}").into()))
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
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(ago),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().foreground)
                                .truncate()
                                .child(sql_preview),
                        ),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .child(
                            Button::new(ElementId::Name(format!("hist-copy-{id}").into()))
                                .ghost()
                                .xsmall()
                                .icon(IconName::Copy)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(e) = this.entries.iter().find(|e| e.id == id) {
                                        cx.emit(crate::pages::history::HistoryEvent::CopyToConsole(
                                            e.sql.clone(),
                                        ));
                                    }
                                })),
                        )
                        .child(
                            Button::new(ElementId::Name(format!("hist-del-{id}").into()))
                                .ghost()
                                .xsmall()
                                .icon(IconName::Delete)
                                .on_click(cx.listener(move |this, _, _, cx| this.delete(id, cx))),
                        ),
                ),
        )
}
