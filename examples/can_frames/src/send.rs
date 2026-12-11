//! Writing a frame typed as `cansend` takes it, such as `123#DEADBEEF`, as the bits a sender puts
//! on the bus.

use crate::bus::{END_OF_FRAME, INTERMISSION, Id, STUFF_AFTER, crc_add};

/// What a cell puts between a frame and its notes, such as `456#01  no ACK`.
pub const NOTES: &str = "  ";

const BASE_DIGITS: usize = 3;
const EXTENDED_DIGITS: usize = 8;
const MAX_BASE: u32 = 0x7FF;
const MAX_EXTENDED: u32 = 0x1FFF_FFFF;

/// A frame to send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub id: Id,
    pub remote: bool,
    pub dlc: u8,
    pub data: Vec<u8>,
}

/// Reads `ID#data`: an ID of 3 hex digits, or 8 for an extended one, then the data in hex (dots
/// between bytes allowed), or `R` and an optional length for a remote frame. Notes after
/// [`NOTES`], as a cell shows them, are left out.
pub fn parse(text: &str) -> Result<Message, String> {
    let frame = text.trim_start().split(NOTES).next().unwrap_or_default();
    let (id, rest) = frame
        .trim_end()
        .split_once('#')
        .ok_or("expected ID#data, e.g. 123#DEADBEEF")?;
    let value =
        u32::from_str_radix(id, 16).map_err(|_| format!("the ID {id:?} is not hexadecimal"))?;
    let id = match id.len() {
        BASE_DIGITS if value <= MAX_BASE => Id::Base(value as u16),
        BASE_DIGITS => return Err(format!("a base ID is at most {MAX_BASE:03X}")),
        EXTENDED_DIGITS if value <= MAX_EXTENDED => Id::Extended(value),
        EXTENDED_DIGITS => return Err(format!("an extended ID is at most {MAX_EXTENDED:08X}")),
        _ => return Err("an ID has 3 hex digits, or 8 for an extended one".to_owned()),
    };
    if let Some(dlc) = rest.strip_prefix(['R', 'r']) {
        let dlc = match dlc {
            "" => 0,
            _ => dlc
                .parse()
                .ok()
                .filter(|dlc| *dlc <= 8)
                .ok_or("a remote frame's length is 0 to 8")?,
        };
        return Ok(Message {
            id,
            remote: true,
            dlc,
            data: Vec::new(),
        });
    }
    let hex: String = rest.chars().filter(|&c| c != '.').collect();
    if hex.len() % 2 == 1 {
        return Err("the data needs two hex digits per byte".to_owned());
    }
    let data = (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| format!("the data {rest:?} is not hexadecimal"))?;
    if data.len() > 8 {
        return Err("a frame carries at most 8 bytes".to_owned());
    }
    Ok(Message {
        id,
        remote: false,
        dlc: data.len() as u8,
        data,
    })
}

/// The bits of `message` on the bus, from its start of frame to the end of its intermission, as a
/// receiver acknowledges it.
#[must_use]
pub fn bits(message: &Message) -> Vec<bool> {
    let mut head = vec![false];
    match message.id {
        Id::Base(id) => push(&mut head, id.into(), 11),
        Id::Extended(id) => {
            // SRR and IDE recessive, then the rest of the ID.
            push(&mut head, id >> 18, 11);
            head.extend([true, true]);
            push(&mut head, id & 0x3_FFFF, 18);
        }
    }
    // RTR, then IDE (base) or r1 (extended), then r0.
    head.extend([message.remote, false, false]);
    push(&mut head, message.dlc.into(), 4);
    for &byte in &message.data {
        push(&mut head, byte.into(), 8);
    }
    let crc = head.iter().fold(0, |crc, &bit| crc_add(crc, bit));
    push(&mut head, crc.into(), 15);

    let mut sent = stuffed(&head);
    // CRC delimiter, ACK slot (dominant: acknowledged), ACK delimiter, end of frame,
    // intermission.
    sent.extend([true, false, true]);
    sent.extend([true; END_OF_FRAME + INTERMISSION]);
    sent
}

/// `bits` packed lowest first, as BitPrism packs them.
#[must_use]
pub fn pack(bits: &[bool]) -> Vec<u8> {
    let mut bytes = vec![0; bits.len().div_ceil(8)];
    for (index, &bit) in bits.iter().enumerate() {
        bytes[index / 8] |= u8::from(bit) << (index % 8);
    }
    bytes
}

/// `count` bits of `value`, most significant first.
fn push(bits: &mut Vec<bool>, value: u32, count: u32) {
    bits.extend((0..count).rev().map(|shift| value >> shift & 1 == 1));
}

/// `bits` with a bit of the other value after every [`STUFF_AFTER`] equal ones.
fn stuffed(bits: &[bool]) -> Vec<bool> {
    let mut out = Vec::with_capacity(bits.len() * 6 / 5 + 1);
    let mut run = 0;
    for &bit in bits {
        run = if out.last() == Some(&bit) { run + 1 } else { 1 };
        out.push(bit);
        if run == STUFF_AFTER {
            out.push(!bit);
            run = 1;
        }
    }
    out
}
