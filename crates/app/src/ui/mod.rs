//! GPUI front end: theme, views, and components.

pub mod atmosphere;
pub mod controls;
pub mod history_view;
pub mod main_view;
pub mod sentence_view;
pub mod settings_view;
pub mod theme;
pub mod vocabulary_view;

pub use controls::{gothic_button, primary_button};
pub use main_view::MainView;
