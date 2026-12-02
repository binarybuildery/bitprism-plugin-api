//! Scans over a type of cells of any size, chunk by chunk: `measure` cuts the cells without
//! rendering them, `links` finds where they point.

use serde::{Deserialize, Serialize};

/// One chunk of a type's bits, starting at `base_bit_addr` in the file, for `measure` and
/// `links`. A long range comes chunk by chunk, each starting where the one before stopped.
///
/// `measure` answers with the bit length of each cell, in order, exactly as `render` would cut
/// them. Unless `last`, it may stop before a cell that could run past the chunk; the next chunk
/// then starts there. With `last`, the cells cover all `bit_count` bits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ScanInput {
    #[serde(with = "serde_bytes")]
    pub bits: Vec<u8>,
    pub bit_count: u64,
    pub base_bit_addr: u64,
    /// No more bits follow this chunk.
    pub last: bool,
    /// One of [`crate::Metadata::variants`], or `None` when the plugin declares none.
    pub variant: Option<String>,
}

/// What `links` found in a [`ScanInput`]: the places its cells point to, and how many of its
/// bits it read. Unless `last`, it may stop before a cell that could run past the chunk.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinksOutput {
    pub links: Vec<Link>,
    pub consumed_bits: u64,
}

/// A cell that points elsewhere in the file, such as a jump to its target. Both are absolute bit
/// addresses: `source` where the cell starts, `target` where it points.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Link {
    pub source: u64,
    pub target: u64,
}

bits_input!(ScanInput { last: bool = false });

impl LinksOutput {
    #[must_use]
    pub const fn new(links: Vec<Link>, consumed_bits: u64) -> Self {
        Self {
            links,
            consumed_bits,
        }
    }
}

impl Link {
    #[must_use]
    pub const fn new(source: u64, target: u64) -> Self {
        Self { source, target }
    }
}
