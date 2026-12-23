use eframe::egui::vec2;

use super::entry::window_options;

#[test]
fn opens_a_titled_window_of_a_fixed_size() {
    let viewport = window_options().viewport;
    assert_eq!(viewport.title.as_deref(), Some("Yggdrasil"));
    assert_eq!(viewport.inner_size, Some(vec2(1280.0, 800.0)));
    assert!(viewport.icon.is_some());
}
