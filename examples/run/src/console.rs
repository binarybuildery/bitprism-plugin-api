//! A run shown as a terminal: what the program wrote, wrapped at [`COLUMNS`], then how it ended,
//! each in a color of the theme.

use plugin_api::{Color, TextLine, TextSpan};

use crate::output::Stream;
use crate::run::Outcome;
use crate::stop::Stop;

const COLUMNS: usize = 80;
const TAB: usize = 8;

/// Most lines shown; past them a note says how many were left out.
const MAX_LINES: usize = 5000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ink {
    Out,
    Err,
    Note,
    Ended,
    Stopped,
    Failed,
}

impl Ink {
    /// Standard output keeps the default text color.
    const fn color(self) -> Option<Color> {
        match self {
            Self::Out => None,
            Self::Err | Self::Failed => Some(Color::Critical),
            Self::Note => Some(Color::Muted),
            Self::Ended => Some(Color::Success),
            Self::Stopped => Some(Color::Caution),
        }
    }
}

type Line = Vec<(char, Ink)>;

/// Text laid out in lines of [`COLUMNS`], long ones wrapped.
struct Screen {
    lines: Vec<Line>,
}

impl Screen {
    fn new() -> Self {
        Self {
            lines: vec![Vec::new()],
        }
    }

    fn put(&mut self, text: &str, ink: Ink) {
        for ch in text.chars() {
            match ch {
                '\n' => self.lines.push(Vec::new()),
                '\t' => {
                    let column = self.current().len();
                    let spaces = TAB - column % TAB;
                    for _ in 0..spaces.min(COLUMNS - column) {
                        self.glyph(' ', ink);
                    }
                }
                ch if ch.is_control() => {}
                ch => self.glyph(ch, ink),
            }
        }
    }

    fn glyph(&mut self, ch: char, ink: Ink) {
        if self.current().len() == COLUMNS {
            self.lines.push(Vec::new());
        }
        self.current().push((ch, ink));
    }

    fn current(&mut self) -> &mut Line {
        self.lines
            .last_mut()
            .expect("a screen keeps a line until it is taken apart")
    }

    /// Ends the line unless it is empty.
    fn finish_line(&mut self) {
        if !self.current().is_empty() {
            self.lines.push(Vec::new());
        }
    }

    /// The lines with the trailing empty one dropped.
    fn into_lines(mut self) -> Vec<Line> {
        if self.lines.last().is_some_and(Vec::is_empty) {
            self.lines.pop();
        }
        self.lines
    }
}

/// The lines the console shows for `outcome`, at most `max` of them, the last how it ended.
fn lines(outcome: &Outcome, max: usize) -> Vec<Line> {
    let mut output = Screen::new();
    for (stream, bytes) in &outcome.output.chunks {
        let ink = match stream {
            Stream::Out => Ink::Out,
            Stream::Err => Ink::Err,
        };
        output.put(&String::from_utf8_lossy(bytes), ink);
    }
    output.finish_line();
    if outcome.output.truncated {
        output.put("[more output was dropped]\n", Ink::Note);
    }
    let mut lines = output.into_lines();
    if lines.is_empty() {
        lines.push(text_line("(no output)", Ink::Note));
    }
    let mut status = Screen::new();
    status.put(&status_text(outcome), status_ink(&outcome.stop));
    let status = status.into_lines();
    let room = max.saturating_sub(status.len() + 1).max(1);
    if lines.len() > room {
        let left_out = lines.len() - (room - 1);
        lines.truncate(room - 1);
        lines.push(text_line(&format!("[{left_out} more lines]"), Ink::Note));
    }
    lines.push(Vec::new());
    lines.extend(status);
    lines
}

fn text_line(text: &str, ink: Ink) -> Line {
    text.chars().map(|ch| (ch, ink)).collect()
}

fn status_text(outcome: &Outcome) -> String {
    match outcome.stop {
        Stop::StepLimit(_) => outcome.stop.to_string(),
        _ => {
            let unit = if outcome.steps == 1 {
                "instruction"
            } else {
                "instructions"
            };
            format!("{} ({} {unit} run)", outcome.stop, outcome.steps)
        }
    }
}

const fn status_ink(stop: &Stop) -> Ink {
    if stop.ended_normally() {
        Ink::Ended
    } else if matches!(stop, Stop::StepLimit(_) | Stop::Exited(_)) {
        Ink::Stopped
    } else {
        Ink::Failed
    }
}

/// The console of `outcome`, at most `max_lines` lines, each in runs of one color.
pub fn written(outcome: &Outcome, max_lines: u64) -> Vec<TextLine> {
    let max = usize::try_from(max_lines).map_or(MAX_LINES, |max| max.min(MAX_LINES));
    lines(outcome, max).iter().map(text_line_of).collect()
}

/// `line`, its characters joined into a span wherever the ink stays the same.
fn text_line_of(line: &Line) -> TextLine {
    let mut spans: Vec<(Ink, String)> = Vec::new();
    for &(ch, ink) in line {
        match spans.last_mut() {
            Some((last, text)) if *last == ink => text.push(ch),
            _ => spans.push((ink, ch.to_string())),
        }
    }
    TextLine::from_spans(
        spans
            .into_iter()
            .map(|(ink, text)| {
                let mut span = TextSpan::new(text);
                span.color = ink.color();
                span
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests;
