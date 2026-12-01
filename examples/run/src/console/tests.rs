use plugin_api::{CellColor, TextLine, TextSpan};

use super::{COLUMNS, Ink, MAX_LINES, lines, written};
use crate::output::{Output, Stream};
use crate::run::Outcome;
use crate::stop::{Fault, Stop};

fn outcome(chunks: &[(Stream, &str)], stop: Stop, steps: u64) -> Outcome {
    let mut output = Output::default();
    for (stream, text) in chunks {
        output.write(*stream, text.as_bytes());
    }
    Outcome {
        output,
        stop,
        steps,
    }
}

fn texts(outcome: &Outcome) -> Vec<String> {
    lines(outcome, MAX_LINES)
        .iter()
        .map(|line| line.iter().map(|(ch, _)| ch).collect())
        .collect()
}

#[test]
fn output_then_a_blank_line_then_how_it_ended() {
    let ran = outcome(&[(Stream::Out, "Hello, world!\n")], Stop::Exited(0), 8);
    assert_eq!(
        texts(&ran),
        [
            "Hello, world!",
            "",
            "exited with code 0 (8 instructions run)"
        ]
    );
    assert_eq!(lines(&ran, MAX_LINES)[2][0].1, Ink::Ended);
}

#[test]
fn a_program_that_prints_nothing_says_so() {
    let ran = outcome(&[], Stop::Returned(42), 1);
    assert_eq!(
        texts(&ran),
        ["(no output)", "", "returned 42 (0x2a) (1 instruction run)"]
    );
}

#[test]
fn stderr_and_faults_are_drawn_apart() {
    let fault = Stop::Fault {
        rip: 0x10,
        fault: Fault::Halt,
    };
    let ran = outcome(&[(Stream::Out, "a"), (Stream::Err, "b")], fault, 3);
    let drawn = lines(&ran, MAX_LINES);
    assert_eq!(drawn[0], [('a', Ink::Out), ('b', Ink::Err)]);
    assert_eq!(drawn[2][0].1, Ink::Failed);
    assert_eq!(texts(&ran)[2], "stopped at 0x10: hlt (3 instructions run)");
}

#[test]
fn long_lines_wrap_and_tabs_reach_the_next_stop() {
    let long = "x".repeat(COLUMNS + 5);
    let ran = outcome(
        &[(Stream::Out, &format!("{long}\na\tb\r\n"))],
        Stop::StepLimit(9),
        9,
    );
    let texts = texts(&ran);
    assert_eq!(texts[0].len(), COLUMNS);
    assert_eq!(texts[1], "xxxxx");
    assert_eq!(texts[2], "a       b");
    assert_eq!(texts[4], "still running after 9 instructions");
}

#[test]
fn too_many_lines_are_cut_with_a_note() {
    let many = "line\n".repeat(MAX_LINES * 2);
    let ran = outcome(&[(Stream::Out, &many)], Stop::Exited(1), 5);
    let texts = texts(&ran);
    assert_eq!(texts.len(), MAX_LINES);
    assert!(texts[MAX_LINES - 3].ends_with("more lines]"));
    assert_eq!(lines(&ran, MAX_LINES)[MAX_LINES - 1][0].1, Ink::Stopped);
}

#[test]
fn output_keeps_the_default_color_and_the_rest_takes_the_theme_s() {
    let ran = outcome(
        &[
            (Stream::Out, "a"),
            (
                Stream::Err,
                "b
",
            ),
        ],
        Stop::Exited(0),
        4,
    );
    let lines = written(&ran, 100);
    assert_eq!(
        lines[0],
        TextLine {
            spans: vec![
                TextSpan {
                    text: "a".to_owned(),
                    color: None,
                },
                TextSpan {
                    text: "b".to_owned(),
                    color: Some(CellColor::Critical),
                },
            ],
        }
    );
    assert_eq!(lines[1], TextLine::default());
    assert_eq!(lines[2].spans[0].color, Some(CellColor::Success));
}

#[test]
fn a_host_that_shows_fewer_lines_keeps_how_it_ended() {
    let ran = outcome(
        &[(
            Stream::Out,
            "1
2
3
",
        )],
        Stop::Exited(0),
        4,
    );
    let lines = written(&ran, 4);
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[1].spans[0].text, "[2 more lines]");
    assert_eq!(
        lines[3].spans[0].text,
        "exited with code 0 (4 instructions run)"
    );
}
