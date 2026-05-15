use gpui::*;
use gpui_component::{
    ActiveTheme, IconName,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input, InputState},
    resizable::{ResizableState, resizable_panel, v_resizable},
    v_flex, *,
};

pub struct ConsolePage {
    editor_state: Entity<InputState>,
    resizable_state: Entity<ResizableState>,
    result_message: SharedString,
}

impl ConsolePage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let editor_state = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .code_editor("sql")
                .line_number(true)
        });

        Self {
            editor_state,
            resizable_state: cx.new(|_| ResizableState::default()),
            result_message: SharedString::from("Run a query to see results"),
        }
    }
}

impl Render for ConsolePage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let result_msg = self.result_message.clone();

        v_flex()
            .size_full()
            .child(
                // Toolbar
                h_flex()
                    .px_4()
                    .py_2()
                    .gap_2()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().background)
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(cx.theme().foreground)
                            .child("SQL Console"),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("btn-run")
                            .primary()
                            .small()
                            .icon(IconName::Play)
                            .label("Run")
                            .on_click(|_, _, _| {}),
                    )
                    .child(
                        Button::new("btn-clear")
                            .ghost()
                            .small()
                            .icon(IconName::Close)
                            .label("Clear")
                            .on_click(|_, _, _| {}),
                    ),
            )
            .child(
                div().flex_1().min_h_0().child(
                    v_resizable("console-split")
                        .with_state(&self.resizable_state)
                        .child(
                            resizable_panel().size(px(300.)).child(
                                Input::new(&self.editor_state)
                                    .h_full()
                                    .appearance(false)
                                    .px_0(),
                            ),
                        )
                        .child(
                            resizable_panel().bg(cx.theme().background).child(
                                v_flex()
                                    .size_full()
                                    .child(
                                        h_flex()
                                            .px_4()
                                            .py_2()
                                            .gap_4()
                                            .border_b_1()
                                            .border_color(cx.theme().border)
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_semibold()
                                                    .text_color(cx.theme().foreground)
                                                    .child("Results"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child("Run a query to see results"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .justify_center()
                                            .gap_2()
                                            .child(
                                                svg()
                                                    .path("icons/terminal.svg")
                                                    .size_8()
                                                    .text_color(cx.theme().muted_foreground),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(result_msg),
                                            ),
                                    ),
                            ),
                        ),
                ),
            )
            .child(
                h_flex()
                    .h(px(28.))
                    .px_4()
                    .py_2()
                    .flex_shrink_0()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().background)
                    .gap_2()
                    .child(
                        div()
                            .w(px(6.))
                            .h(px(6.))
                            .rounded_full()
                            .bg(cx.theme().muted_foreground),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child("No active connection"),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child("PostgreSQL"),
                    ),
            )
    }
}
