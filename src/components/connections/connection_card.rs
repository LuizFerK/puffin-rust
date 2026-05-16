use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::{
    ActiveTheme, IconName,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex, *,
};

use crate::{models::Connection, pages::connections::ConnectionsPage};

pub fn connection_card(
    conn: &Connection,
    is_active: bool,
    cx: &Context<ConnectionsPage>,
) -> impl IntoElement {
    let id = conn.id;
    let name = conn.name.clone();
    let grp = conn.grp.clone();
    let info = format!("{}:{} / {}", conn.host, conn.port, conn.database);

    h_flex()
        .id(ElementId::Name(format!("conn-{id}").into()))
        .px_3()
        .py_2()
        .gap_3()
        .rounded(px(6.))
        .border_1()
        .border_color(if is_active { cx.theme().primary } else { cx.theme().border })
        .bg(cx.theme().popover)
        .items_center()
        .child(
            div()
                .size_3()
                .rounded_full()
                .flex_shrink_0()
                .bg(if is_active { cx.theme().primary } else { cx.theme().muted_foreground }),
        )
        .child(
            v_flex()
                .flex_1()
                .gap_0p5()
                .child(
                    h_flex()
                        .gap_2()
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child(name),
                        )
                        .when(!grp.is_empty(), |el| {
                            el.child(
                                div()
                                    .text_xs()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded(px(3.))
                                    .bg(cx.theme().muted)
                                    .text_color(cx.theme().muted_foreground)
                                    .child(grp),
                            )
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(info),
                ),
        )
        .child(
            h_flex()
                .gap_1()
                .child(
                    Button::new(ElementId::Name(format!("connect-{id}").into()))
                        .small()
                        .when(is_active, |b| b.primary())
                        .when(!is_active, |b| b.ghost())
                        .label(if is_active { "Connected" } else { "Connect" })
                        .on_click(cx.listener(move |this, _, _, cx| this.connect(id, cx))),
                )
                .child(
                    Button::new(ElementId::Name(format!("delete-{id}").into()))
                        .ghost()
                        .small()
                        .icon(IconName::Delete)
                        .on_click(cx.listener(move |this, _, _, cx| this.delete(id, cx))),
                ),
        )
}
