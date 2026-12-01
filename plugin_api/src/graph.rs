//! Leaves a variant shows as a control-flow graph ([`crate::ShownAs::Graph`]), built by `graph`.

use serde::{Deserialize, Serialize};

/// The bits of a graph leaf, starting at `base_bit_addr` in the file, for `graph`: no more than
/// BitPrism draws.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphInput {
    #[serde(with = "serde_bytes")]
    pub bits: Vec<u8>,
    pub bit_count: u64,
    pub base_bit_addr: u64,
    /// One of [`crate::Metadata::variants`].
    pub variant: Option<String>,
    /// Lines past this many are left out; the graph then ends where they start.
    pub max_lines: u64,
}

/// The control-flow graph of a [`GraphInput`]: blocks of lines, and the edges between them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphOutput {
    pub blocks: Vec<Block>,
    /// At most [`crate::check::EDGES_PER_LINE`] per line; an edge naming no block is left out.
    pub edges: Vec<Edge>,
    /// The absolute bit address one past the last line: short of the input's end when lines were
    /// left out.
    pub end_bit_addr: u64,
}

/// A straight run of lines, entered only at its first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub lines: Vec<Line>,
}

/// One line of a block, such as an instruction: its text, then a second column, such as the
/// operands after a mnemonic.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    /// Absolute bit address of its first bit.
    pub bit_addr: u64,
    pub text: String,
    #[serde(default)]
    pub detail: Option<String>,
}

/// Control passing from the end of block `from` to the start of block `to`, indices into
/// [`GraphOutput::blocks`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edge {
    pub from: u32,
    pub to: u32,
    pub kind: EdgeKind,
}

/// Why control passes along an [`Edge`], which is what its color says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeKind {
    /// A conditional branch, taken.
    Taken,
    /// A conditional branch, not taken.
    NotTaken,
    /// An unconditional branch.
    Jump,
    /// Running on into the next block.
    Fallthrough,
}
