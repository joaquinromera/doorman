//! The macOS front end: a Spotlight-like panel that pops up for each link.

mod app;
mod avatar;
mod default_browser;
mod drag;
mod early_choices;
mod lifted;
mod link;
mod main_thread;
mod panel;
mod picker;
mod quit;
mod row;
mod rows;
mod scrolled_rows;
mod sender;
mod shortcut;
mod views;

pub use app::run;
