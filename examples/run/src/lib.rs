//! Runs x86-64 code and shows what it printed: a small interpreter for user-mode integer code
//! with a few Linux system calls, so a static "hello world" executable, or plain code called as a
//! function, runs inside the editor. The leaf is shown as the text of a terminal: the program's
//! output and how it ended.
//!
//! Build: `cargo build --target wasm32-wasip1 --release`. Test natively: `cargo test`.

mod console;
mod cpu;
mod linux;
mod memory;
mod output;
mod program;
mod run;
mod stop;
#[cfg(test)]
mod testing;

use plugin_api::{Bits, Error, Metadata, Plugin, ShownAs, Text, TextInput, TextOutput, Variant};

const X86_64: &str = "x86-64";

/// Most instructions one run takes before it is stopped: enough for small programs, and well
/// inside the time a `text` call has.
const STEP_LIMIT: u64 = 2_000_000;

pub struct Run;

plugin_api::export!(Run: Text);

impl Plugin for Run {
    fn metadata() -> Metadata {
        Metadata::with_variants(
            "Run",
            env!("CARGO_PKG_VERSION"),
            [Variant::new(X86_64, ShownAs::Text)],
        )
    }
}

/// Why a leaf cannot run at all, before trying.
fn unrunnable(input: &TextInput) -> Option<String> {
    let variant = input.variant.as_deref();
    if variant != Some(X86_64) {
        return Some(format!("no architecture named {variant:?}"));
    }
    (!input.byte_aligned()).then(|| "code must start on a byte boundary".to_owned())
}

impl Text for Run {
    /// Runs the leaf and writes its console.
    fn text(input: TextInput) -> Result<TextOutput, Error> {
        if let Some(reason) = unrunnable(&input) {
            return Ok(TextOutput::Invalid { reason });
        }
        Ok(
            match program::load(input.whole_bytes(), input.start() / 8) {
                Ok(cpu) => TextOutput::Lines(console::written(
                    &run::run(cpu, STEP_LIMIT),
                    input.max_lines,
                )),
                Err(error) => TextOutput::Invalid {
                    reason: error.to_string(),
                },
            },
        )
    }
}

#[cfg(test)]
mod tests;
