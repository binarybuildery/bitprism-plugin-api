use plugin_api::check;

use super::*;
use crate::bus::MAX_IDLE;

/// The sample capture, written by `samples/make_bus.py` apart from this plugin.
const SAMPLE: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/samples/bus.bin"));

fn sample_bits() -> u64 {
    SAMPLE.len() as u64 * 8
}

fn render(bytes: &[u8], bit_count: u64) -> Vec<Cell> {
    let cells = CanFrames::render(RenderInput::new(bytes, bit_count)).unwrap();
    check::cells(&cells, bit_count, 0).unwrap();
    cells
}

fn texts(cells: &[Cell]) -> Vec<&str> {
    cells
        .iter()
        .map(|cell| {
            assert_eq!(cell.detail, None, "BitPrism draws a detail over long texts");
            cell.text.as_str()
        })
        .collect()
}

/// `count` bits of `bytes` from bit `start`, packed again from bit 0.
fn slice(bytes: &[u8], start: u64, count: u64) -> Vec<u8> {
    let all = RenderInput::new(bytes, bytes.len() as u64 * 8);
    let bits: Vec<bool> = (start..start + count)
        .map(|index| all.bit(index).unwrap())
        .collect();
    send::pack(&bits)
}

fn encode(text: &str) -> Result<EncodeOutput, Error> {
    CanFrames::encode(EncodeInput::new(text))
}

/// The bus bits of `frames`, back to back.
fn bus(frames: &[&str]) -> (Vec<u8>, u64) {
    let bits: Vec<bool> = frames
        .iter()
        .flat_map(|text| send::bits(&send::parse(text).unwrap()))
        .collect();
    (send::pack(&bits), bits.len() as u64)
}

#[test]
fn exports_what_its_metadata_shows() {
    check::plugin::<CanFrames>().unwrap();
}

#[test]
fn the_crc_is_crc_15_can() {
    // The check value of CRC-15/CAN: the CRC of the ASCII digits 1 to 9.
    let crc = b"123456789"
        .iter()
        .flat_map(|byte| (0..8).rev().map(move |shift| byte >> shift & 1 == 1))
        .fold(0, bus::crc_add);
    assert_eq!(crc, 0x059E);
}

#[test]
fn reads_the_sample() {
    let cells = render(SAMPLE, sample_bits());

    assert_eq!(
        texts(&cells),
        [
            "idle × 20",
            "123#DEADBEEF",
            "idle × 12",
            "7FF#",
            "000#0000000000000000",
            "idle × 4",
            "1F334455#1122334455667788",
            "321#R4",
            "0A5#C0FFEE  CRC 7FB6, sent 7FB7",
            "456#01  no ACK",
            "100#0F",
            "5A5#0102030405060708  DLC 12",
            // 222#42 broken off by an error flag: six dominant bits.
            "stuff error in data of 222",
            "idle × 19",
        ]
    );
    assert_eq!(cells[8].color, Some(Color::Critical));
    assert_eq!(cells[9].color, Some(Color::Caution));
    assert!(matches!(cells[1].color, Some(Color::Series(_))));
    assert_eq!(cells[0].color, Some(Color::Muted));
}

#[test]
fn encodes_frames_as_the_sample_sends_them() {
    let cells = render(SAMPLE, sample_bits());
    let mut start = 0;
    for cell in &cells {
        let sent = ["123#", "7FF#", "000#", "1F334455#", "321#", "100#"]
            .iter()
            .any(|prefix| cell.text.starts_with(prefix));
        if sent {
            let encoded = encode(&cell.text).unwrap();
            check::encoded(&encoded).unwrap();
            assert_eq!(encoded.bit_count, cell.bit_len, "{}", cell.text);
            assert_eq!(
                encoded.bytes,
                slice(SAMPLE, start, cell.bit_len),
                "{}",
                cell.text
            );
        }
        start += cell.bit_len;
    }
}

#[test]
fn a_stuff_bit_may_follow_the_crc() {
    // 100#0F's CRC ends in five equal bits (see `samples/make_bus.py`).
    let (bytes, bit_count) = bus(&["100#0F"]);

    assert_eq!(texts(&render(&bytes, bit_count)), ["100#0F"]);
}

#[test]
fn encoding_round_trips() {
    for text in [
        "123#",
        "7FF#FFFFFFFFFFFFFFFF",
        "00000000#00",
        "1FFFFFFF#R8",
        "321#R",
    ] {
        let (bytes, bit_count) = bus(&[text]);
        assert_eq!(texts(&render(&bytes, bit_count)), [text]);
    }
    let dotted = encode("123#DE.AD.BE.EF").unwrap();
    assert_eq!(dotted, encode("123#deadbeef").unwrap());
}

