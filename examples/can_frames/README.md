# CAN frames

Reads a CAN bus from its bits and shows each frame on a row of its own, written as `candump -L`
writes it: `123#DEADBEEF`. It removes stuff bits, checks the CRC and the fixed bits, and flags
frames that break a rule. Frames with the same ID get the same color, so periodic messages stand
out.

![CAN frames from samples/bus.bin in BitPrism](preview.png)

## Try it

```sh
cargo build --target wasm32-wasip1 --release
```

1. In BitPrism, choose **Plugins › Load Plugin…** and pick
   `target/wasm32-wasip1/release/can_frames.wasm`.
2. Open [`samples/bus.bin`](samples/bus.bin) and select all of it.
3. Right-click › **Convert to › CAN frames**.
4. Insert a cell and type `7DF#0201` to put a new frame on the bus.

The sample has base, extended and remote frames, a frame with a bad CRC, one nobody acknowledged,
and one broken off by an error flag. [`samples/make_bus.py`](samples/make_bus.py) writes it, apart
from this plugin, so the tests check the plugin against a second reading of the standard.

## The bits it reads

- One bit of data per bit time on the bus, recessive `1` and dominant `0`, in the order BitPrism
  numbers bits: bit `i` is bit `i % 8` of byte `i / 8`. A logic analyzer capture sampled once per
  bit, in the middle of the bit, looks like this.
- Classical CAN (2.0A and 2.0B). A CAN FD frame says `CAN FD, not read`.
- Each frame's row takes in its three bits of intermission. Idle stretches longer than 4096 bits
  are split over several rows.

| Row | Means |
|-----|-------|
| `123#DEADBEEF` | A frame: an ID of 3 hex digits (8 for an extended one), then its data |
| `321#R4` | A remote frame asking for 4 bytes |
| `idle × 20` | 20 recessive bits between frames (dimmed) |
| red, `0A5#C0FFEE  CRC 7FB6, sent 7FB7` | The CRC does not match the bits |
| amber, `456#01  no ACK` | No receiver drove the ACK slot dominant |
| `stuff error in data of 222` | Six equal bits in a row |
| `form error in end of frame of 123` | A dominant bit where a recessive one belongs |
| `cut off in DLC of 123` | The selection ends in the middle of a frame |

## What it shows you

- **Cells of any size, measured**: each frame is as long as its bits, stuff bits included.
  `Measure` cuts long captures into frames without rendering them, so BitPrism can lay out a
  capture of many megabytes quickly. `render` and `measure` share one cutter, and a test checks
  that they cut alike (`check::same_cuts`) wherever a chunk ends, as long as chunks are longer
  than a frame. BitPrism's are: 256 KiB.
- **Starting anywhere**: BitPrism may render from any cell, so each piece is read from its own
  first bit, and no piece is longer than a chunk.
- **Bad data is an answer**: a broken frame is a colored cell that says why, never an `Err`.
- **One text per cell**: notes follow the frame in its own text rather than in a second column
  (`Cell::with_detail`). BitPrism draws that column at a fixed offset meant for short instruction
  names, and frames are longer than that.
- **Typing values**: `encode` takes `cansend` syntax (`123#DEADBEEF`, `1F334455#11`, `321#R4`)
  and writes the frame with its stuff bits, CRC and ACK. It ignores notes after the frame, since
  the prompt starts with the cell's text. Inserting works for any frame. Replacing a frame works
  only when the new one has as many bits, since stuff bits change the length.

See [Cells](../../README.md#cells), [Scans](../../README.md#scans) and
[Typing values](../../README.md#typing-values) in the guide.
