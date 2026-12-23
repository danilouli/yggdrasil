use eframe::egui::{Context, RawInput, Shape};

use eframe::{App, Frame};

use super::{DesktopApp, window_options};

#[test]
fn the_window_and_its_content_share_the_title() {
    let title = window_options().viewport.title.unwrap_or_default();
    let mut frame = Frame::_new_kittest();
    let mut output =
        Context::default().run_ui(RawInput::default(), |ui| DesktopApp.ui(ui, &mut frame));
    // No renderer here to upload the font textures: egui asks us to drop them explicitly.
    output.textures_delta.clear();
    let painted = output
        .shapes
        .into_iter()
        .any(|clipped| match clipped.shape {
            Shape::Text(text) => text.galley.text() == title,
            _ => false,
        });
    assert_eq!(title, "Yggdrasil");
    assert!(painted);
}

#[test]
fn the_window_opens_with_the_app_icon() {
    let icon = window_options()
        .viewport
        .icon
        .expect("window options carry an app icon");
    assert_eq!((icon.width, icon.height), (256, 256));
}
