use plugin_api::check;

use super::*;

fn text(bytes: &[u8]) -> TextOutput {
    __TYPE__::text(TextInput::new(bytes, bytes.len() as u64 * 8).max_lines(100_000)).unwrap()
}

fn plain(line: &TextLine) -> String {
    line.spans.iter().map(|span| span.text.as_str()).collect()
}

#[test]
fn exports_what_its_metadata_shows() {
    check::plugin::<__TYPE__>().unwrap();
}

#[test]
fn lists_printable_runs_with_their_offsets() {
    let TextOutput::Lines(lines) = text(b"\x00\x01hello\x02abc\x00world!") else {
        panic!("no lines");
    };

    let texts: Vec<_> = lines.iter().map(plain).collect();
    assert_eq!(texts, ["       2  hello", "       c  world!"]);
    assert_eq!(lines[0].spans[0].color, Some(Color::Muted));
}

#[test]
fn stops_at_the_most_lines() {
    let bytes = b"abcd\0".repeat(10);
    let input = TextInput::new(bytes.clone(), bytes.len() as u64 * 8).max_lines(3);

    let TextOutput::Lines(lines) = __TYPE__::text(input).unwrap() else {
        panic!("no lines");
    };
    assert_eq!(lines.len(), 3);
}

#[test]
fn nothing_to_list_says_why() {
    assert!(matches!(text(&[0; 100]), TextOutput::Invalid { .. }));
}

/// The largest data BitPrism hands `text` is 256 MiB, with 5 s, and up to 100 000 lines: work done
/// per line runs that often. Time it in wasm with the skill's
/// `scripts/wasm_test.py <crate> time_the_largest_input --ignored`; native runs are faster. Make
/// the data as slow for your format as you can.
#[test]
#[ignore = "times the largest input"]
fn time_the_largest_input() {
    let bytes = b"abcd\0".repeat((256 << 20) / 5);
    let started = std::time::Instant::now();
    text(&bytes);
    eprintln!("256 MiB listed in {:?}", started.elapsed());
}
