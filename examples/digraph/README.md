# Digraph

Draws any data as a 256 × 256 square with a pixel for each pair of neighbouring bytes: the first
byte across, the byte after it down, `00` at the top left. The more often a pair occurs, the
brighter its pixel, on a log scale so a pair seen once still shows beside one seen millions of
times. Pairs that never occur stay black.

Each kind of data leaves its own pattern. Text fills a square between `20` and `7F`, lowercase
letters brightest. Machine code makes a busy grid with bright lines at its common opcodes and at
`00`. Tables of numbers make lines and blocks. Compressed or encrypted data fills the whole square
evenly.

![The digraph of digraph's own .wasm in BitPrism](preview.png)

## Try it

```sh
cargo build --target wasm32-wasip1 --release
```

1. In BitPrism, choose **Plugins › Load Plugin…** and pick
   `target/wasm32-wasip1/release/digraph.wasm`.
2. Open a file and select some of it: a whole program, or just one of its sections.
3. Right-click › **Convert to › Digraph**.

Try it on `samples/pairs.bin`, written by `samples/make_pairs.py`: text, then the bytes `00` to
`FF` in a row, which draw a line just under the diagonal.

Colors run along magma: dark purple for the rarest pairs, through red and orange, to pale yellow for
the most common one.

## What it shows you

- **An image of a fixed size**: `image_size` answers 256 × 256 at once, without reading the data,
  unless the data has fewer than two whole bytes.
- **Rgb8 pixels** with `Filter::Pixelated`, so each pair stays a sharp square when scaled up.
- **Bounded work**: one pass over the data, counting into 65 536 counters. 256 MiB of random bytes
  takes about 0.6 s in wasm (timed under Node), inside the 5 s an `image` call may take.
- **Checked against a second reading**: the tests compare the pairs drawn with the ones
  `make_pairs.py` counts.

See [Images](../../README.md#images) in the guide.
