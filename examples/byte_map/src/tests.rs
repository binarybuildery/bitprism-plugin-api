use std::collections::HashSet;

use plugin_api::check;

use super::*;
use crate::layout::MAX_PIXELS;

fn image(bytes: &[u8], variant: &str) -> Image {
    let input = ImageInput::new(bytes, bytes.len() as u64 * 8).variant(variant);
    match ByteMap::image(input).unwrap() {
        ImageOutput::Image(image) => {
            check::image(&image, u64::MAX).unwrap();
            image
        }
        ImageOutput::Invalid { reason } => panic!("not drawn: {reason}"),
    }
}

fn size(bytes: &[u8], last: bool) -> ImageSize {
    let input = ImageSizeInput::new(bytes, bytes.len() as u64 * 8)
        .last(last)
        .variant(BY_CLASS);
    ByteMap::image_size(input).unwrap()
}

fn pixel(image: &Image, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * image.width + x) * 4) as usize;
    image.pixels[at..at + 4].try_into().unwrap()
}

/// Bytes no two of which in a row are alike, as random as 256 values allow.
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
    check::plugin::<ByteMap>().unwrap();
}

#[test]
fn the_curve_visits_every_cell_once_one_step_at_a_time() {
    for side in [1, 2, 4, 8, 32] {
        let cells: Vec<_> = (0..side * side).map(|d| hilbert::cell(side, d)).collect();
        assert_eq!(cells.iter().collect::<HashSet<_>>().len(), cells.len());
        assert!(cells.iter().all(|&(x, y)| x < side && y < side));
        for step in cells.windows(2) {
            let ((x0, y0), (x1, y1)) = (step[0], step[1]);
            assert_eq!(x0.abs_diff(x1) + y0.abs_diff(y1), 1, "{step:?}");
        }
        assert_eq!(cells[0], (0, 0));
        assert_eq!(*cells.last().unwrap(), (side - 1, 0));
    }
}

#[test]
fn two_squares_join_into_one_path() {
    let layout = Layout::of(2 * 16 * 16);
    assert_eq!((layout.side, layout.squares), (16, 2));

    let last_of_first = layout.place(16 * 16 - 1);
    let first_of_second = layout.place(16 * 16);

    assert_eq!((last_of_first, first_of_second), ((15, 0), (16, 0)));
}

#[test]
fn the_map_is_never_taller_than_wide_and_at_least_half_full() {
    for len in (1..3000).chain([MAX_PIXELS - 1, MAX_PIXELS, MAX_PIXELS + 1, 256 << 20]) {
        let layout = Layout::of(len);
        let pixels = u64::from(layout.width()) * u64::from(layout.side);
        let used = len.div_ceil(layout.bytes_per_pixel);
        assert!((1..=2).contains(&layout.squares), "{len}");
        assert!(used <= pixels && used * 2 > pixels || len == 1, "{len}");
        assert!(pixels <= MAX_PIXELS, "{len}");
    }
}

#[test]
fn past_the_most_pixels_the_size_stays_the_same() {
    for len in [
        MAX_PIXELS + 1,
        MAX_PIXELS * 2,
        3 * MAX_PIXELS + 7,
        256 << 20,
    ] {
        assert_eq!(Layout::of(len).width(), 1024, "{len}");
        assert_eq!(Layout::of(len).side, 512, "{len}");
    }
}

#[test]
fn the_size_asked_for_is_the_size_drawn() {
    for len in [
        1,
        2,
        3,
        255,
        256,
        257,
        4096,
        70_000,
        MAX_PIXELS,
        MAX_PIXELS + 1,
    ] {
        let bytes = noise(len as usize);
        let drawn = image(&bytes, BY_CLASS);
        let known = ImageSize::Known {
            width: drawn.width,
            height: drawn.height,
        };
        assert_eq!(size(&bytes, true), known, "{len}");
        // More bytes follow only past the most pixels, which then is the size whatever follows.
        if len > MAX_PIXELS {
            assert_eq!(size(&bytes, false), known, "{len}");
        }
    }
}

#[test]
fn asks_for_enough_bytes_to_know_the_size() {
    assert_eq!(
        size(&[1; 100], false),
        ImageSize::NeedMore {
            bit_count: (MAX_PIXELS + 1) * 8
        }
    );
}

#[test]
fn no_bytes_no_map() {
    assert!(matches!(size(&[], true), ImageSize::Invalid { .. }));
    let input = ImageInput::new([0xFF_u8], 7);
    assert!(matches!(
        ByteMap::image(input).unwrap(),
        ImageOutput::Invalid { .. }
    ));
}

#[test]
fn bytes_are_colored_by_class_along_the_curve() {
    // Four bytes make one 2 × 2 square: top left, bottom left, bottom right, top right.
    let drawn = image(&[0x00, b'A', 0xFF, 0x90], BY_CLASS);

    assert_eq!((drawn.width, drawn.height), (2, 2));
    assert_eq!(pixel(&drawn, 0, 0), [0, 0, 0, 255]);
    assert_eq!(pixel(&drawn, 0, 1), [55, 126, 184, 255]);
    assert_eq!(pixel(&drawn, 1, 1), [255, 255, 255, 255]);
    assert_eq!(pixel(&drawn, 1, 0), [228, 26, 28, 255]);
    assert_eq!(drawn.filter, Filter::Pixelated);
}

#[test]
fn pixels_past_the_data_are_clear() {
    // Three bytes in a 2 × 2 square: the fourth cell, top right, is empty.
    let drawn = image(b"abc", BY_CLASS);

    assert_eq!(pixel(&drawn, 1, 0), [0, 0, 0, 0]);
}

#[test]
fn a_pixel_of_several_bytes_mixes_their_colors() {
    // Twice the most pixels: two bytes a pixel, a zero and an 0xFF.
    let bytes: Vec<u8> = [0x00, 0xFF].repeat(MAX_PIXELS as usize);

    let drawn = image(&bytes, BY_CLASS);

    assert_eq!((drawn.width, drawn.height), (1024, 512));
    assert_eq!(pixel(&drawn, 0, 0), [127, 127, 127, 255]);
    assert_eq!(drawn.filter, Filter::Smooth);
}

#[test]
fn entropy_is_dark_for_repeats_and_bright_for_noise() {
    let mut bytes = vec![0x41; 4096];
    bytes.extend(noise(4096));

    let drawn = image(&bytes, BY_ENTROPY);
    let colors = color::by_entropy(&bytes, 1);

    assert_eq!(colors[100], [0, 0, 4]);
    let bright = colors[6000];
    assert!(bright[0] > 240 && bright[1] > 150, "{bright:?}");
    let (x, y) = Layout::of(bytes.len() as u64).place(100);
    assert_eq!(pixel(&drawn, x, y), [0, 0, 4, 255]);
}

#[test]
fn entropy_of_fewer_bytes_than_a_window() {
    let colors = color::by_entropy(&[1, 2, 3], 1);

    assert_eq!(colors.len(), 3);
    assert_eq!(colors[0], colors[2]);
}
