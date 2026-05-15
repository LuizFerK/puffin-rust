use std::time::Duration;

use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::StyledExt;

use crate::PuffinApp;
use crate::VERSION;
use crate::pages::Page;

const NAVBAR_WIDTH: f32 = 256.;
const ANIM_MS: u64 = 220;

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn nav_item(
    id: &'static str,
    icon: &'static str,
    label: &'static str,
    shortcut: &'static str,
    active: bool,
    page: Page,
    cx: &Context<PuffinApp>,
) -> impl IntoElement {
    let fg_mid = hsla(0.606, 0.110, 0.650, 1.0);
    let emerald = hsla(0.444, 0.840, 0.394, 1.0);
    let emerald_dim = hsla(0.444, 0.840, 0.394, 0.06);
    let surface = hsla(0.603, 0.330, 0.170, 0.3);
    let shortcut_color = hsla(0.606, 0.110, 0.350, 1.0);
    let color = if active { emerald } else { fg_mid };

    div()
        .id(id)
        .w_full()
        .px_4()
        .py_3()
        .flex()
        .items_center()
        .gap_3()
        .rounded(px(9.))
        .cursor_pointer()
        .when(active, |el| el.bg(emerald_dim))
        .hover(|s| s.bg(surface))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.active_page = page;
            cx.notify();
        }))
        .child(svg().path(icon).size_4().text_color(color))
        .child(div().flex_1().text_sm().text_color(color).child(label))
        .child(
            div()
                .flex()
                .items_center()
                .text_color(shortcut_color)
                .child(div().text_size(px(15.)).child("⌘"))
                .child(div().text_xs().child(" + "))
                .child(div().text_xs().child(shortcut)),
        )
}

pub fn render_navbar(
    active: Page,
    collapsed: bool,
    toggle_count: u32,
    cx: &Context<PuffinApp>,
) -> AnyElement {
    let bg = hsla(0.622, 0.714, 0.041, 0.55);
    let fg = hsla(0.611, 0.140, 0.930, 1.0);
    let surface = hsla(0.603, 0.330, 0.170, 0.85);
    let badge_bg = hsla(0.603, 0.330, 0.080, 0.5);
    let badge_border = hsla(0.597, 0.160, 0.350, 0.8);
    let muted_fg = hsla(0.597, 0.160, 0.350, 1.0);

    let content = div()
        .flex_shrink_0()
        .w(px(NAVBAR_WIDTH))
        .h_full()
        .bg(bg)
        .flex()
        .flex_col()
        .border_r_1()
        .border_color(surface)
        // header
        .child(
            div()
                .p_6()
                .border_b_1()
                .border_color(surface)
                .flex()
                .flex_col()
                .gap_2()
                .justify_center()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(img("logo.png").size_8().flex_shrink_0().rounded(px(6.)))
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .items_center()
                                .gap_2()
                                .overflow_hidden()
                                .child(
                                    div()
                                        .flex_1()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .italic()
                                        .text_color(fg)
                                        .font_bold()
                                        .child("Puffin"),
                                )
                                .child(div().flex_1())
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .px_1()
                                        .rounded(px(8.))
                                        .bg(badge_bg)
                                        .border_1()
                                        .border_color(badge_border)
                                        .text_xs()
                                        .text_color(muted_fg)
                                        .child(format!("v{VERSION}")),
                                ),
                        ),
                ),
        )
        // nav items
        .child(
            div()
                .flex_1()
                .p_4()
                .flex()
                .flex_col()
                .gap_1()
                .child(nav_item(
                    "nav-console",
                    "icons/terminal.svg",
                    "Console",
                    "E",
                    active == Page::Console,
                    Page::Console,
                    cx,
                ))
                .child(nav_item(
                    "nav-connections",
                    "icons/database.svg",
                    "Connections",
                    "D",
                    active == Page::Connections,
                    Page::Connections,
                    cx,
                ))
                .child(nav_item(
                    "nav-collection",
                    "icons/bookmark.svg",
                    "Collection",
                    "C",
                    active == Page::Collection,
                    Page::Collection,
                    cx,
                ))
                .child(nav_item(
                    "nav-history",
                    "icons/history.svg",
                    "History",
                    "X",
                    active == Page::History,
                    Page::History,
                    cx,
                )),
        )
        // toggle hint
        .child(
            div()
                .p_8()
                .flex()
                .items_center()
                .child(div().text_xs().text_color(muted_fg).child("Toggle sidebar"))
                .child(div().flex_1())
                .child(div().text_xs().text_color(muted_fg).child("Ctrl + B")),
        )
        // footer
        .child(
            div()
                .border_t_1()
                .border_color(surface)
                .p_4()
                .child(nav_item(
                    "nav-settings",
                    "icons/settings.svg",
                    "Settings",
                    "S",
                    active == Page::Settings,
                    Page::Settings,
                    cx,
                )),
        );

    // Outer wrapper clips the content while width animates
    let wrapper = div()
        .overflow_hidden()
        .h_full()
        .flex_shrink_0()
        .child(content);

    if toggle_count == 0 {
        // Initial render: no animation, start at full width
        wrapper.w(px(NAVBAR_WIDTH)).into_any_element()
    } else {
        let (from_w, to_w) = if collapsed {
            (NAVBAR_WIDTH, 0.)
        } else {
            (0., NAVBAR_WIDTH)
        };
        wrapper
            .with_animation(
                ElementId::Integer(toggle_count as u64),
                Animation::new(Duration::from_millis(ANIM_MS)).with_easing(ease_out_cubic),
                move |el, delta| el.w(px(from_w + (to_w - from_w) * delta)),
            )
            .into_any_element()
    }
}
