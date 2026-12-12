use plugin_api::check;

use super::*;

/// 200 records of 32 bytes, written by `samples/make_records.py` apart from this plugin: a
/// counter, the flag 0x80, a little-endian number growing by 1000, then a name in ASCII.
const SAMPLE: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/samples/records.bin"));

fn size(bytes: &[u8], last: bool, variant: &str) -> ImageSize {
    let input = ImageSizeInput::new(bytes, bytes.len() as u64 * 8)
        .last(last)
        .variant(variant);
    let size = BitPlanes::image_size(input).unwrap();
    if let ImageSize::Known { width, height } = size {
        check::image_size(width, height, u64::MAX).unwrap();
    }
    size
}

fn image(bytes: &[u8], variant: &str) -> Image {
    let input = ImageInput::new(bytes, bytes.len() as u64 * 8).variant(variant);
    match BitPlanes::image(input).unwrap() {
        ImageOutput::Image(image) => {
            check::image(&image, u64::MAX).unwrap();
            image
        }
        ImageOutput::Invalid { reason } => panic!("not drawn: {reason}"),
    }
}

/// The pixel of byte `x` in row `y` of the plane of `bit`.
fn plane_pixel(image: &Image, layout: &Layout, bit: u32, x: u64, y: u64) -> [u8; 4] {
    let (left, top) = layout.corner(bit);
    let size = image.format.bytes_per_pixel() as usize;
    let at = ((top + y) * u64::from(image.width) + left + x) as usize * size;
    image.pixels[at..at + size].try_into().unwrap()
}

/// Bytes that look random, from xorshift.
fn noise(len: usize) -> Vec<u8> {
    let mut state: u32 = 1;
    (0..len)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state >> 24) as u8
        })
        .collect()
}

#[test]
fn exports_what_its_metadata_shows() {
    check::plugin::<BitPlanes>().unwrap();
}

#[test]
fn bit_seven_is_top_left_and_bit_zero_bottom_right() {
    let drawn = image(&[0x80, 0x01], "width 16");
    let layout = Layout::of(16, 2);

    // Planes 16 wide, one row tall, a gutter of 2: four across, two down.
    assert_eq!((drawn.width, drawn.height), (4 * 16 + 3 * 2, 2 + 2));
    assert_eq!(layout.corner(7), (0, 0));
    assert_eq!(layout.corner(4), (3 * 18, 0));
    assert_eq!(layout.corner(3), (0, 3));
    assert_eq!(layout.corner(0), (3 * 18, 3));
    assert_eq!(plane_pixel(&drawn, &layout, 7, 0, 0), SET);
    assert_eq!(plane_pixel(&drawn, &layout, 7, 1, 0), CLEAR);
    assert_eq!(plane_pixel(&drawn, &layout, 0, 0, 0), CLEAR);
    assert_eq!(plane_pixel(&drawn, &layout, 0, 1, 0), SET);
    for bit in 1..7 {
        assert_eq!(plane_pixel(&drawn, &layout, bit, 0, 0), CLEAR, "{bit}");
        assert_eq!(plane_pixel(&drawn, &layout, bit, 1, 0), CLEAR, "{bit}");
    }
    // Past the data, and in the gutters, the picture is clear.
    assert_eq!(plane_pixel(&drawn, &layout, 7, 2, 0)[3], 0);
    assert_eq!(drawn.pixels[16 * 4 + 3], 0);
}

#[test]
fn the_sample_records_stand_in_columns() {
    let drawn = image(SAMPLE, "width 32");
    let layout = Layout::of(32, SAMPLE.len() as u64);
    assert_eq!(layout.rows, 200);
    let at = |bit, x, y| plane_pixel(&drawn, &layout, bit, x, y) == SET;

    for row in 0..200 {
        // Byte 0 counts the records; byte 1 is the flag 0x80.
        assert_eq!(at(0, 0, row), row % 2 == 1, "row {row}");
        assert_eq!(at(7, 0, row), row >= 128, "row {row}");
        assert!(at(7, 1, row) && !at(6, 1, row), "row {row}");
        // Bytes 2 and 3: the number, little-endian.
        let number = row * 1000 % 65536;
        assert_eq!(at(3, 2, row), number >> 3 & 1 == 1, "row {row}");
        assert_eq!(at(1, 3, row), number >> 9 & 1 == 1, "row {row}");
        // The names are ASCII: bit 7 never set, bit 5 set for letters, digits and spaces.
        for x in 4..32 {
            assert!(!at(7, x, row) && at(5, x, row), "row {row}, byte {x}");
        }
    }
}

