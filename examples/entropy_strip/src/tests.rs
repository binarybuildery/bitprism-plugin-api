use plugin_api::check;

use super::*;

/// Seven blocks of 256 bytes and 100 bytes of text, written by `samples/make_blocks.py` apart
/// from this plugin.
const SAMPLE: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/samples/blocks.bin"));

/// The entropy of each block of [`SAMPLE`], as `make_blocks.py` prints it.
const SAMPLE_ENTROPY: [f64; 8] = [0.0, 1.0, 4.1553, 4.0, 8.0, 7.1906, 7.1799, 4.1299];

fn render(bytes: &[u8], bit_count: u64, variant: &str) -> Vec<Cell> {
    let input = RenderInput::new(bytes, bit_count).variant(variant);
    let cells = EntropyStrip::render(input).unwrap();
    check::cells(&cells, bit_count, block_bytes(Some(variant)) * 8).unwrap();
    cells
}

fn texts(cells: &[Cell]) -> Vec<&str> {
    cells.iter().map(|cell| cell.text.as_str()).collect()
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
    check::plugin::<EntropyStrip>().unwrap();
}

#[test]
fn measures_the_sample_as_python_does() {
    for (block, expected) in SAMPLE.chunks(256).zip(SAMPLE_ENTROPY) {
        let measured = entropy(block);
        assert!(
            (measured - expected).abs() < 1e-4,
            "{measured} ≠ {expected}"
        );
    }
}

#[test]
fn labels_and_colors_the_sample_by_band() {
    let cells = render(SAMPLE, SAMPLE.len() as u64 * 8, "256 B");

    assert_eq!(
        texts(&cells),
        [
            "0.00 flat",
            "1.00 low",
            "4.16 low",
            "4.00 low",
            "8.00 random",
            "7.19 random",
            "7.18 random",
            "4.13",
        ]
    );
    let (muted, info, critical) = (Color::Muted, Color::Info, Color::Critical);
    assert_eq!(
        cells
            .iter()
            .map(|cell| cell.color.unwrap())
            .collect::<Vec<_>>(),
        [muted, info, info, info, critical, critical, critical, muted]
    );
    // The last block is short, 100 bytes: measured, but in no band.
    assert_eq!(cells[7].bit_len, 800);
}

#[test]
fn random_entropy_is_what_random_bytes_measure() {
    // Means of the entropy of random blocks, as `samples/random_entropy.py` measures them.
    for (n, measured) in [(100, 6.2866), (256, 7.1744), (1024, 7.8088)] {
        let expected = random_entropy(n);
        assert!(
            (measured - expected).abs() < 0.005,
            "{n}: {measured} ≠ {expected}"
        );
    }
    assert!(random_entropy(65536) > 7.99);
}

#[test]
fn bands_follow_the_share_of_random() {
    let random = random_entropy(256);
    assert_eq!(Band::of(0.5, random), Band::Flat);
    assert_eq!(Band::of(0.6 * random, random), Band::Low);
    assert_eq!(Band::of(0.8 * random, random), Band::Medium);
    assert_eq!(Band::of(0.9 * random, random), Band::High);
    assert_eq!(Band::of(0.99 * random, random), Band::Random);
}

#[test]
fn larger_blocks_measure_more_bytes_a_cell() {
    let bytes = noise(4096 * 2 + 1000);
    for (variant, cells) in [("256 B", 36), ("1 KiB", 9), ("4 KiB", 3)] {
        let drawn = render(&bytes, bytes.len() as u64 * 8, variant);
        assert_eq!(drawn.len(), cells, "{variant}");
        assert!(
            drawn[0].text.ends_with("random"),
            "{variant}: {}",
            drawn[0].text
        );
    }
}

#[test]
fn a_short_last_block_is_still_measured_or_marked() {
    // 256 bytes, then 20 bytes and 3 bits, then (alone) 7 bytes.
    let mut bytes = noise(277);
    let cells = render(&bytes, 276 * 8 + 3, "256 B");
    assert_eq!(cells[1].bit_len, 20 * 8 + 3);
    assert!(cells[1].text.parse::<f64>().is_ok(), "{}", cells[1].text);

    bytes.truncate(7);
    let cells = render(&bytes, 7 * 8, "256 B");
    assert_eq!(texts(&cells), ["?"]);
    assert_eq!(cells[0].color, Some(Color::Muted));
}

/// A render gets 80 ms. Time a megabyte of random 256-byte blocks in wasm with the skill's
/// `scripts/wasm_test.py <crate> time_ --ignored`; native runs are faster.
#[test]
#[ignore = "times a large render"]
fn time_a_megabyte_of_blocks() {
    let bytes = noise(1 << 20);
    for (variant, _) in BLOCKS {
        let started = std::time::Instant::now();
        render(&bytes, bytes.len() as u64 * 8, variant);
        eprintln!("1 MiB in {variant} blocks: {:?}", started.elapsed());
    }
}
