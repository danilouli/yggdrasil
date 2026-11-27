use eframe::NativeOptions;
use eframe::egui::ViewportBuilder;

/// How the main window opens: its title, and its size in logical points.
pub fn window_options() -> NativeOptions {
    NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("Yggdrasil")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([640.0, 400.0]),
        ..NativeOptions::default()
    }
}
