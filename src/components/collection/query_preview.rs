use gpui::*;
use gpui_component::{
    ActiveTheme, StyledExt,
    h_flex, v_flex,
    input::{Input, InputState},
};

use crate::models::CollectionEntry;

pub fn query_preview<'a>(
    entry: Option<&'a CollectionEntry>,
    preview: &'a Entity<InputState>,
    cx: &'a App,
) -> impl IntoElement + 'a {
    v_flex()
        .size_full()
        .child(
            h_flex()
                .px_4()
                .py_3()
                .border_b_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().background)
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(if entry.is_some() {
                            cx.theme().foreground
                        } else {
                            cx.theme().muted_foreground
                        })
                        .child(
                            entry
                                .map(|e| e.name.clone())
                                .unwrap_or_else(|| "Select a query to preview".to_string()),
                        ),
                ),
        )
        .child(
            div()
                .flex_1()
                .child(Input::new(preview).h_full().appearance(false).px_0()),
        )
}
