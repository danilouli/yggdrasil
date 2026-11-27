use eframe::egui::{Context, RawInput, Shape};
use eframe::{App, Frame};

use super::entry::DesktopApp;

/// Runs one frame on a headless egui context and returns every text it painted.
fn painted_texts(app: &mut DesktopApp) -> Vec<String> {
    // eframe's own stand-in for the native window, made for tests.
    let mut frame = Frame::_new_kittest();
    let mut output = Context::default().run_ui(RawInput::default(), |ui| app.ui(ui, &mut frame));
    // No renderer here to upload the font textures: egui asks us to drop them explicitly.
    output.textures_delta.clear();
    output
        .shapes
        .into_iter()
        .filter_map(|clipped| match clipped.shape {
            Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn draws_the_title() {
    assert!(painted_texts(&mut DesktopApp).contains(&"Yggdrasil".to_owned()));
}
