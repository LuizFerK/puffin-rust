use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::spinner::Spinner;
use gpui_component::{ActiveTheme, Icon, IconName, Sizable as _, h_flex, *};

use crate::models::QueryOutcome;

pub fn results_header(
    outcome: &Option<QueryOutcome>,
    is_loading: bool,
    copy_btn: Option<AnyElement>,
    cx: &App,
) -> impl IntoElement {
    let status: AnyElement = if is_loading {
        h_flex()
            .gap_1()
            .text_color(cx.theme().warning)
            .font_semibold()
            .child(Spinner::new().xsmall())
            .child("Running...")
            .into_any_element()
    } else {
        match outcome {
            Some(QueryOutcome::Error(_)) => h_flex()
                .gap_1()
                .text_color(cx.theme().danger)
                .font_semibold()
                .child(Icon::new(IconName::CircleX).xsmall())
                .child("Error")
                .into_any_element(),

            Some(QueryOutcome::Results(r)) => h_flex()
                .gap_4()
                .child(
                    h_flex()
                        .gap_1()
                        .text_color(cx.theme().success)
                        .font_semibold()
                        .child(Icon::new(IconName::CircleCheck).xsmall())
                        .child("Success"),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .text_color(cx.theme().muted_foreground)
                        .child(Icon::new(IconName::GalleryVerticalEnd).xsmall())
                        .child(format!(
                            "{} row{}",
                            r.rows_affected,
                            if r.rows_affected == 1 { "" } else { "s" }
                        )),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .text_color(cx.theme().muted_foreground)
                        .child(Icon::new(IconName::Play).xsmall())
                        .child(format!("{}ms", r.duration_ms)),
                )
                .into_any_element(),

            Some(QueryOutcome::Empty { duration_ms, .. }) => h_flex()
                .gap_4()
                .child(
                    h_flex()
                        .gap_1()
                        .text_color(cx.theme().success)
                        .font_semibold()
                        .child(Icon::new(IconName::CircleCheck).xsmall())
                        .child("Done"),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .text_color(cx.theme().muted_foreground)
                        .child(Icon::new(IconName::Play).xsmall())
                        .child(format!("{}ms", duration_ms)),
                )
                .into_any_element(),

            None => div()
                .text_color(cx.theme().muted_foreground)
                .child("Run a query to see results")
                .into_any_element(),
        }
    };

    let bar = h_flex()
        .h(px(40.))
        .px_4()
        .gap_4()
        .flex_shrink_0()
        .border_b_1()
        .border_color(cx.theme().border)
        .text_xs()
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(cx.theme().foreground)
                .child("Results"),
        )
        .child(status)
        .child(div().flex_1());

    if let Some(btn) = copy_btn {
        bar.child(btn)
    } else {
        bar
    }
}
