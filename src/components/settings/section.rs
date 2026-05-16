use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::{
    ActiveTheme,
    h_flex, v_flex,
    input::{Input, InputState},
    *,
};

pub fn section_card(
    title: &'static str,
    cx: &App,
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

pub fn settings_input_row(
    label: &'static str,
    hint: &'static str,
    state: &Entity<InputState>,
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
                .gap_4()
                .child(
                    v_flex()
                        .flex_1()
                        .gap_0p5()
                        .child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().foreground)
                                .child(label),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(hint),
                        ),
                )
                .child(Input::new(state).w(px(80.)).small()),
        )
        .when(!last, |el| el.child(div().h_px().bg(cx.theme().border)))
}

pub fn static_row(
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
        .when(!last, |el| el.child(div().h_px().bg(cx.theme().border)))
}
