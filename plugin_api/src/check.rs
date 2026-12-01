//! The rules BitPrism holds a plugin's answers to, so a plugin's own tests can hold it to them
//! too. BitPrism refuses an answer that breaks one, and shows a warning sign where it would have
//! drawn it.

use std::collections::HashSet;
use std::error::Error;
use std::fmt;

use crate::{Cell, GraphOutput, Image, LinksOutput, Metadata, ShownAs};

/// The widest cell a type may declare, so a mistyped size cannot lock the UI.
pub const MAX_BITS_PER_CELL: u64 = 65_536;

/// The edges a graph may have per line: one of each kind.
pub const EDGES_PER_LINE: u64 = 4;

/// Why BitPrism refuses an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Broken {
    Metadata(String),
    /// Cells (rendered or measured) that leave bits uncovered, run past them, or are empty.
    Coverage {
        covered: u64,
        bits: u64,
    },
    /// A cell of a fixed-size type cut to the wrong length.
    CellSize {
        index: usize,
        bit_len: u64,
        expected: u64,
    },
    /// `measure` and `render` cut the same bits differently.
    Cuts {
        index: usize,
    },
    /// A link from a cell outside the bits read.
    LinkOutside {
        source: u64,
    },
    Graph(&'static str),
    Image(String),
}

impl fmt::Display for Broken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Metadata(reason) => write!(f, "invalid metadata: {reason}"),
            Self::Coverage { covered, bits } => {
                write!(f, "returned cells covering {covered} of {bits} bits")
            }
            Self::CellSize {
                index,
                bit_len,
                expected,
            } => write!(
                f,
                "returned cell {index} of {bit_len} bits where it takes {expected}"
            ),
            Self::Cuts { index } => {
                write!(f, "measure and render cut cell {index} differently")
            }
            Self::LinkOutside { source } => {
                write!(
                    f,
                    "returned a link from bit {source}, outside the bits it read"
                )
            }
            Self::Graph(reason) => write!(f, "returned a graph that cannot be drawn: {reason}"),
            Self::Image(reason) => write!(f, "returned an image that cannot be drawn: {reason}"),
        }
    }
}

impl Error for Broken {}

/// Metadata BitPrism can show: names, one way the types are shown, cell sizes it can draw and
/// keys it can bind.
///
/// # Errors
/// The first rule `meta` breaks.
pub fn metadata(meta: &Metadata) -> Result<(), Broken> {
    let broken = |reason: &str| Err(Broken::Metadata(reason.to_owned()));
    if meta.name.trim().is_empty() {
        return broken("name must not be empty");
    }
    if meta.version.trim().is_empty() {
        return broken("version must not be empty");
    }
    match (&meta.shown_as, meta.variants.is_empty()) {
        (None, true) => return broken("a plugin without variants needs shown_as"),
        (Some(_), false) => {
            return broken("shown_as belongs to each variant when there are variants");
        }
        _ => {}
    }
    if meta.key.is_some() && !meta.variants.is_empty() {
        return broken("key belongs to each variant when there are variants");
    }
    if meta.variants.iter().any(|v| v.name.trim().is_empty()) {
        return broken("variant names must not be empty");
    }
    if meta
        .variants
        .iter()
        .any(|v| v.group.as_deref().is_some_and(|g| g.trim().is_empty()))
    {
        return broken("variant groups must not be empty");
    }
    let names: HashSet<&str> = meta.variants.iter().map(|v| v.name.as_str()).collect();
    if names.len() != meta.variants.len() {
        return broken("variant names must be unique");
    }
    for look in meta.types_shown_as() {
        let ShownAs::Cells(cells) = look else {
            continue;
        };
        if cells.bits_per_cell > MAX_BITS_PER_CELL {
            return Err(Broken::Metadata(format!(
                "bits_per_cell ({}) exceeds maximum of {MAX_BITS_PER_CELL}",
                cells.bits_per_cell
            )));
        }
        if cells.sample_text.as_deref().is_some_and(str::is_empty) {
            return broken("sample_text must not be empty");
        }
    }
    let keys = meta
        .key
        .into_iter()
        .chain(meta.variants.iter().filter_map(|v| v.key));
    for key in keys {
        if !key.is_ascii_graphic() {
            return Err(Broken::Metadata(format!(
                "key {key:?} must be a printable ASCII character"
            )));
        }
    }
    Ok(())
}

/// `render`'s cells for `bit_count` bits: non-empty cells covering exactly them, and with a fixed
/// `bits_per_cell` (not `0`), each that long but for a shorter last one.
///
/// # Errors
/// The first rule `cells` break.
pub fn cells(cells: &[Cell], bit_count: u64, bits_per_cell: u64) -> Result<(), Broken> {
    let lengths: Vec<u64> = cells.iter().map(|cell| cell.bit_len).collect();
    if lengths.is_empty() {
        return Err(Broken::Coverage {
            covered: 0,
            bits: bit_count,
        });
    }
    covered(&lengths, bit_count, true)?;
    if bits_per_cell == 0 {
        return Ok(());
    }
    let mut start = 0;
    for (index, &bit_len) in lengths.iter().enumerate() {
        let expected = bits_per_cell.min(bit_count - start);
        if bit_len != expected {
            return Err(Broken::CellSize {
                index,
                bit_len,
                expected,
            });
        }
        start += bit_len;
    }
    Ok(())
}

