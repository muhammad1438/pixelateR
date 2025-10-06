use pixelate_r::image::{types::Image};

#[test]
fn image_float_roundtrip() {
    let mut img = Image::new(2, 2, 4);
    // set a pixel
    img.data[[0,0,0]] = 10;
    img.data[[0,0,1]] = 20;
    img.data[[0,0,2]] = 30;
    img.data[[0,0,3]] = 255;
    let f = img.to_float();
    let back = Image::from_float(&f);
    assert_eq!(back.width, 2);
    assert_eq!(back.height, 2);
    assert_eq!(back.channels, 4);
}

