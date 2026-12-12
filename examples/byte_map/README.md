# Byte map

Draws any data as a map: each byte a pixel, laid along a
[Hilbert curve](https://en.wikipedia.org/wiki/Hilbert_curve), so bytes close together in the data
stay close together in the picture. Code, text, tables, padding and compressed data each make a
shape of their own, so a glance at the map shows how a file is laid out.

![The byte map of byte_map's own .wasm in BitPrism](preview.png)

## Try it

```sh
cargo build --target wasm32-wasip1 --release
```

1. In BitPrism, choose **Plugins › Load Plugin…** and pick
   `target/wasm32-wasip1/release/byte_map.wasm`.
2. Open a program or a firmware image and select all of it.
3. Right-click › **Convert to › Byte map** and pick a variant:
   - **by class**: each byte colored by its kind
   - **by entropy**: each byte colored by how random the bytes around it are

| By class | Bytes |
|----------|-------|
| black | `00` |
| white | `FF` |
| blue | printable ASCII, `20` to `7E` |
| green | other ASCII: control characters and `7F` |
| red | `80` to `FE` |

By entropy runs from black (the same byte over and over) through purple and orange to pale yellow
(as random as can be: compressed or encrypted data). Entropy is measured over the 64 bytes around
each byte.

The map is one square, or two side by side, of up to 512 × 512 pixels. Past 512 KiB, each pixel
stands for several bytes: by class mixes their colors, by entropy measures all of them. The end of
the last square, past the data, is left clear.

## What it shows you

- **An image that isn't a picture file**: any data can be drawn, here to show its structure.
- **A size known early**: the map's size follows from the data's length alone, and stops growing
  at 512 KiB. So `image_size` asks for at most that much (`NeedMore`) and knows the size before
  `image` reads a pixel.
- **Transparent pixels**: `Rgba8` with alpha 0 where the map has no data.
- **Bounded work**: both variants read each byte a fixed number of times. 256 MiB takes about
  1.5 s by class and 0.8 s by entropy in wasm (timed under Node), inside the 5 s an `image` call
  may take.

See [Images](../../README.md#images) in the guide.
