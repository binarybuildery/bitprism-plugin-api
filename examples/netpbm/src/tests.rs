use plugin_api::check;

use super::*;

fn image(bytes: &[u8], variant: &str) -> Image {
    match draw(bytes, Some(variant), u64::MAX) {
        ImageOutput::Image(image) => {
            check::image(&image, u64::MAX).unwrap();
            image
        }
        ImageOutput::Invalid { reason } => panic!("not drawn: {reason}"),
    }
}

fn reason(output: ImageOutput) -> String {
    match output {
        ImageOutput::Invalid { reason } => reason,
        ImageOutput::Image(_) => panic!("drawn"),
    }
}

#[test]
fn a_pgm_is_gray_and_its_size_is_known_from_the_header() {
    let file = b"P5\n# made by hand\n3 2\n255\n\x00\x80\xff\x10\x20\x30";

    assert_eq!(
        size(file, true, Some("PGM")),
        ImageSize::Known {
            width: 3,
            height: 2
        }
    );
    let drawn = image(file, "PGM");
    assert_eq!(drawn.format, PixelFormat::Gray8);
    assert_eq!(drawn.pixels, [0x00, 0x80, 0xff, 0x10, 0x20, 0x30]);
    assert_eq!(drawn.filter, Filter::Pixelated);
}

#[test]
fn a_ppm_is_color() {
    let drawn = image(b"P6 1 1 255 \xff\x00\x7f", "PPM");

    assert_eq!(drawn.format, PixelFormat::Rgb8);
    assert_eq!(drawn.pixels, [0xff, 0x00, 0x7f]);
}

#[test]
fn a_pbm_has_one_bit_per_pixel_with_rows_padded_to_bytes() {
    let drawn = image(b"P4\n10 2\n\xc0\x40\x00\x00", "PBM");

    assert_eq!(
        drawn.pixels,
        [
            0, 0, 255, 255, 255, 255, 255, 255, 255, 0, // first row
            255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
        ]
    );
}

#[test]
fn samples_are_scaled_to_their_largest_value() {
    assert_eq!(image(b"P5 2 1 15\n\x0f\x05", "PGM").pixels, [255, 85]);
    assert_eq!(
        image(b"P5 2 1 65535\n\xff\xff\x80\x00", "PGM").pixels,
        [255, 127]
    );
}

#[test]
fn another_format_or_a_broken_header_says_why() {
    assert_eq!(
        reason(draw(b"P6 1 1 255 abc", Some("PGM"), u64::MAX)),
        "not a PGM: it starts with P6"
    );
    assert_eq!(
        size(b"P5 0 4 255 ", true, Some("PGM")),
        ImageSize::Invalid {
            reason: "0×4 has no pixels".to_owned()
        }
    );
    assert_eq!(
        size(b"P5 x", true, Some("PGM")),
        ImageSize::Invalid {
            reason: "a number was expected at byte 3".to_owned()
        }
    );
}

#[test]
fn a_cut_off_header_asks_for_more_unless_it_is_all_there_is() {
    assert!(matches!(
        size(b"P5 64 6", false, Some("PGM")),
        ImageSize::NeedMore { .. }
    ));
    assert!(matches!(
        size(b"P5 64 6", true, Some("PGM")),
        ImageSize::Invalid { .. }
    ));
}

#[test]
fn missing_pixels_and_too_many_pixels_are_refused() {
    assert!(reason(draw(b"P5 2 2 255\n\x00", Some("PGM"), u64::MAX)).contains("cut off"));
    assert_eq!(
        reason(draw(b"P5 2 2 255\n\x00\x00\x00\x00", Some("PGM"), 3)),
        "2×2 has too many pixels to show"
    );
}

#[test]
fn every_variant_is_shown_as_an_image() {
    let metadata = Netpbm::metadata();
    check::metadata(&metadata).unwrap();

    let names: Vec<_> = metadata.variants.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(names, ["PBM", "PGM", "PPM"]);
    assert!(
        metadata
            .variants
            .iter()
            .all(|v| v.shown_as == ShownAs::Image)
    );
}

#[test]
fn a_partial_last_byte_is_left_out() {
    let size_of = |bit_count| {
        Netpbm::image_size(ImageSizeInput {
            bits: b"P5 2 1 255
"
            .to_vec(),
            bit_count,
            base_bit_addr: 0,
            last: true,
            variant: Some("PGM".to_owned()),
        })
    };

    assert_eq!(
        size_of(11 * 8),
        Ok(ImageSize::Known {
            width: 2,
            height: 1
        })
    );
    assert_eq!(
        size_of(10 * 8 + 4),
        Ok(ImageSize::Invalid {
            reason: "the header is cut off".to_owned()
        })
    );
}

#[test]
fn the_sample_draws() {
    let sample = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/samples/gradient.ppm"));

    let drawn = image(sample, "PPM");

    assert_eq!((drawn.width, drawn.height), (128, 64));
    assert_eq!(drawn.pixels.len(), 128 * 64 * 3);
}
