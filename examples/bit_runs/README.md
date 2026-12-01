# Bit runs

Splits bits into runs of the same bit and shows each run as one cell, such as `1 × 4` for four
1 bits in a row. Good for looking at bit patterns, padding and run-length data.

![Bit runs in BitPrism](screenshot.png)

## Try it

```sh
cargo build --target wasm32-wasip1 --release
```

1. In BitPrism, choose **Plugins › Load Plugin…** and pick
   `target/wasm32-wasip1/release/bit_runs.wasm`.
2. Open any file and select some bytes.
3. Right-click › **Convert to › Bit runs** and pick a variant:
   - **by bit**: runs of 1 stand out, runs of 0 are dimmed
   - **by length**: one color per run length (the screenshot)
4. Edit a cell and type `1 × 7` (or `1x7`) to write a run.

## What it shows you

- **Cells of any size**: `Cells::any_size()`, so each run is as long as it is. `render` returns
  cells whose lengths add up to exactly the bits it was given.
- **Variants**: two types from one plugin, told apart by `variant` in each call.
- **Colors**: `Cell::colored` with theme colors (`Info`, `Muted`, `Series(n)`), readable in light
  and dark mode.
- **Typing values**: `encode` writes a run; `input_format` shows how one looks.

See [Cells](../../README.md#cells), [Variants](../../README.md#variants) and
[Typing values](../../README.md#typing-values) in the guide.
