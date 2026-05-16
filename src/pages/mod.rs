pub mod console;
pub mod connections;
pub mod collection;
pub mod history;
pub mod settings;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Connections,
    Console,
    Collection,
    History,
    Settings,
}
