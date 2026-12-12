# Entropy strip

Shows any data as blocks, one cell each, with the block's
[Shannon entropy](https://en.wikipedia.org/wiki/Entropy_(information_theory)) in bits a byte and
how random that is, colored by band. Padding, text, code and compressed or encrypted data each
fall in a band of their own, so a glance down the strip shows where a file keeps what.

![The entropy of samples/blocks.bin in 256-byte blocks in BitPrism](preview.png)

## Try it

```sh
cargo build --target wasm32-wasip1 --release
```

1. In BitPrism, choose **Plugins › Load Plugin…** and pick
   `target/wasm32-wasip1/release/entropy_strip.wasm`.
2. Open a program, a firmware image or an archive and select all of it.
3. Right-click › **Convert to › Entropy strip** and pick a block size: **256 B**, **1 KiB** or
   **4 KiB**.

Try it on `samples/blocks.bin`, written by `samples/make_blocks.py`: seven blocks of 256 bytes, from
all zeros to bytes that look random, then a short block of text.

| Band | Color | Typically |
|------|-------|-----------|
| flat | dimmed | under 1 bit a byte: padding, one value repeated |
| low | blue | text, sparse tables |
| medium | green | machine code, packed structures |
| high | amber | dense data, compressed data with some structure left |
| random | red | compressed or encrypted data |

The bands compare a block's entropy with what random bytes measure in a block of the same size,
not with 8. A block can only show as many values as it has bytes, so random data measures about
7.18 bits a byte in 256-byte blocks and 7.95 in 4 KiB ones; measured against that, random data is
random at every block size, and code and text keep to their bands too. A short last block shows its
entropy alone, dimmed, since its few bytes would push it up a band, and one under 16 bytes shows
`?`.

Entropy counts how evenly the values are used, not their order: the bytes `00` to `FF` in a row
measure a full 8 bits, as random as can be.

## What it shows you

- **Cells of a fixed size per variant**: each variant has its own `Cells::fixed` size, and `render`
  reads the variant to know it.
- **Colors as roles**: `Muted`, `Info`, `Success`, `Caution` and `Critical` give five bands the
  theme keeps readable in light and dark mode.
- **A short last cell**: the data rarely ends on a block, so the last cell is measured differently.
- **Checked against a second reading**: the tests compare entropies with those `make_blocks.py`
  prints, and the expected entropy of random data with a Monte Carlo run.
- **Cheap per call**: a megabyte of 256-byte blocks renders in about 17 ms in wasm (timed under
  Node), well inside the 80 ms a `render` may take.

See [Cells](../../README.md#cells) in the guide.
