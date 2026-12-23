//! The main window: how it opens and what it draws.

mod app_icon_const;
mod decode_icon;
mod desktop_app;
#[cfg(test)]
mod int_test;
mod window_options;

pub use desktop_app::DesktopApp;
pub use window_options::window_options;
