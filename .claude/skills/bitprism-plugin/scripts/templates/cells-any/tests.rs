use plugin_api::check;

use super::*;

fn render(bytes: &[u8], bit_count: u64) -> Vec<Cell> {
    let cells = __TYPE__::render(RenderInput::new(bytes, bit_count)).unwrap();
    check::cells(&cells, bit_count, 0).unwrap();
    cells
}

fn texts(cells: &[Cell]) -> Vec<&str> {
    cells.iter().map(|cell| cell.text.as_str()).collect()
}

/// `count` bits of `bytes` from bit `start`, packed again from bit 0, as BitPrism hands a chunk
/// or a stretch that starts at a cell.
fn slice(bytes: &[u8], start: u64, count: u64) -> Vec<u8> {
    let all = RenderInput::new(bytes, bytes.len() as u64 * 8);
    let mut out = vec![0; count.div_ceil(8) as usize];
    for index in 0..count {
        if all.bit(start + index).unwrap() {
            out[(index / 8) as usize] |= 1 << (index % 8);
        }
    }
    out
}

/// Something with cells of several lengths. Better: a sample file written by a separate script
/// in `samples/`, read with `include_bytes!`.
fn sample() -> Vec<u8> {
    let mut bytes = vec![0; 5];
    bytes.extend([0xAB; 3]);
    bytes.push(1);
    bytes.extend([0xFF; 700]);
    bytes
}

#[test]
fn exports_what_its_metadata_shows() {
    check::plugin::<__TYPE__>().unwrap();
}

#[test]
fn cuts_runs_of_equal_bytes() {
    let bytes = sample();
    let cells = render(&bytes, bytes.len() as u64 * 8);

    assert_eq!(texts(&cells), ["00 × 5", "AB × 3", "01 × 1", "FF × 700"]);
}

#[test]
fn a_short_last_byte_is_a_cell_of_its_own() {
    assert_eq!(texts(&render(&[7, 7, 7], 20)), ["07 × 2", "?"]);
}

#[test]
fn measure_cuts_as_render_does_wherever_a_chunk_ends() {
    let bytes = sample();
    let total = bytes.len() as u64 * 8;
    let cells = render(&bytes, total);
    // Chunks longer than the longest cell, as BitPrism's are (256 KiB).
    for chunk in [MAX_CELL_BITS + 8, MAX_CELL_BITS + 13, total] {
        let mut lengths = Vec::new();
        let mut start = 0;
        while start < total {
            let count = chunk.min(total - start);
            let last = start + count == total;
            let input = ScanInput::new(slice(&bytes, start, count), count)
                .at(start)
                .last(last);
            let measured = __TYPE__::measure(input).unwrap();
            check::measured(&measured, count, last).unwrap();
            start += measured.iter().sum::<u64>();
            lengths.extend(measured);
        }
        check::same_cuts(&lengths, &cells).unwrap();
    }
}

#[test]
fn each_cell_reads_the_same_on_its_own() {
    let bytes = sample();
    let total = bytes.len() as u64 * 8;
    let cells = render(&bytes, total);
    let mut start = 0;
    for (index, cell) in cells.iter().enumerate() {
        let alone = render(&slice(&bytes, start, total - start), total - start);
        assert_eq!(alone, cells[index..], "from cell {index}");
        start += cell.bit_len;
    }
}

/// `measure` gets chunks of 256 KiB with 5 s each; `render` gets what is on screen with 80 ms.
/// Time them in wasm with the skill's `scripts/wasm_test.py <crate> time_ --ignored`; native runs
/// are faster. Make the data as slow for your format as you can.
#[test]
#[ignore = "times a measure chunk"]
fn time_a_measure_chunk() {
    let bytes: Vec<u8> = (0..256 * 1024).map(|index| (index / 3) as u8).collect();
    let bit_count = bytes.len() as u64 * 8;
    let started = std::time::Instant::now();
    __TYPE__::measure(ScanInput::new(bytes, bit_count)).unwrap();
    eprintln!("256 KiB measured in {:?}", started.elapsed());
}
