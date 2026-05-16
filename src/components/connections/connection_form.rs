use gpui::*;
use gpui_component::{
    ActiveTheme,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex,
    input::{Input, InputState},
    *,
};

use crate::pages::connections::ConnectionsPage;

#[allow(clippy::too_many_arguments)]
pub fn connection_form(
    f_name: Entity<InputState>,
    f_grp: Entity<InputState>,
    f_host: Entity<InputState>,
    f_port: Entity<InputState>,
    f_db: Entity<InputState>,
    f_user: Entity<InputState>,
    f_pass: Entity<InputState>,
    cx: &Context<ConnectionsPage>,
) -> impl IntoElement {
    v_flex()
        .mb_2()
        .p_4()
        .gap_3()
        .rounded(px(6.))
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().popover)
        .child(
            div()
                .text_sm()
                .font_semibold()
                .text_color(cx.theme().foreground)
                .child("New Connection"),
        )
        .child(form_input("Name *", &f_name, cx))
        .child(form_input("Group", &f_grp, cx))
        .child(form_input("Host", &f_host, cx))
        .child(form_input("Port", &f_port, cx))
        .child(form_input("Database", &f_db, cx))
        .child(form_input("Username", &f_user, cx))
        .child(form_input("Password", &f_pass, cx))
        .child(
            h_flex()
                .gap_2()
                .justify_end()
                .child(
                    Button::new("form-cancel")
                        .ghost()
                        .small()
                        .label("Cancel")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.show_form = false;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("form-save")
                        .primary()
                        .small()
                        .label("Save")
                        .on_click(cx.listener(|this, _, window, cx| this.save_form(window, cx))),
                ),
        )
}

pub fn form_input(
    label: &'static str,
    state: &Entity<InputState>,
    cx: &App,
) -> impl IntoElement {
    h_flex()
        .gap_3()
        .items_center()
        .child(
            div()
                .w(px(72.))
                .flex_shrink_0()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(label),
        )
        .child(Input::new(state).flex_1())
}

pub fn connections_empty_state(cx: &App) -> impl IntoElement {
    v_flex()
        .items_center()
        .justify_center()
        .gap_3()
        .mt_16()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size_16()
                .rounded_full()
                .bg(cx.theme().muted)
                .text_color(cx.theme().muted_foreground)
                .child(IconName::HardDrive),
        )
        .child(
            div()
                .text_base()
                .font_semibold()
                .text_color(cx.theme().foreground)
                .child("No connections yet"),
        )
        .child(
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child("Click \"New Connection\" to add one"),
        )
}
