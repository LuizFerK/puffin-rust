use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::{
    ActiveTheme, IconName,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex,
    *,
};

fn section_card<'a>(
    title: &'static str,
    cx: &'a App,
    children: impl IntoElement,
) -> impl IntoElement {
    v_flex()
        .gap_3()
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(cx.theme().muted_foreground)
                .child(title),
        )
        .child(
            div()
                .rounded(cx.theme().radius)
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().popover)
                .overflow_hidden()
                .child(children),
        )
}

fn setting_row(
    label: &'static str,
    value: &'static str,
    cx: &App,
    last: bool,
) -> impl IntoElement {
    v_flex()
        .child(
            h_flex()
                .px_4()
                .py_3()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().foreground)
                        .child(label),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(value),
                ),
        )
        .when(!last, |el| {
            el.child(div().h_px().bg(cx.theme().border))
        })
}

pub fn render(cx: &mut App) -> impl IntoElement {
    div()
        .id("settings-scroll")
        .size_full()
        .overflow_y_scroll()
        .child(
            v_flex()
                .w(relative(0.5))
                .mx_auto()
                .mt_8()
                .pb_12()
                .gap_8()
                .child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_xl()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child("Settings"),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child("Customize your editor experience"),
                        ),
                )
                .child(section_card(
                    "APPEARANCE",
                    cx,
                    v_flex()
                        .child(setting_row("Theme", "Dark", cx, false))
                        .child(setting_row("Font Size", "13px", cx, false))
                        .child(setting_row("Font Family", "Monospace", cx, true)),
                ))
                .child(section_card(
                    "GENERAL",
                    cx,
                    v_flex()
                        .child(setting_row("Query Timeout", "30s", cx, false))
                        .child(setting_row("Max Rows", "1000", cx, false))
                        .child(setting_row("Auto-complete", "Enabled", cx, true)),
                ))
                .child(section_card(
                    "ABOUT",
                    cx,
                    v_flex()
                        .child(setting_row("Version", "0.1.0", cx, false))
                        .child(setting_row("Built with", "GPUI Component", cx, true)),
                ))
                .child(
                    h_flex().justify_end().child(
                        Button::new("btn-reset")
                            .ghost()
                            .icon(IconName::Undo)
                            .label("Reset All Defaults")
                            .on_click(|_, _, _| {}),
                    ),
                ),
        )
}
