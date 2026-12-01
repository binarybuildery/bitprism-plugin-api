use super::*;
use crate::{Block, Cells, Edge, EdgeKind, Line, Link, PixelFormat, Variant};

fn cells_of(lengths: &[u64]) -> Vec<Cell> {
    lengths.iter().map(|&len| Cell::new(len, "x")).collect()
}

#[test]
fn cells_cover_exactly_and_fixed_ones_keep_their_size() {
    cells(&cells_of(&[8, 8, 4]), 20, 8).unwrap();
    cells(&cells_of(&[3, 9]), 12, 0).unwrap();
    assert_eq!(
        cells(&cells_of(&[8, 8]), 20, 8),
        Err(Broken::Coverage {
            covered: 16,
            bits: 20
        })
    );
    assert_eq!(
        cells(&cells_of(&[4, 8, 8]), 20, 8),
        Err(Broken::CellSize {
            index: 0,
            bit_len: 4,
            expected: 8
        })
    );
    assert!(cells(&cells_of(&[0, 8]), 8, 0).is_err());
    assert!(cells(&[], 0, 0).is_err());
}

#[test]
fn a_measured_chunk_may_stop_short_unless_last() {
    measured(&[8, 8], 20, false).unwrap();
    assert!(measured(&[8, 8], 20, true).is_err());
    assert!(measured(&[8, 16], 20, false).is_err());
    measured(&[], 0, true).unwrap();
    measured(&[], 24, false).unwrap();
    assert!(measured(&[0, 24], 24, true).is_err());
    assert!(measured(&[u64::MAX, 2], 24, false).is_err());
}

#[test]
fn measure_must_cut_as_render_does() {
    same_cuts(&[8, 16], &cells_of(&[8, 16])).unwrap();
    assert_eq!(
        same_cuts(&[8, 16], &cells_of(&[8, 8, 8])),
        Err(Broken::Cuts { index: 1 })
    );
    assert_eq!(
        same_cuts(&[8], &cells_of(&[8, 8])),
        Err(Broken::Cuts { index: 1 })
    );
}

#[test]
fn links_come_only_from_what_was_read() {
    let output = |source, consumed_bits| LinksOutput {
        links: vec![Link { source, target: 0 }],
        consumed_bits,
    };
    links(&output(100, 8), 100, 16, false).unwrap();
    assert_eq!(
        links(&output(108, 8), 100, 16, false),
        Err(Broken::LinkOutside { source: 108 })
    );
    assert!(links(&output(100, 8), 100, 16, true).is_err());
}

fn line(bit_addr: u64) -> Line {
    Line {
        bit_addr,
        text: "nop".to_owned(),
        detail: None,
    }
}

#[test]
fn a_graph_keeps_its_lines_in_order_inside_what_it_read() {
    let graph_of = |addrs: &[u64], edges: usize, end_bit_addr| GraphOutput {
        blocks: vec![Block {
            lines: addrs.iter().map(|&addr| line(addr)).collect(),
        }],
        edges: vec![
            Edge {
                from: 0,
                to: 0,
                kind: EdgeKind::Jump
            };
            edges
        ],
        end_bit_addr,
    };
    graph(&graph_of(&[64, 72], 8, 80), 64, 32, 10).unwrap();
    assert!(graph(&graph_of(&[72, 64], 0, 80), 64, 32, 10).is_err());
    assert!(graph(&graph_of(&[64, 72], 9, 80), 64, 32, 10).is_err());
    assert!(graph(&graph_of(&[64, 72], 0, 200), 64, 32, 10).is_err());
    assert!(graph(&graph_of(&[64, 72], 0, 80), 64, 32, 1).is_err());
}

#[test]
fn an_image_holds_exactly_its_pixels() {
    let image_of = |width, height, bytes| Image {
        width,
        height,
        format: PixelFormat::Rgb8,
        pixels: vec![0; bytes],
        filter: crate::Filter::Smooth,
    };
    image(&image_of(2, 2, 12), 4).unwrap();
    assert!(image(&image_of(2, 2, 11), 4).is_err());
    assert!(image(&image_of(0, 2, 0), 4).is_err());
    assert!(image(&image_of(4, 2, 24), 4).is_err());
}

#[test]
fn metadata_names_one_look_per_type() {
    let cells = || ShownAs::Cells(Cells::fixed(8));
    metadata(&Metadata::new("A", "1", cells()).key('a')).unwrap();
    assert!(metadata(&Metadata::with_variants("A", "1", [])).is_err());
    let mut both = Metadata::with_variants("A", "1", [Variant::new("LE", cells())]);
    both.shown_as = Some(cells());
    assert!(metadata(&both).is_err());
    let keyed = Metadata::with_variants("A", "1", [Variant::new("LE", cells())]).key('a');
    assert!(metadata(&keyed).is_err());
}

#[test]
fn metadata_refuses_what_bitprism_cannot_show() {
    let refused = [
        Metadata::new(" ", "1", ShownAs::Text),
        Metadata::new(
            "A",
            "1",
            ShownAs::Cells(Cells::fixed(MAX_BITS_PER_CELL + 1)),
        ),
        Metadata::new("A", "1", ShownAs::Cells(Cells::fixed(8).sample_text(""))),
        Metadata::new("A", "1", ShownAs::Text).key('\n'),
        Metadata::with_variants(
            "A",
            "1",
            [
                Variant::new("LE", ShownAs::Text),
                Variant::new("LE", ShownAs::Graph),
            ],
        ),
        Metadata::with_variants("A", "1", [Variant::new("LE", ShownAs::Text).group(" ")]),
    ];
    for meta in refused {
        assert!(metadata(&meta).is_err(), "{meta:?}");
    }
}
