//! Programs for tests: assembled in place, or the sample executables in `assets/bin`.

use iced_x86::IcedError;
use iced_x86::code_asm::CodeAssembler;

use crate::program;
use crate::run::{Outcome, run};

/// Where assembled code is placed, as if it started this far into the file.
pub const BASE: u64 = 0x1000;

/// Enough steps for any test program; one that loops forever stops here.
pub const TEST_STEP_LIMIT: u64 = 100_000;

pub const HELLO: &[u8] = include_bytes!(concat!(
    env!("CARGO_WORKSPACE_DIR"),
    "assets/bin/hello_x86_64.elf"
));

pub const SQUARES: &[u8] = include_bytes!(concat!(
    env!("CARGO_WORKSPACE_DIR"),
    "assets/bin/squares_x86_64.elf"
));

/// The machine code `build` writes, placed at [`BASE`].
pub fn assemble(build: impl FnOnce(&mut CodeAssembler) -> Result<(), IcedError>) -> Vec<u8> {
    let mut assembler = CodeAssembler::new(64).expect("64-bit code assembles");
    build(&mut assembler).expect("the test program is valid");
    assembler.assemble(BASE).expect("the test program encodes")
}

/// `bytes` run as plain code at [`BASE`], or as the executable they are.
pub fn run_bytes(bytes: &[u8]) -> Outcome {
    run(
        program::load(bytes, BASE).expect("the test program loads"),
        TEST_STEP_LIMIT,
    )
}

/// The program `build` writes, run.
pub fn run_code(build: impl FnOnce(&mut CodeAssembler) -> Result<(), IcedError>) -> Outcome {
    run_bytes(&assemble(build))
}

/// Everything the program wrote to stdout and stderr, as text.
pub fn printed(outcome: &Outcome) -> String {
    outcome
        .output
        .chunks
        .iter()
        .map(|(_, bytes)| String::from_utf8_lossy(bytes))
        .collect()
}
