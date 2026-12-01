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

use plugin_api::{API_VERSION, Alignment, Metadata, ShownAs, TextInput, TextOutput, Variant};

const X86_64: &str = "x86-64";

/// Most instructions one run takes before it is stopped: enough for small programs, and well
/// inside the time a `text` call has.
const STEP_LIMIT: u64 = 2_000_000;

fn plugin_metadata() -> Metadata {
    Metadata {
        api_version: API_VERSION,
        name: "Run".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        bits_per_cell: 0,
        sample_text: None,
        full_width: true,
        key: None,
        alignment: Alignment::Left,
        variants: vec![Variant {
            shown_as: ShownAs::Text,
            ..Variant::new(X86_64)
        }],
        input_format: None,
        input_pattern: None,
    }
}

/// Why a leaf cannot run at all, before trying.
fn unrunnable(variant: Option<&str>, base_bit_addr: u64) -> Option<String> {
    if variant != Some(X86_64) {
        return Some(format!("no architecture named {variant:?}"));
    }
    (!base_bit_addr.is_multiple_of(8)).then(|| "code must start on a byte boundary".to_owned())
}

/// The whole bytes of `bit_count` bits packed in `bits`.
fn whole_bytes(bits: &[u8], bit_count: u64) -> &[u8] {
    let len = usize::try_from(bit_count / 8).unwrap_or(usize::MAX);
    &bits[..len.min(bits.len())]
}

/// Runs the leaf and writes its console.
fn text(input: &TextInput) -> TextOutput {
    if let Some(reason) = unrunnable(input.variant.as_deref(), input.base_bit_addr) {
        return TextOutput::Invalid { reason };
    }
    let bytes = whole_bytes(&input.bits, input.bit_count);
    match program::load(bytes, input.base_bit_addr / 8) {
        Ok(cpu) => TextOutput::Lines(console::written(
            &run::run(cpu, STEP_LIMIT),
            input.max_lines,
        )),
        Err(error) => TextOutput::Invalid {
            reason: error.to_string(),
        },
    }
}

#[cfg(target_arch = "wasm32")]
mod exports {
    use extism_pdk::{FnResult, Json, plugin_fn};
    use plugin_api::{Metadata, NamedMsgpack, TextInput, TextOutput};

    #[plugin_fn]
    pub fn metadata(_: ()) -> FnResult<Json<Metadata>> {
        Ok(Json(super::plugin_metadata()))
    }

    #[plugin_fn]
    pub fn text(
        NamedMsgpack(input): NamedMsgpack<TextInput>,
    ) -> FnResult<NamedMsgpack<TextOutput>> {
        Ok(NamedMsgpack(super::text(&input)))
    }
}

#[cfg(test)]
mod tests;
