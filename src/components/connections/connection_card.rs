use gpui::*;
use gpui_component::{
    IconName, Sizable, StyledExt,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex,
};

use crate::{models::Connection, pages::connections::ConnectionsPage};

pub fn connection_color(index: usize) -> Hsla {
    let colors = [
        hsla(0.394, 0.690, 0.580, 1.0), // green  #4ade80
        hsla(0.133, 0.974, 0.531, 1.0), // yellow #facc15
        hsla(0.551, 0.949, 0.596, 1.0), // blue   #38bdf8
        hsla(0.000, 0.908, 0.708, 1.0), // red    #f87171
        hsla(0.750, 0.952, 0.753, 1.0), // purple #c084fc
        hsla(0.075, 0.960, 0.610, 1.0), // orange #fb923c
    ];
    colors[index % colors.len()]
}

fn connection_color_bg(index: usize) -> Hsla {
    let base = connection_color(index);
    Hsla { a: 0.15, ..base }
}

pub fn connection_card(
    conn: &Connection,
    is_active: bool,
    color_index: usize,
    cx: &Context<ConnectionsPage>,
) -> impl IntoElement {
    let id = conn.id;
    let name = conn.name.clone();
    let url = format!("{}:{}/{}", conn.host, conn.port, conn.database);

    let icon_fg = connection_color(color_index);
    let icon_bg = connection_color_bg(color_index);

    let emerald = hsla(0.444, 0.840, 0.394, 1.0);
    let emerald_bg = hsla(0.444, 0.840, 0.394, 0.06);
    let surface = hsla(0.603, 0.330, 0.170, 0.85);
    let surface_hover = hsla(0.603, 0.330, 0.170, 0.50);
    let fg = hsla(0.611, 0.140, 0.930, 1.0);
    let muted_fg = hsla(0.606, 0.110, 0.650, 1.0);
    let plug_inactive = hsla(0.444, 0.840, 0.394, 0.40);

    h_flex()
        .id(ElementId::Name(format!("conn-{id}").into()))
        .w_full()
        .px_4()
        .py_3()
        .rounded(px(10.))
        .border_1()
        .border_color(if is_active { emerald } else { surface })
        .bg(if is_active { emerald_bg } else { surface_hover })
        .items_center()
        .gap_4()
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| this.connect(id, cx)))
        // Colored DB icon
        .child(
            div()
                .w(px(40.))
                .h(px(40.))
                .flex_shrink_0()
                .rounded(px(8.))
                .bg(icon_bg)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .path("icons/database.svg")
                        .size(px(18.))
                        .text_color(icon_fg),
                ),
        )
        // Name + URL
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(fg)
                        .child(name),
                )
                .child(
                    div()
                        .text_xs()
                        .font_family("JetBrainsMono Nerd Font")
                        .text_color(muted_fg)
                        .overflow_hidden()
                        .child(url),
                ),
        )
        // Delete + plug indicator
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .flex_shrink_0()
                .child(
                    Button::new(ElementId::Name(format!("delete-{id}").into()))
                        .ghost()
                        .small()
                        .icon(IconName::Delete)
                        .on_click(cx.listener(move |this, _, _, cx| this.delete(id, cx))),
                )
                .child(
                    svg()
                        .path("icons/plug.svg")
                        .size(px(16.))
                        .text_color(if is_active { emerald } else { plug_inactive }),
                ),
        )
}
