use super::super::app_icon_const::APP_ICON_PNG;
use super::entry::decode_icon;

#[test]
fn decodes_the_embedded_app_icon() {
    let icon = decode_icon(APP_ICON_PNG).expect("embedded icon is a valid PNG");
    assert_eq!((icon.width, icon.height), (256, 256));
}

#[test]
fn returns_none_for_invalid_png_bytes() {
    assert!(decode_icon(b"not a png").is_none());
}
