//! __NAME__: a control-flow graph. Starts as a made-up machine whose bytes are instructions:
//! `F0 n` jumps `n` bytes ahead, `F1 n` jumps there if zero, `FF` returns, any other byte is a
//! plain `op`. Replace `decode` with a real instruction set; the cutting into blocks stays.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

use std::collections::{BTreeSet, HashMap};

use plugin_api::{
    Bits, Block, Edge, EdgeKind, Error, Graph, GraphInput, GraphOutput, Line, Metadata, Plugin,
    ShownAs,
};

pub struct __TYPE__;

plugin_api::export!(__TYPE__: Graph);

impl Plugin for __TYPE__ {
    fn metadata() -> Metadata {
        Metadata::new("__NAME__", env!("CARGO_PKG_VERSION"), ShownAs::Graph)
    }
}

/// One instruction: where it starts and ends in the data, and where control goes after it.
struct Instruction {
    at: usize,
    len: usize,
    mnemonic: &'static str,
    operands: String,
    flow: Flow,
}

enum Flow {
    Next,
    Jump(usize),
    /// Taken to the target, else on to the next instruction.
    Branch(usize),
    Stop,
}

impl Graph for __TYPE__ {
    /// Runs in the background (5 s) on the first 64 KiB, at most `max_lines` lines.
    fn graph(input: GraphInput) -> Result<GraphOutput, Error> {
        let max_lines = usize::try_from(input.max_lines).unwrap_or(usize::MAX);
        let program = decode(input.whole_bytes(), max_lines);
        let base = input.start();
        let bit = |byte: usize| base + byte as u64 * 8;

        // A block starts at the first instruction, at every target, and after every branch.
        let mut leaders = BTreeSet::from([0]);
        for instruction in &program {
            let next = instruction.at + instruction.len;
            match instruction.flow {
                Flow::Next => {}
                Flow::Jump(target) | Flow::Branch(target) => {
                    leaders.extend([target, next]);
                }
                Flow::Stop => {
                    leaders.insert(next);
                }
            }
        }

        let mut blocks: Vec<Vec<&Instruction>> = Vec::new();
        let mut block_at = HashMap::new();
        for instruction in &program {
            if leaders.contains(&instruction.at) || blocks.is_empty() {
                block_at.insert(instruction.at, blocks.len() as u32);
                blocks.push(Vec::new());
            }
            blocks.last_mut().unwrap().push(instruction);
        }

        // Edges by block index; one to a target that starts no block is left out.
        let mut edges = Vec::new();
        for (index, block) in blocks.iter().enumerate() {
            let from = index as u32;
            let last = block.last().unwrap();
            let next = block_at.get(&(last.at + last.len)).copied();
            let to = |target| block_at.get(&target).copied();
            let mut edge = |to: Option<u32>, kind| {
                if let Some(to) = to {
                    edges.push(Edge::new(from, to, kind));
                }
            };
            match last.flow {
                Flow::Next => edge(next, EdgeKind::Fallthrough),
                Flow::Jump(target) => edge(to(target), EdgeKind::Jump),
                Flow::Branch(target) => {
                    edge(to(target), EdgeKind::Taken);
                    edge(next, EdgeKind::NotTaken);
                }
                Flow::Stop => {}
            }
        }

        let end = program.last().map_or(0, |last| last.at + last.len);
        let blocks = blocks
            .into_iter()
            .map(|block| {
                Block::new(
                    block
                        .into_iter()
                        .map(|i| Line::new(bit(i.at), i.mnemonic).with_detail(i.operands.clone()))
                        .collect(),
                )
            })
            .collect();
        Ok(GraphOutput::new(blocks, edges, bit(end)))
    }
}

/// The instructions `bytes` start with, at most `max_lines`, stopping before one that runs past
/// them.
fn decode(bytes: &[u8], max_lines: usize) -> Vec<Instruction> {
    let mut program = Vec::new();
    let mut at = 0;
    while at < bytes.len() && program.len() < max_lines {
        let (len, mnemonic, flow) = match bytes[at] {
            0xF0 | 0xF1 => {
                let Some(&offset) = bytes.get(at + 1) else {
                    break;
                };
                let target = at + 2 + usize::from(offset);
                match bytes[at] {
                    0xF0 => (2, "jmp", Flow::Jump(target)),
                    _ => (2, "jz", Flow::Branch(target)),
                }
            }
            0xFF => (1, "ret", Flow::Stop),
            _ => (1, "op", Flow::Next),
        };
        let operands = match flow {
            Flow::Jump(target) | Flow::Branch(target) => format!("{target:#x}"),
            Flow::Next => format!("{:#04x}", bytes[at]),
            Flow::Stop => String::new(),
        };
        program.push(Instruction {
            at,
            len,
            mnemonic,
            operands,
            flow,
        });
        at += len;
    }
    program
}

#[cfg(test)]
mod tests;
