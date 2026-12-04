//! The Linux front end: a GTK window that pops up for each link.

mod app;
mod avatar;
mod keys;
mod picker;
mod row;
mod rows;
#[cfg(test)]
mod testing;

pub use app::run;
