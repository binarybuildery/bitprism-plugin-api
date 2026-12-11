use plugin_api::check;

use super::*;

const MAX_LINES: u64 = 4096;

fn graph(bytes: &[u8], base_bit_addr: u64) -> GraphOutput {
    let input = GraphInput::new(bytes, bytes.len() as u64 * 8)
        .at(base_bit_addr)
        .max_lines(MAX_LINES);
    let output = __TYPE__::graph(input).unwrap();
    check::graph(&output, base_bit_addr, bytes.len() as u64 * 8, MAX_LINES).unwrap();
    output
}

fn mnemonics(block: &Block) -> Vec<&str> {
    block.lines.iter().map(|line| line.text.as_str()).collect()
}

#[test]
fn exports_what_its_metadata_shows() {
    check::plugin::<__TYPE__>().unwrap();
}

#[test]
fn a_branch_splits_blocks_and_joins_again() {
    // 0: op; 1: jz 5; 3: op; 4: op; 5: ret
    let output = graph(&[0x01, 0xF1, 0x02, 0x03, 0x04, 0xFF], 0);

    let blocks: Vec<_> = output.blocks.iter().map(mnemonics).collect();
    assert_eq!(blocks, [vec!["op", "jz"], vec!["op", "op"], vec!["ret"]]);
    let edges: Vec<_> = output.edges.iter().map(|e| (e.from, e.to, e.kind)).collect();
    assert_eq!(
        edges,
        [
            (0, 2, EdgeKind::Taken),
            (0, 1, EdgeKind::NotTaken),
            (1, 2, EdgeKind::Fallthrough),
        ]
    );
}

#[test]
fn lines_sit_at_their_bit_in_the_file() {
    let output = graph(&[0x01, 0xFF], 800);

    assert_eq!(output.blocks[0].lines[1].bit_addr, 808);
    assert_eq!(output.end_bit_addr, 816);
}

#[test]
fn an_instruction_cut_off_at_the_end_is_left_out() {
    let output = graph(&[0x01, 0xF0], 0);

    assert_eq!(output.end_bit_addr, 8);
}
