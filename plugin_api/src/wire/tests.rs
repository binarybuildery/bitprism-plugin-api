use extism_convert::{FromBytesOwned as _, ToBytes as _};
use serde_json::json;

use super::NamedMsgpack;
use crate::{Cell, CellColor};

fn decode(value: &serde_json::Value) -> Cell {
    let bytes = rmp_serde::to_vec_named(value).unwrap();
    NamedMsgpack::<Cell>::from_bytes_owned(&bytes).unwrap().0
}

#[test]
fn fields_cross_by_name() {
    let bytes = NamedMsgpack(Cell::new(8, "a")).to_bytes().unwrap();
    assert!(bytes.windows(7).any(|window| window == b"bit_len"));
}

#[test]
fn a_reader_skips_fields_it_does_not_know() {
    let cell = decode(&json!({ "bit_len": 8, "text": "a", "added_later": 1 }));
    assert_eq!(cell, Cell::new(8, "a"));
}

#[test]
fn a_reader_defaults_optional_fields_it_misses() {
    let cell = decode(&json!({ "bit_len": 8, "text": "a" }));
    assert_eq!(cell.color, None);
}

#[test]
fn colors_round_trip() {
    for color in [CellColor::Muted, CellColor::Series(3)] {
        let bytes = NamedMsgpack(Cell::new(8, "a").colored(color))
            .to_bytes()
            .unwrap();
        let NamedMsgpack(cell) = NamedMsgpack::<Cell>::from_bytes_owned(&bytes).unwrap();
        assert_eq!(cell.color, Some(color));
    }
}
