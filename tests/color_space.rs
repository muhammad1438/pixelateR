use pixelate_r::processing::color_space::{rgb_to_hsv, hsv_to_rgb};
use ndarray::Array3;

#[test]
fn color_space_shapes() {
    let img = Array3::<f64>::zeros((4, 4, 3));
    let hsv = rgb_to_hsv(&img);
    assert_eq!(hsv.dim(), (4, 4, 3));
    let rgb = hsv_to_rgb(&hsv);
    assert_eq!(rgb.dim(), (4, 4, 3));
}

