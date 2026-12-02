//! The rules BitPrism holds a plugin's answers to, so a plugin's own tests can hold it to them
//! too. BitPrism refuses an answer that breaks one, and shows a warning sign where it would have
//! drawn it.

use std::collections::HashSet;
use std::error::Error;
use std::fmt;

use crate::exports::ENCODE;
use crate::{Cell, EncodeOutput, GraphOutput, Image, LinksOutput, Metadata, Plugin, ShownAs};

/// The widest cell a type may declare, so a mistyped size cannot lock the UI.
pub const MAX_BITS_PER_CELL: u64 = 65_536;

/// The edges a graph may have per line: one of each kind.
pub const EDGES_PER_LINE: u64 = 4;

/// Why BitPrism refuses an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Broken {
    Metadata(String),
    /// Cells (rendered or measured) that leave bits uncovered, run past them, or are empty, or a
    /// chunk not the last measured to nothing.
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
    /// `links` reading none of its chunk, past its end, or not to the end of the last one.
    Read {
        consumed: u64,
        bits: u64,
    },
    /// A link from a cell outside the bits read.
    LinkOutside {
        source: u64,
    },
    /// `encode`'s bits run past its bytes.
    Encoded {
        bit_count: u64,
        bytes: usize,
    },
    Graph(&'static str),
    Image(String),
    /// `image_size` answering a size that cannot be drawn.
    ImageSize(String),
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
            Self::Read { consumed, bits } => {
                write!(f, "read {consumed} of the {bits} bits it was given")
            }
            Self::LinkOutside { source } => {
                write!(
                    f,
                    "returned a link from bit {source}, outside the bits it read"
                )
            }
            Self::Encoded { bit_count, bytes } => {
                write!(f, "returned {bit_count} bits in {bytes} bytes")
            }
            Self::Graph(reason) => write!(f, "returned a graph that cannot be drawn: {reason}"),
            Self::Image(reason) => write!(f, "returned an image that cannot be drawn: {reason}"),
            Self::ImageSize(reason) => {
                write!(f, "returned an image size that cannot be drawn: {reason}")
            }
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

/// What [`crate::export!`] exports for a plugin, for [`plugin`]. `export!` implements it; never
/// implement it by hand.
pub trait Exported: Plugin {
    /// The exports of each trait named in `export!`.
    const EXPORTS: &'static [&'static [&'static str]];
}

/// A plugin as [`crate::export!`] exports it: its metadata, and the traits named for what its
/// types show.
///
/// # Errors
/// The first rule the metadata breaks, or the first export missing.
pub fn plugin<P: Exported>() -> Result<(), Broken> {
    let meta = P::metadata();
    metadata(&meta)?;
    exports(&meta, |export| {
        P::EXPORTS
            .iter()
            .copied()
            .flatten()
            .any(|&name| name == export)
    })
}

/// Metadata whose types each have the exports that show them, and whose `input_format` and
/// `input_pattern` come with `encode`, `exists` telling which exports the plugin has.
///
/// # Errors
/// The first export missing.
pub fn exports(meta: &Metadata, exists: impl Fn(&str) -> bool) -> Result<(), Broken> {
    if (meta.input_format.is_some() || meta.input_pattern.is_some()) && !exists(ENCODE) {
        return Err(Broken::Metadata(
            "input_format and input_pattern need the encode export".to_owned(),
        ));
    }
    match meta
        .types_shown_as()
        .flat_map(ShownAs::exports)
        .find(|export| !exists(export))
    {
        Some(export) => Err(Broken::Metadata(format!(
            "its types need the {export} export"
        ))),
        None => Ok(()),
    }
}

/// `render`'s cells for `bit_count` bits: non-empty cells covering exactly them, and with a fixed
/// `bits_per_cell` (not `0`), each that long but for a shorter last one.
///
/// # Errors
/// The first rule `cells` break.
pub fn cells(cells: &[Cell], bit_count: u64, bits_per_cell: u64) -> Result<(), Broken> {
    if cells.is_empty() {
        return Err(Broken::Coverage {
            covered: 0,
            bits: bit_count,
        });
    }
    covered(cells.iter().map(|cell| cell.bit_len), bit_count, true)?;
    if bits_per_cell == 0 {
        return Ok(());
    }
    let mut start = 0;
    for (index, bit_len) in cells.iter().map(|cell| cell.bit_len).enumerate() {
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

/// `measure`'s lengths for a chunk of `bit_count` bits: non-empty cells inside the chunk, some
/// of it, and all of it when it is the `last`.
///
/// # Errors
/// The first rule `lengths` break.
pub fn measured(lengths: &[u64], bit_count: u64, last: bool) -> Result<(), Broken> {
    covered(lengths.iter().copied(), bit_count, last)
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

/// `encode`'s answer: its bits lie inside its bytes.
///
/// # Errors
/// [`Broken::Encoded`] when they run past them.
pub fn encoded(output: &EncodeOutput) -> Result<(), Broken> {
    let bytes = output.bytes.len();
    if output.bit_count.div_ceil(8) > bytes as u64 {
        return Err(Broken::Encoded {
            bit_count: output.bit_count,
            bytes,
        });
    }
    Ok(())
}

/// `links`' answer for a chunk of `bit_count` bits from `base_bit_addr`: it reads some of the
/// chunk and nothing past it, all of it when it is the `last`, and finds links only where it read.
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
    if !fits(consumed, bit_count, last) {
        return Err(Broken::Read {
            consumed,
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
/// `max_lines` lines and [`EDGES_PER_LINE`] edges per line, no empty block, and its lines in order,
/// each at a bit of its own, before its end.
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
    let mut next = base_bit_addr;
    for block in &output.blocks {
        if block.lines.is_empty() {
            return Err(Broken::Graph("a block has no lines"));
        }
        for line in &block.lines {
            if line.bit_addr < next || line.bit_addr >= end {
                return Err(Broken::Graph(
                    "a line lies outside the bits it read, out of order or on another's bit",
                ));
            }
            next = line.bit_addr + 1;
        }
    }
    Ok(())
}

/// An image `width` by `height`, as `image_size` reads it: some pixels, at most `max_pixels`.
///
/// # Errors
/// The first rule the size breaks.
pub fn image_size(width: u32, height: u32, max_pixels: u64) -> Result<(), Broken> {
    size_fault(width, height, max_pixels).map_or(Ok(()), |fault| Err(Broken::ImageSize(fault)))
}

fn size_fault(width: u32, height: u32, max_pixels: u64) -> Option<String> {
    let pixels = u64::from(width) * u64::from(height);
    if pixels == 0 {
        return Some("it has no pixels".to_owned());
    }
    (pixels > max_pixels).then(|| {
        format!(
            "{width}×{height} is more than the {} shown",
            pixel_count(max_pixels)
        )
    })
}

/// `image`'s picture: a size [`image_size`] takes, and exactly the bytes that size takes.
///
/// # Errors
/// The first rule `image` breaks.
pub fn image(image: &Image, max_pixels: u64) -> Result<(), Broken> {
    let (width, height) = (image.width, image.height);
    if let Some(fault) = size_fault(width, height, max_pixels) {
        return Err(Broken::Image(fault));
    }
    let pixels = u64::from(width) * u64::from(height);
    let expected = pixels.checked_mul(u64::from(image.format.bytes_per_pixel()));
    if expected != Some(image.pixels.len() as u64) {
        return Err(Broken::Image(format!(
            "{} bytes of pixels where {width}×{height} takes {}",
            image.pixels.len(),
            expected.map_or_else(|| "more".to_owned(), |bytes| bytes.to_string())
        )));
    }
    Ok(())
}

/// `pixels` as people read it: in megapixels when a whole number of them.
fn pixel_count(pixels: u64) -> String {
    const MEGAPIXEL: u64 = 1 << 20;
    if pixels >= MEGAPIXEL && pixels.is_multiple_of(MEGAPIXEL) {
        format!("{} megapixels", pixels / MEGAPIXEL)
    } else {
        format!("{pixels} pixels")
    }
}

/// Non-empty `lengths` that stay inside `bits`, covering all of them when `exact`.
fn covered(lengths: impl IntoIterator<Item = u64>, bits: u64, exact: bool) -> Result<(), Broken> {
    let mut empty = false;
    let covered = lengths
        .into_iter()
        .try_fold(0_u64, |sum, length| {
            empty |= length == 0;
            sum.checked_add(length)
        })
        .unwrap_or(u64::MAX);
    if fits(covered, bits, exact) && !empty {
        Ok(())
    } else {
        Err(Broken::Coverage { covered, bits })
    }
}

/// `covered` bits stay inside `bits`, and cover all of them when `exact`.
const fn fits(covered: u64, bits: u64, exact: bool) -> bool {
    if exact {
        covered == bits
    } else {
        covered <= bits && (covered > 0 || bits == 0)
    }
}

#[cfg(test)]
mod tests;
