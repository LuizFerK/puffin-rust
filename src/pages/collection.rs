use gpui::*;
use gpui_component::{
    ActiveTheme, IconName,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex,
    *,
};

pub fn render(cx: &mut App) -> impl IntoElement {
    v_flex()
        .size_full()
        .p_8()
        .gap_6()
        .child(
            v_flex()
                .gap_1()
                .child(
                    div()
                        .text_xl()
                        .font_semibold()
                        .text_color(cx.theme().foreground)
                        .child("Collection"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child("Saved queries and snippets"),
                ),
        )
        .child(
            h_flex().child(
                Button::new("btn-new-query")
                    .primary()
                    .icon(IconName::Plus)
                    .label("Save Query")
                    .on_click(|_, _, _| {}),
            ),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size_16()
                        .rounded_full()
                        .bg(cx.theme().muted)
                        .text_color(cx.theme().muted_foreground)
                        .child(IconName::BookOpen),
                )
                .child(
                    div()
                        .text_base()
                        .font_semibold()
                        .text_color(cx.theme().foreground)
                        .child("No saved queries"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child("Save queries from the console to build your collection"),
                ),
        )
}
