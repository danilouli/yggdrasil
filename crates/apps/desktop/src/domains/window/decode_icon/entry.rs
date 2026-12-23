use eframe::egui::IconData;
use eframe::icon_data;

/// Decodes PNG bytes into an [`IconData`] for the desktop viewport, returning `None` if the bytes
/// are not a valid PNG image.
pub fn decode_icon(bytes: &[u8]) -> Option<IconData> {
    icon_data::from_png_bytes(bytes).ok()
}
