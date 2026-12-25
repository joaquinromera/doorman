//! The Linux front end: a GTK window that pops up for each link.

mod app;
mod avatar;
mod drag;
mod edge_scroll;
mod empty_list;
mod finger_drag;
mod height_limit;
mod input_method;
mod keys;
mod launches;
mod link;
mod links;
mod lost_keyboard;
mod opening;
mod picker;
mod row;
mod rows;
mod scrolled_rows;
#[cfg(test)]
mod testing;
mod views;

pub use app::run;
