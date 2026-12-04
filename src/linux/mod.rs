//! The Linux front end: a GTK window that pops up for each link.

mod app;
mod avatar;
mod drag;
mod keys;
mod picker;
mod row;
mod rows;
#[cfg(test)]
mod testing;
mod views;

pub use app::run;
