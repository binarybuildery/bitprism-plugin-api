use plugin_api::check;

use super::*;

/// Text, a counter and text again, written by `samples/make_pairs.py` apart from this plugin.
const SAMPLE: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/samples/pairs.bin"));

fn size(bytes: &[u8], last: bool) -> ImageSize {
    let input = ImageSizeInput::new(bytes, bytes.len() as u64 * 8).last(last);
    let size = Digraph::image_size(input).unwrap();
    if let ImageSize::Known { width, height } = size {
        check::image_size(width, height, u64::MAX).unwrap();
    }
    size
}

fn image(bytes: &[u8]) -> Image {
    let input = ImageInput::new(bytes, bytes.len() as u64 * 8);
    match Digraph::image(input).unwrap() {
        ImageOutput::Image(image) => {
            check::image(&image, u64::MAX).unwrap();
            image
        }
        ImageOutput::Invalid { reason } => panic!("not drawn: {reason}"),
    }
}

fn pixel(image: &Image, x: u32, y: u32) -> [u8; 3] {
    let at = ((y * image.width + x) * 3) as usize;
    image.pixels[at..at + 3].try_into().unwrap()
}

/// The sum of a pixel's channels.
fn brightness(image: &Image, x: u8, y: u8) -> u32 {
    pixel(image, x.into(), y.into())
        .iter()
        .map(|&c| u32::from(c))
        .sum()
}

fn lit(image: &Image) -> Vec<(u32, u32)> {
    (0..SIDE)
        .flat_map(|y| (0..SIDE).map(move |x| (x, y)))
        .filter(|&(x, y)| pixel(image, x, y) != [0, 0, 0])
        .collect()
}

/// Bytes that look random, from xorshift: as many distinct pairs as can be.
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
    check::plugin::<Digraph>().unwrap();
}

#[test]
fn the_first_byte_is_across_and_the_next_down() {
    let drawn = image(&[1, 2]);

    assert_eq!((drawn.width, drawn.height), (SIDE, SIDE));
    assert_eq!(lit(&drawn), [(1, 2)]);
    assert_eq!(pixel(&drawn, 1, 2), MAGMA[4]);
    assert_eq!(drawn.filter, Filter::Pixelated);
}

#[test]
fn counts_the_sample_as_python_does() {
    let drawn = image(SAMPLE);

    // make_pairs.py: 340 distinct pairs, the most common `e ` (65 20).
    assert_eq!(lit(&drawn).len(), 340);
    assert_eq!(pixel(&drawn, 0x65, 0x20), MAGMA[4]);
    // The counter: each byte followed by the next one, a line just under the diagonal.
    for byte in 0..255 {
        assert_ne!(pixel(&drawn, byte, byte + 1), [0, 0, 0], "{byte:02X}");
    }
}

#[test]
fn a_pair_seen_once_stays_visible_beside_a_common_one() {
    let mut bytes = vec![0_u8; 1 << 20];
    bytes.push(0xAB);

    let drawn = image(&bytes);

    // A million to one, and still well clear of black.
    assert!(brightness(&drawn, 0x00, 0xAB) > 100);
    assert_eq!(pixel(&drawn, 0, 0), MAGMA[4]);
}

#[test]
fn more_often_is_brighter() {
    // `aa` three times, `ab` twice, `ba` once.
    let drawn = image(b"aaaabab");

    assert!(brightness(&drawn, b'a', b'a') > brightness(&drawn, b'a', b'b'));
    assert!(brightness(&drawn, b'a', b'b') > brightness(&drawn, b'b', b'a'));
}

#[test]
fn the_size_is_known_from_the_start() {
    let known = ImageSize::Known {
        width: SIDE,
        height: SIDE,
    };
    assert_eq!(size(&[], false), known);
    assert_eq!(size(&[1, 2], true), known);
    assert_eq!(size(&[0; 64 * 1024], false), known);
}

#[test]
fn fewer_than_two_bytes_say_why() {
    assert!(matches!(size(&[], true), ImageSize::Invalid { .. }));
    assert!(matches!(size(&[7], true), ImageSize::Invalid { .. }));
    for input in [
        ImageInput::new([7_u8], 8),
        // Two bytes, the second of them partial.
        ImageInput::new([7_u8, 1], 15),
    ] {
        assert!(matches!(
            Digraph::image(input).unwrap(),
            ImageOutput::Invalid { .. }
        ));
    }
}

#[test]
fn magma_runs_from_dark_to_pale() {
    assert_eq!(magma(0.0), MAGMA[0]);
    assert_eq!(magma(0.5), MAGMA[2]);
    assert_eq!(magma(1.0), MAGMA[4]);
    assert_eq!(magma(2.0), MAGMA[4]);
}

/// Writes the picture of the file in `PREVIEW_INPUT` to `<PREVIEW_OUT or the input>.ppm`, to look
/// at:
///
/// `PREVIEW_INPUT=some.bin PREVIEW_OUT=/tmp/some cargo test --release preview -- --ignored --nocapture`
///
/// then turn it into a PNG with the skill's `scripts/ppm2png.py`.
#[test]
#[ignore = "writes a preview of PREVIEW_INPUT"]
fn preview() {
    let path = std::env::var("PREVIEW_INPUT").expect("PREVIEW_INPUT names a file");
    let bytes = std::fs::read(&path).unwrap();
    let drawn = image(&bytes);
    let mut out = format!("P6 {} {} 255\n", drawn.width, drawn.height).into_bytes();
    out.extend(&drawn.pixels);
    let target = format!("{}.ppm", std::env::var("PREVIEW_OUT").unwrap_or(path));
    std::fs::write(&target, out).unwrap();
    eprintln!("wrote {target}");
}

/// The largest data BitPrism hands `image` is 256 MiB, with 5 s. Time it in wasm with the
/// skill's `scripts/wasm_test.py <crate> time_ --ignored`; native runs are faster.
#[test]
#[ignore = "times the largest input"]
fn time_the_largest_input() {
    // Noise spreads the counts over every pair; one byte repeated adds to one counter over and
    // over, each add waiting for the one before.
    for (what, bytes) in [
        ("noise", noise(256 << 20)),
        ("one byte", vec![7; 256 << 20]),
    ] {
        let started = std::time::Instant::now();
        image(&bytes);
        eprintln!("256 MiB of {what} drawn in {:?}", started.elapsed());
    }
}
