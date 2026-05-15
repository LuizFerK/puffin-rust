use gpui::*;

pub mod console;

mod connections;
mod collection;
mod history;
mod settings;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Connections,
    Console,
    Collection,
    History,
    Settings,
}

pub fn render_page(page: Page, cx: &mut App) -> impl IntoElement {
    match page {
        Page::Connections => connections::render(cx).into_any_element(),
        Page::Collection => collection::render(cx).into_any_element(),
        Page::History => history::render(cx).into_any_element(),
        Page::Settings => settings::render(cx).into_any_element(),
        Page::Console => unreachable!("Console is rendered via Entity<ConsolePage>"),
    }
}