#[test]
fn encode_rejects_what_is_no_frame() {
    for text in [
        "",
        "123",
        "12#00",
        "800#00",
        "123#0",
        "123#zz",
        "123#001122334455667788",
        "123#R9",
        "20000000#00",
        "123#DE AD",
    ] {
        assert!(encode(text).is_err(), "{text:?}");
    }
}

#[test]
fn measure_cuts_as_render_does_whatever_the_chunks() {
    let cells = render(SAMPLE, sample_bits());
    // Any chunk longer than the longest piece, as BitPrism's are.
    for chunk in [200, 257, 333, sample_bits()] {
        let mut lengths = Vec::new();
        let mut start = 0;
        while start < sample_bits() {
            let count = chunk.min(sample_bits() - start);
            let last = start + count == sample_bits();
            let input = ScanInput::new(slice(SAMPLE, start, count), count)
                .at(start)
                .last(last);
            let measured = CanFrames::measure(input).unwrap();
            check::measured(&measured, count, last).unwrap();
            start += measured.iter().sum::<u64>();
            lengths.extend(measured);
        }
        check::same_cuts(&lengths, &cells).unwrap();
    }
}

#[test]
fn a_chunk_shorter_than_a_frame_is_refused() {
    let (bytes, _) = bus(&["123#DEADBEEF"]);

    assert!(CanFrames::measure(ScanInput::new(bytes, 30)).is_err());
}

#[test]
fn each_cell_reads_the_same_on_its_own() {
    let cells = render(SAMPLE, sample_bits());
    let mut start = 0;
    for (index, cell) in cells.iter().enumerate() {
        let rest = sample_bits() - start;
        let alone = render(&slice(SAMPLE, start, rest), rest);
        assert_eq!(alone, cells[index..], "from cell {index}");
        start += cell.bit_len;
    }
}

#[test]
fn a_frame_cut_off_says_where() {
    let (bytes, _) = bus(&["123#DEADBEEF"]);

    let cells = render(&bytes, 30);

    assert_eq!(texts(&cells), ["cut off in data of 123"]);
}

#[test]
fn measure_stops_before_a_piece_that_may_go_on() {
    let (bytes, bit_count) = bus(&["123#DEADBEEF", "456#01"]);
    let first = render(&bytes, bit_count)[0].bit_len;

    let measured = CanFrames::measure(ScanInput::new(bytes.clone(), first + 30)).unwrap();

    assert_eq!(measured, [first]);
}

#[test]
fn a_long_idle_stretch_is_cut_into_pieces() {
    let bit_count = MAX_IDLE + 10;
    let bytes = vec![0xFF; bit_count.div_ceil(8) as usize];

    let cells = render(&bytes, bit_count);

    assert_eq!(
        texts(&cells),
        [format!("idle × {MAX_IDLE}").as_str(), "idle × 10"]
    );
}

#[test]
fn a_dominant_bit_where_a_recessive_belongs_is_a_form_error() {
    let mut bits = send::bits(&send::parse("123#").unwrap());
    let end_of_frame = bits.len() - 3 - 4;
    bits[end_of_frame] = false;

    let cells = render(&send::pack(&bits), bits.len() as u64);

    assert_eq!(cells[0].text, "form error in end of frame of 123");
    assert_eq!(cells[0].bit_len, end_of_frame as u64 + 1);
}

#[test]
fn a_can_fd_frame_is_named_but_not_read() {
    let mut bits = send::bits(&send::parse("123#").unwrap());
    // Start of frame, 11 ID bits, RTR, IDE, then FDF.
    bits[14] = true;

    let cells = render(&send::pack(&bits), bits.len() as u64);

    assert_eq!(texts(&cells[..1]), ["CAN FD, not read in FDF of 123"]);
    assert_eq!(cells[0].color, Some(Color::Caution));
}

#[test]
fn a_cells_own_text_encodes_notes_and_all() {
    // The prompt starts with the cell's text, notes included.
    assert_eq!(encode("456#01  no ACK").unwrap(), encode("456#01").unwrap());
    assert_eq!(
        encode("0A5#C0FFEE  CRC 7FB6, sent 7FB7").unwrap(),
        encode("0A5#C0FFEE").unwrap()
    );
}
