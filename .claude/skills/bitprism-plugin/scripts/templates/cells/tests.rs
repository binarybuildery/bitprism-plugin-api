use plugin_api::check;

use super::*;

fn render(bytes: &[u8], bit_count: u64) -> Vec<Cell> {
    let cells = __TYPE__::render(RenderInput::new(bytes, bit_count)).unwrap();
    check::cells(&cells, bit_count, CELL_BITS).unwrap();
    cells
}

fn texts(cells: &[Cell]) -> Vec<&str> {
    cells.iter().map(|cell| cell.text.as_str()).collect()
}

#[test]
fn exports_what_its_metadata_shows() {
    check::plugin::<__TYPE__>().unwrap();
}

#[test]
fn renders_whole_cells_and_a_short_last_one() {
    assert_eq!(texts(&render(&[1, 0, 0xFF, 0xFF, 7], 40)), ["1", "65535", "?"]);
}

#[test]
fn typed_values_round_trip() {
    let encoded = __TYPE__::encode(EncodeInput::new("513")).unwrap();
    check::encoded(&encoded).unwrap();
    assert_eq!(encoded.bit_count, CELL_BITS);
    assert_eq!(texts(&render(&encoded.bytes, encoded.bit_count)), ["513"]);
}

#[test]
fn typing_something_else_is_refused() {
    for text in ["", "x", "65536", "-1"] {
        assert!(__TYPE__::encode(EncodeInput::new(text)).is_err(), "{text:?}");
    }
}
