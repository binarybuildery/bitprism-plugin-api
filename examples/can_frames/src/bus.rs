//! Reading a CAN bus: cutting its bits into pieces, each an idle stretch or a frame.
//!
//! One bit per bit time, recessive 1 and dominant 0. Classical CAN (2.0A and 2.0B) only.

use std::fmt;

use plugin_api::Bits;

/// The longest idle piece, so no piece is longer than a `measure` chunk.
pub const MAX_IDLE: u64 = 4096;

/// Recessive bits after a frame's end of frame that belong to it: the intermission.
pub const INTERMISSION: usize = 3;

/// Recessive bits that end a frame.
pub const END_OF_FRAME: usize = 7;

/// Equal bits after which the sender adds a bit of the other value.
pub const STUFF_AFTER: u8 = 5;

const CRC_POLYNOMIAL: u16 = 0x4599;

/// A stretch of bus bits, as one cell shows them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub bits: u64,
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Recessive bits between frames.
    Idle,
    Frame(Frame),
    /// A frame that broke a rule at its last bit, in `field`.
    Broken {
        problem: Problem,
        field: &'static str,
        id: Option<Id>,
    },
    /// The bits end in the middle of a frame, in `field`.
    CutOff {
        field: &'static str,
        id: Option<Id>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// Six equal bits where a stuff bit belonged.
    Stuff,
    /// A dominant bit where the frame must be recessive.
    Form,
    /// A CAN FD frame, which this plugin does not read.
    Fd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Id {
    /// 11 bits.
    Base(u16),
    /// 29 bits.
    Extended(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub id: Id,
    pub remote: bool,
    pub dlc: u8,
    pub data: Vec<u8>,
    /// The CRC of the bits sent.
    pub crc: u16,
    /// The CRC the frame carries.
    pub sent_crc: u16,
    /// A receiver drove the ACK slot dominant.
    pub acked: bool,
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Base(id) => write!(f, "{id:03X}"),
            Self::Extended(id) => write!(f, "{id:08X}"),
        }
    }
}

/// As `candump -L` and `cansend` write a frame: `123#DEADBEEF`, or `123#R4` for a remote frame.
impl fmt::Display for Frame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}#", self.id)?;
        if self.remote {
            f.write_str("R")?;
            if self.dlc > 0 {
                write!(f, "{}", self.dlc)?;
            }
            return Ok(());
        }
        self.data
            .iter()
            .try_for_each(|byte| write!(f, "{byte:02X}"))
    }
}

/// Adds `bit` to `crc`, the CAN CRC-15.
#[must_use]
pub const fn crc_add(crc: u16, bit: bool) -> u16 {
    let feedback = bit != (crc >> 14 & 1 == 1);
    let shifted = (crc << 1) & 0x7FFF;
    if feedback {
        shifted ^ CRC_POLYNOMIAL
    } else {
        shifted
    }
}

/// The piece starting at bit `start` of `bits`. With `last`, the bus ends where `bits` do. Without
/// it, more bits may follow, and `None` means the piece could run past `bits`.
pub fn piece(bits: &impl Bits, start: u64, last: bool) -> Option<Piece> {
    if bits.bit(start)? {
        return idle(bits, start, last);
    }
    let mut reader = Reader {
        bits,
        last,
        pos: start,
        previous: false,
        run: 0,
        crc: 0,
        field: "start of frame",
        id: None,
    };
    let kind = match reader.frame() {
        Ok(frame) => Kind::Frame(frame),
        Err(Stop::Broken(problem)) => Kind::Broken {
            problem,
            field: reader.field,
            id: reader.id,
        },
        Err(Stop::End) if last => Kind::CutOff {
            field: reader.field,
            id: reader.id,
        },
        Err(Stop::End) => return None,
    };
    Some(Piece {
        bits: reader.pos - start,
        kind,
    })
}

/// The recessive bits from `start`, at most [`MAX_IDLE`].
fn idle(bits: &impl Bits, start: u64, last: bool) -> Option<Piece> {
    Some(Piece {
        bits: recessive_run(bits, start, MAX_IDLE, last)?,
        kind: Kind::Idle,
    })
}

/// How many recessive bits follow from `start`, up to `most`. With `last`, the bus ends where
/// `bits` do; without it, `None` means the run could go on past them.
fn recessive_run(bits: &impl Bits, start: u64, most: u64, last: bool) -> Option<u64> {
    let mut end = start;
    while end - start < most {
        match bits.bit(end) {
            Some(true) => end += 1,
            Some(false) => break,
            None if last => break,
            None => return None,
        }
    }
    Some(end - start)
}

