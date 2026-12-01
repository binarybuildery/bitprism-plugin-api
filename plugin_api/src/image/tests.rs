use super::*;
use serde_json::json;

#[test]
fn a_size_names_its_kind() {
    let known: ImageSize =
        serde_json::from_value(json!({ "known": { "width": 4, "height": 2 } })).unwrap();
    assert_eq!(
        known,
        ImageSize::Known {
            width: 4,
            height: 2
        }
    );
    let more: ImageSize =
        serde_json::from_value(json!({ "need_more": { "bit_count": 8 } })).unwrap();
    assert_eq!(more, ImageSize::NeedMore { bit_count: 8 });
}

#[test]
fn an_image_scales_smoothly_unless_it_says_otherwise() {
    let image: ImageOutput = serde_json::from_value(json!({ "image": {
        "width": 1,
        "height": 1,
        "format": "gray8",
        "pixels": [7],
    } }))
    .unwrap();
    let ImageOutput::Image(image) = image else {
        panic!("an image");
    };
    assert_eq!(image.filter, Filter::Smooth);
    assert_eq!(image.format.bytes_per_pixel(), 1);
}
