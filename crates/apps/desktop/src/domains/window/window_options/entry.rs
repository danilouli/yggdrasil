use std::sync::Arc;

use eframe::NativeOptions;
use eframe::egui::ViewportBuilder;

use super::super::app_icon_const::APP_ICON_PNG;
use super::super::decode_icon::decode_icon;

/// How the main window opens: its title, icon, and size in logical points.
pub fn window_options() -> NativeOptions {
    let mut viewport = ViewportBuilder::default()
        .with_title("Yggdrasil")
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([640.0, 400.0]);
    viewport.icon = decode_icon(APP_ICON_PNG).map(Arc::new);
    NativeOptions {
        viewport,
        ..NativeOptions::default()
    }
}
