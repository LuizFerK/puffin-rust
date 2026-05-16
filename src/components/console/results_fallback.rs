use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::{ActiveTheme, IconName, *};

use crate::models::QueryOutcome;

pub fn results_fallback(
    outcome: &Option<QueryOutcome>,
    is_loading: bool,
    cx: &App,
) -> impl IntoElement {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .when(is_loading, |el| {
            el.child(
                div()
                    .size_8()
                    .text_color(cx.theme().muted_foreground)
                    .child(IconName::Loader),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("Running query…"),
            )
        })
        .when(
            !is_loading && matches!(outcome, Some(QueryOutcome::Error(_))),
            |el| {
                let msg = match outcome {
                    Some(QueryOutcome::Error(e)) => e.clone(),
                    _ => String::new(),
                };
                el.child(
                    div()
                        .size_8()
                        .text_color(hsla(0., 0.7, 0.5, 1.))
                        .child(IconName::CircleX),
                )
                .child(
                    div()
                        .text_sm()
                        .max_w(px(480.))
                        .text_color(hsla(0., 0.7, 0.5, 1.))
                        .child(msg),
                )
            },
        )
        .when(
            !is_loading && matches!(outcome, Some(QueryOutcome::Empty { .. })),
            |el| {
                el.child(
                    div()
                        .size_8()
                        .text_color(cx.theme().primary)
                        .child(IconName::Check),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child("Query executed. No rows returned."),
                )
            },
        )
        .when(!is_loading && outcome.is_none(), |el| {
            el.child(
                svg()
                    .path("icons/terminal.svg")
                    .size_8()
                    .text_color(cx.theme().muted_foreground),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("Run a query to see results"),
            )
        })
}