#[test]
fn size_and_cap_for_every_width() {
    for (name, width) in WIDTHS {
        let most = Layout::most_bytes(width);
        // `image_size` can ask for no more than 1 MiB.
        assert!(most <= SIZE_BYTES, "{name}");
        // Only the length counts, so zeros will do. From `most` bytes on, the size stays the
        // same, whatever follows.
        let capped = vec![0; most as usize + 1];
        for (drawn_len, lens) in [
            (1, &[1][..]),
            (width - 1, &[width - 1]),
            (width, &[width]),
            (width + 1, &[width + 1]),
            (most, &[most - 1, most, most + 1]),
        ] {
            let drawn = image(&capped[..drawn_len as usize], name);
            let known = ImageSize::Known {
                width: drawn.width,
                height: drawn.height,
            };
            assert!(
                drawn.height <= drawn.width * 4,
                "{name}, {drawn_len}: too tall"
            );
            for &len in lens {
                let bytes = &capped[..len as usize];
                assert_eq!(size(bytes, true, name), known, "{name}, {len}");
                if len >= most {
                    assert_eq!(size(bytes, false, name), known, "{name}, {len}");
                }
            }
        }
    }
}

#[test]
fn asks_for_the_most_drawn() {
    for (name, width) in WIDTHS {
        let wanted = ImageSize::NeedMore {
            bit_count: Layout::most_bytes(width) * 8,
        };
        assert_eq!(size(&[1; 100], false, name), wanted, "{name}");
    }
}

#[test]
fn draws_no_more_than_the_most_bytes() {
    let most = Layout::most_bytes(16) as usize;
    let mut bytes = vec![0_u8; most];
    bytes.extend([0xFF; 1000]);

    let drawn = image(&bytes, "width 16");

    assert_eq!(drawn, image(&bytes[..most], "width 16"));
}

#[test]
fn a_partial_last_byte_is_left_out() {
    let input = ImageInput::new([0xFF_u8, 0x7F], 15).variant("width 16");
    let ImageOutput::Image(drawn) = BitPlanes::image(input).unwrap() else {
        panic!("not drawn");
    };
    assert_eq!(drawn, image(&[0xFF], "width 16"));
}

#[test]
fn no_bytes_say_why() {
    assert!(matches!(
        size(&[], true, "width 64"),
        ImageSize::Invalid { .. }
    ));
    let input = ImageInput::new([0xFF_u8], 7).variant("width 64");
    assert!(matches!(
        BitPlanes::image(input).unwrap(),
        ImageOutput::Invalid { .. }
    ));
}

#[test]
fn narrow_pictures_stay_sharp_and_wide_ones_smooth() {
    let bytes = noise(4096);
    assert_eq!(image(&bytes, "width 64").filter, Filter::Pixelated);
    assert_eq!(image(&bytes, "width 512").filter, Filter::Smooth);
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
    let variant = std::env::var("PREVIEW_VARIANT").unwrap_or_else(|_| WIDTHS[0].0.to_owned());
    let drawn = image(&bytes, &variant);
    let mut out = format!("P6 {} {} 255\n", drawn.width, drawn.height).into_bytes();
    for pixel in drawn.pixels.chunks(4) {
        // Clear pixels on a dark gray, as on a dark editor background.
        let alpha = u32::from(pixel[3]);
        out.extend(
            pixel[..3]
                .iter()
                .map(|&c| ((u32::from(c) * alpha + 40 * (255 - alpha)) / 255) as u8),
        );
    }
    let target = format!("{}.ppm", std::env::var("PREVIEW_OUT").unwrap_or(path));
    std::fs::write(&target, out).unwrap();
    eprintln!("wrote {target}");
}

/// The largest data BitPrism hands `image` is 256 MiB, with 5 s. Only the first
/// [`Layout::most_bytes`] are drawn, at most for the widest variant. Time it in wasm with the
/// skill's `scripts/wasm_test.py <crate> time_ --ignored`; native runs are faster.
#[test]
#[ignore = "times the largest input"]
fn time_the_largest_input() {
    let bytes = noise(256 << 20);
    for (name, _) in WIDTHS {
        let started = std::time::Instant::now();
        image(&bytes, name);
        eprintln!("256 MiB at {name} drawn in {:?}", started.elapsed());
    }
}
