//! What a plugin implements: [`Plugin`], then one trait per group of exports it offers. Name the
//! same traits in [`crate::export!`], which turns them into the plugin's exports.
//!
//! An `Err` is a bug in the plugin: BitPrism logs it and shows a warning sign. Bits that are just
//! not the plugin's format are an answer, not an error: `Invalid { reason }` for an image or text,
//! a cell saying so for `render`.

use core::error;

use crate::{
    Cell, EncodeInput, EncodeOutput, GraphInput, GraphOutput, ImageInput, ImageOutput, ImageSize,
    ImageSizeInput, LinksOutput, Metadata, RenderInput, ScanInput, TextInput, TextOutput,
};

/// Why a call failed: any error, so `?` works on any, or a message (`Err("…".into())`).
pub type Error = Box<dyn error::Error + Send + Sync>;

/// Every plugin: its name and the types it adds.
pub trait Plugin {
    fn metadata() -> Metadata;
}

/// Types shown as cells ([`crate::ShownAs::Cells`]).
pub trait Render: Plugin {
    /// The cells `input`'s bits make up; see [`RenderInput`].
    ///
    /// # Errors
    /// Why the plugin could not render them.
    fn render(input: RenderInput) -> Result<Vec<Cell>, Error>;
}

/// Cells the user can type a value into.
pub trait Encode: Plugin {
    /// The bits `input`'s text stands for.
    ///
    /// # Errors
    /// Why the text is no value of the type; BitPrism shows it.
    fn encode(input: EncodeInput) -> Result<EncodeOutput, Error>;
}

/// Cells of any size cut without rendering them, so BitPrism can lay out a long range quickly.
pub trait Measure: Plugin {
    /// The bit length of each cell of the chunk, exactly as `render` cuts them; see
    /// [`ScanInput`] and [`crate::check::same_cuts`].
    ///
    /// # Errors
    /// Why the plugin could not cut them.
    fn measure(input: ScanInput) -> Result<Vec<u64>, Error>;
}

/// Cells that point elsewhere in the file, such as jumps.
pub trait Links: Plugin {
    /// # Errors
    /// Why the plugin could not read the chunk.
    fn links(input: ScanInput) -> Result<LinksOutput, Error>;
}

/// Types shown as a control-flow graph ([`crate::ShownAs::Graph`]).
pub trait Graph: Plugin {
    /// # Errors
    /// Why the plugin could not build the graph.
    fn graph(input: GraphInput) -> Result<GraphOutput, Error>;
}

/// Types shown as an image ([`crate::ShownAs::Image`]).
pub trait Images: Plugin {
    /// The image's size, from the leaf's first bits.
    ///
    /// # Errors
    /// Why the plugin could not read them.
    fn image_size(input: ImageSizeInput) -> Result<ImageSize, Error>;

    /// The image's pixels, from all of the leaf's bits.
    ///
    /// # Errors
    /// Why the plugin could not draw them.
    fn image(input: ImageInput) -> Result<ImageOutput, Error>;
}

/// Types shown as lines of text ([`crate::ShownAs::Text`]).
pub trait Text: Plugin {
    /// # Errors
    /// Why the plugin could not write the lines.
    fn text(input: TextInput) -> Result<TextOutput, Error>;
}