/// Why a frame stopped before its end.
enum Stop {
    /// The bits ran out.
    End,
    Broken(Problem),
}

/// Reads one frame, removing stuff bits and summing its CRC.
struct Reader<'a, B> {
    bits: &'a B,
    last: bool,
    /// The next bit to read.
    pos: u64,
    /// The bit read last, and how many equal ones led up to it, for stuffing.
    previous: bool,
    run: u8,
    /// The CRC of every bit read; the frame keeps it as it stood at the end of the data.
    crc: u16,
    /// The field being read, for saying where a frame broke.
    field: &'static str,
    id: Option<Id>,
}

impl<B: Bits> Reader<'_, B> {
    fn frame(&mut self) -> Result<Frame, Stop> {
        self.number("start of frame", 1)?;
        let id_a = self.number("ID", 11)?;
        let rtr_or_srr = self.number("RTR", 1)? == 1;
        let extended = self.number("IDE", 1)? == 1;
        let (id, remote) = if extended {
            let id = id_a << 18 | self.number("ID", 18)?;
            self.id = Some(Id::Extended(id));
            let remote = self.number("RTR", 1)? == 1;
            self.fd_bit()?;
            self.number("r0", 1)?;
            (Id::Extended(id), remote)
        } else {
            let id = Id::Base(id_a as u16);
            self.id = Some(id);
            self.fd_bit()?;
            (id, rtr_or_srr)
        };
        let dlc = self.number("DLC", 4)? as u8;
        // DLCs above 8 carry 8 bytes.
        let len = if remote { 0 } else { dlc.min(8) };
        let mut data = Vec::with_capacity(len.into());
        for _ in 0..len {
            data.push(self.number("data", 8)? as u8);
        }
        let crc = self.crc;
        let sent_crc = self.number("CRC", 15)? as u16;
        // Stuffing runs to the end of the CRC, so a stuff bit may follow its last bit.
        if self.run == STUFF_AFTER {
            self.stuff_bit()?;
        }
        self.recessive("CRC delimiter")?;
        self.field = "ACK slot";
        let acked = !self.raw()?;
        self.recessive("ACK delimiter")?;
        for _ in 0..END_OF_FRAME {
            self.recessive("end of frame")?;
        }
        self.intermission()?;
        Ok(Frame {
            id,
            remote,
            dlc,
            data,
            crc,
            sent_crc,
            acked,
        })
    }

    /// The FDF bit, recessive in a CAN FD frame and the reserved bit `r0` or `r1` in a classical
    /// one.
    fn fd_bit(&mut self) -> Result<(), Stop> {
        if self.number("FDF", 1)? == 1 {
            return Err(Stop::Broken(Problem::Fd));
        }
        Ok(())
    }

    /// A field of `count` bits, most significant first, stuff bits removed, added to the CRC.
    fn number(&mut self, field: &'static str, count: u32) -> Result<u32, Stop> {
        self.field = field;
        let mut value = 0;
        for _ in 0..count {
            if self.run == STUFF_AFTER {
                self.stuff_bit()?;
            }
            let bit = self.raw()?;
            if self.run > 0 && bit == self.previous {
                self.run += 1;
            } else {
                self.previous = bit;
                self.run = 1;
            }
            self.crc = crc_add(self.crc, bit);
            value = value << 1 | u32::from(bit);
        }
        Ok(value)
    }

    /// A stuff bit: the other value than the run before it, which it starts again.
    fn stuff_bit(&mut self) -> Result<(), Stop> {
        let bit = self.raw()?;
        if bit == self.previous {
            return Err(Stop::Broken(Problem::Stuff));
        }
        self.previous = bit;
        self.run = 1;
        Ok(())
    }

    /// A bit that must be recessive.
    fn recessive(&mut self, field: &'static str) -> Result<(), Stop> {
        self.field = field;
        if self.raw()? {
            Ok(())
        } else {
            Err(Stop::Broken(Problem::Form))
        }
    }

    /// Up to [`INTERMISSION`] recessive bits; a dominant one ends it early and starts the next
    /// piece.
    fn intermission(&mut self) -> Result<(), Stop> {
        self.pos +=
            recessive_run(self.bits, self.pos, INTERMISSION as u64, self.last).ok_or(Stop::End)?;
        Ok(())
    }

    fn raw(&mut self) -> Result<bool, Stop> {
        let bit = self.bits.bit(self.pos).ok_or(Stop::End)?;
        self.pos += 1;
        Ok(bit)
    }
}
