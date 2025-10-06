use pixelate_r::palette::{Palette, predefined::PredefinedPalette, custom::CustomPalette};

#[test]
fn predefined_sizes() {
    let p = Palette::Predefined(PredefinedPalette::MonoBW);
    assert_eq!(p.colors().len(), 2);
}

#[test]
fn custom_from_hex() {
    let c = CustomPalette::from_hex(&["#000000", "#ffffff"]).unwrap();
    let p = Palette::Custom(c);
    assert_eq!(p.colors().len(), 2);
}

