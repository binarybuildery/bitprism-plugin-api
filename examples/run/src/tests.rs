use plugin_api::{Color, Plugin, ShownAs, Text, TextInput, TextLine, TextOutput, check};

use super::{Run, X86_64};
use crate::testing::HELLO;

fn text_input(bytes: &[u8], base_bit_addr: u64) -> TextInput {
    TextInput {
        bits: bytes.to_vec(),
        bit_count: bytes.len() as u64 * 8,
        base_bit_addr,
        variant: Some(X86_64.to_owned()),
        max_lines: 100_000,
        max_line_chars: 1024,
    }
}

#[test]
fn metadata_lists_one_text_variant() {
    let metadata = Run::metadata();
    check::metadata(&metadata).unwrap();
    assert_eq!(metadata.name, "Run");
    assert_eq!(metadata.variants.len(), 1);
    assert_eq!(metadata.variants[0].name, X86_64);
    assert_eq!(metadata.variants[0].shown_as, ShownAs::Text);
}

#[test]
fn hello_world_writes_its_line_and_how_it_ended() {
    let TextOutput::Lines(lines) = Run::text(text_input(HELLO, 0)).unwrap() else {
        panic!("hello world runs");
    };
    assert_eq!(
        lines,
        [
            TextLine::new("Hello, world!"),
            TextLine::default(),
            TextLine::new("exited with code 0 (8 instructions run)").colored(Color::Success),
        ]
    );
}

#[test]
fn a_broken_executable_says_why() {
    let mut broken = HELLO.to_vec();
    broken[18] = 40;
    assert_eq!(
        Run::text(text_input(&broken, 0)),
        Ok(TextOutput::Invalid {
            reason: "this ELF is for machine 40, not x86-64".to_owned()
        })
    );
}

#[test]
fn an_unknown_variant_or_an_unaligned_start_is_refused() {
    let input = TextInput {
        variant: Some("ARM".to_owned()),
        ..text_input(HELLO, 0)
    };
    assert!(matches!(Run::text(input), Ok(TextOutput::Invalid { .. })));
    assert!(matches!(
        Run::text(text_input(HELLO, 3)),
        Ok(TextOutput::Invalid { .. })
    ));
}