/// `measure`'s lengths for a chunk of `bit_count` bits: non-empty cells inside the chunk,
/// covering all of it when it is the `last`.
///
/// # Errors
/// The first rule `lengths` break.
pub fn measured(lengths: &[u64], bit_count: u64, last: bool) -> Result<(), Broken> {
    covered(lengths, bit_count, last)
}

/// `measure` cut the bits as `render` did: the same lengths, in the same order.
///
/// # Errors
/// The first cell where they differ.
pub fn same_cuts(measured: &[u64], rendered: &[Cell]) -> Result<(), Broken> {
    let mut rendered_lengths = rendered.iter().map(|cell| cell.bit_len);
    for (index, &length) in measured.iter().enumerate() {
        if rendered_lengths.next() != Some(length) {
            return Err(Broken::Cuts { index });
        }
    }
    match rendered_lengths.next() {
        Some(_) => Err(Broken::Cuts {
            index: measured.len(),
        }),
        None => Ok(()),
    }
}

/// `links`' answer for a chunk of `bit_count` bits from `base_bit_addr`: it reads inside the
/// chunk, all of it when it is the `last`, and finds links only where it read.
///
/// # Errors
/// The first rule `output` breaks.
pub fn links(
    output: &LinksOutput,
    base_bit_addr: u64,
    bit_count: u64,
    last: bool,
) -> Result<(), Broken> {
    let consumed = output.consumed_bits;
    if consumed > bit_count || (last && consumed != bit_count) {
        return Err(Broken::Coverage {
            covered: consumed,
            bits: bit_count,
        });
    }
    let read = base_bit_addr..base_bit_addr.saturating_add(consumed);
    match output
        .links
        .iter()
        .find(|link| !read.contains(&link.source))
    {
        Some(link) => Err(Broken::LinkOutside {
            source: link.source,
        }),
        None => Ok(()),
    }
}

/// `graph`'s answer for `bit_count` bits from `base_bit_addr`: it ends inside them, has at most
/// `max_lines` lines and [`EDGES_PER_LINE`] edges per line, no empty block, and its lines in order
/// before its end.
///
/// # Errors
/// The first rule `output` breaks.
pub fn graph(
    output: &GraphOutput,
    base_bit_addr: u64,
    bit_count: u64,
    max_lines: u64,
) -> Result<(), Broken> {
    let end = output.end_bit_addr;
    if end < base_bit_addr || end > base_bit_addr.saturating_add(bit_count) {
        return Err(Broken::Graph("it ends outside the bits it read"));
    }
    let lines: usize = output.blocks.iter().map(|block| block.lines.len()).sum();
    let lines = lines as u64;
    if lines > max_lines {
        return Err(Broken::Graph("it has more lines than asked for"));
    }
    if output.edges.len() as u64 > lines.saturating_mul(EDGES_PER_LINE) {
        return Err(Broken::Graph("it has more edges than its lines can branch"));
    }
    let mut at = base_bit_addr;
    for block in &output.blocks {
        if block.lines.is_empty() {
            return Err(Broken::Graph("a block has no lines"));
        }
        for line in &block.lines {
            if line.bit_addr < at || line.bit_addr >= end {
                return Err(Broken::Graph(
                    "a line lies outside the bits it read or out of order",
                ));
            }
            at = line.bit_addr;
        }
    }
    Ok(())
}

/// `image`'s picture: some pixels, at most `max_pixels`, and exactly the bytes its size takes.
///
/// # Errors
/// The first rule `image` breaks.
pub fn image(image: &Image, max_pixels: u64) -> Result<(), Broken> {
    let (width, height) = (image.width, image.height);
    let pixels = u64::from(width) * u64::from(height);
    if pixels == 0 {
        return Err(Broken::Image("it has no pixels".to_owned()));
    }
    if pixels > max_pixels {
        return Err(Broken::Image(format!(
            "{width}×{height} is more than the {max_pixels} pixels shown"
        )));
    }
    let expected = pixels * u64::from(image.format.bytes_per_pixel());
    if image.pixels.len() as u64 != expected {
        return Err(Broken::Image(format!(
            "{} bytes of pixels where {width}×{height} takes {expected}",
            image.pixels.len()
        )));
    }
    Ok(())
}

/// Non-empty `lengths` that stay inside `bits`, covering all of them when `exact`.
fn covered(lengths: &[u64], bits: u64, exact: bool) -> Result<(), Broken> {
    let covered = lengths
        .iter()
        .try_fold(0_u64, |sum, length| sum.checked_add(*length))
        .unwrap_or(u64::MAX);
    let fits = if exact {
        covered == bits
    } else {
        covered <= bits
    };
    if fits && !lengths.contains(&0) {
        Ok(())
    } else {
        Err(Broken::Coverage { covered, bits })
    }
}

#[cfg(test)]
mod tests;
