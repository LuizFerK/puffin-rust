use gpui::*;
use gpui_component::{
    ActiveTheme, Sizable, StyledExt,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex,
    input::{Input, InputState},
};

use crate::pages::connections::ConnectionsPage;

fn form_field(
    label: &'static str,
    state: &Entity<InputState>,
    _cx: &App,
) -> impl IntoElement {
    let muted_fg = hsla(0.606, 0.110, 0.650, 1.0);

    v_flex()
        .flex_1()
        .gap(px(6.))
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(muted_fg)
                .child(label),
        )
        .child(Input::new(state).w_full())
}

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
    let surface = hsla(0.603, 0.330, 0.170, 0.85);
    let border = surface;

    v_flex()
        .mb_2()
        .rounded(px(12.))
        .border_1()
        .border_color(border)
        .bg(cx.theme().popover)
        // Form grid
        .child(
            v_flex()
                .p_6()
                .gap_4()
                // Row 1: Group | Connection Name
                .child(
                    h_flex()
                        .gap_4()
                        .child(form_field("Group", &f_grp, cx))
                        .child(form_field("Connection Name", &f_name, cx)),
                )
                // Row 2: Host | Port
                .child(
                    h_flex()
                        .gap_4()
                        .child(form_field("Host", &f_host, cx))
                        .child(form_field("Port", &f_port, cx)),
                )
                // Row 3: Database (full width)
                .child(
                    h_flex()
                        .gap_4()
                        .child(form_field("Database", &f_db, cx))
                        .child(div().flex_1()),
                )
                // Row 4: Username | Password
                .child(
                    h_flex()
                        .gap_4()
                        .child(form_field("Username", &f_user, cx))
                        .child(form_field("Password", &f_pass, cx)),
                ),
        )
        // Footer
        .child(
            h_flex()
                .px_6()
                .py_4()
                .border_t_1()
                .border_color(border)
                .justify_end()
                .gap_3()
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
                        .label("Save Connection")
                        .on_click(cx.listener(|this, _, window, cx| this.save_form(window, cx))),
                ),
        )
}

pub fn connections_empty_state(cx: &App) -> impl IntoElement {
    use gpui_component::IconName;

    let fg_dim = hsla(0.597, 0.160, 0.350, 1.0);
    let fg_mid = hsla(0.606, 0.110, 0.650, 1.0);
    let muted_bg = cx.theme().muted;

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
                .bg(muted_bg)
                .text_color(fg_dim)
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
                .text_color(fg_mid)
                .child("Click \"New Connection\" to add one"),
        )
}
