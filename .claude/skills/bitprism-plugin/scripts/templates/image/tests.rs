use plugin_api::check;

use super::*;

fn size(bytes: &[u8], last: bool) -> ImageSize {
    let input = ImageSizeInput::new(bytes, bytes.len() as u64 * 8).last(last);
    __TYPE__::image_size(input).unwrap()
}

fn image(bytes: &[u8]) -> Image {
    let input = ImageInput::new(bytes, bytes.len() as u64 * 8);
    match __TYPE__::image(input).unwrap() {
        ImageOutput::Image(image) => {
            check::image(&image, u64::MAX).unwrap();
            image
        }
        ImageOutput::Invalid { reason } => panic!("not drawn: {reason}"),
    }
}

#[test]
fn exports_what_its_metadata_shows() {
    check::plugin::<__TYPE__>().unwrap();
}

#[test]
fn the_size_asked_for_is_the_size_drawn() {
    for len in [1, 255, 256, 257, MAX_BYTES, MAX_BYTES + 1, 3 * MAX_BYTES] {
        let bytes = vec![7; len];
        let drawn = image(&bytes);
        let known = ImageSize::Known {
            width: drawn.width,
            height: drawn.height,
        };
        // BitPrism first sends at most 64 KiB, `last` unset when more follow.
        let head = &bytes[..len.min(64 * 1024)];
        assert_eq!(size(head, head.len() == len), known, "{len}");
        assert!(drawn.height <= drawn.width * 4, "a tall image becomes huge");
    }
}

#[test]
fn no_bytes_say_why() {
    assert!(matches!(size(&[], true), ImageSize::Invalid { .. }));
}

/// Writes the picture of the file in `PREVIEW_INPUT`, for the variant in `PREVIEW_VARIANT` if set,
/// to `<PREVIEW_OUT or the input>.ppm`, to look at:
///
/// `PREVIEW_INPUT=some.bin PREVIEW_OUT=/tmp/some cargo test --release preview -- --ignored --nocapture`
///
/// then turn it into a PNG with the skill's `scripts/ppm2png.py`.
#[test]
#[ignore = "writes a preview of PREVIEW_INPUT"]
fn preview() {
    let path = std::env::var("PREVIEW_INPUT").expect("PREVIEW_INPUT names a file");
    let bytes = std::fs::read(&path).unwrap();
    let mut input = ImageInput::new(bytes.as_slice(), bytes.len() as u64 * 8);
    if let Ok(variant) = std::env::var("PREVIEW_VARIANT") {
        input = input.variant(variant);
    }
    let drawn = match __TYPE__::image(input).unwrap() {
        ImageOutput::Image(image) => image,
        ImageOutput::Invalid { reason } => panic!("not drawn: {reason}"),
    };
    check::image(&drawn, u64::MAX).unwrap();
    let channels = drawn.format.bytes_per_pixel() as usize;
    let mut out = format!("P6 {} {} 255\n", drawn.width, drawn.height).into_bytes();
    for pixel in drawn.pixels.chunks(channels) {
        match channels {
            1 => out.extend([pixel[0]; 3]),
            // Clear pixels on a dark gray, as on a dark editor background.
            4 => out.extend(pixel[..3].iter().map(|&c| {
                let alpha = u32::from(pixel[3]);
                ((u32::from(c) * alpha + 40 * (255 - alpha)) / 255) as u8
            })),
            _ => out.extend(pixel),
        }
    }
    let target = format!("{}.ppm", std::env::var("PREVIEW_OUT").unwrap_or(path));
    std::fs::write(&target, out).unwrap();
    eprintln!("wrote {target}");
}

/// The largest data BitPrism hands `image` is 256 MiB, with 5 s. Time it in wasm with the
/// skill's `scripts/wasm_test.py <crate> time_the_largest_input --ignored`; native runs are faster.
/// Make the data as slow for your format as you can.
#[test]
#[ignore = "times the largest input"]
fn time_the_largest_input() {
    let bytes = vec![7_u8; 256 << 20];
    let started = std::time::Instant::now();
    image(&bytes);
    eprintln!("256 MiB drawn in {:?}", started.elapsed());
}
