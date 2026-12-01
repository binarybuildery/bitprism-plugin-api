# Netpbm

Draws Netpbm pictures right in the data: PBM (black and white), PGM (gray) and PPM (color).

![A PPM picture drawn in BitPrism](screenshot.png)

## Try it

```sh
cargo build --target wasm32-wasip1 --release
```

1. In BitPrism, choose **Plugins › Load Plugin…** and pick
   `target/wasm32-wasip1/release/netpbm.wasm`.
2. Open [`samples/gradient.ppm`](samples/gradient.ppm) and select all of it.
3. Right-click › **Convert to › Netpbm › PPM**.

A file that isn't the chosen format says why instead, such as `not a PGM: it starts with P6`.

## What it shows you

- **Images**: each variant has `shown_as: image`, so BitPrism draws a picture instead of cells.
- **Two steps**: `image_size` reads only the header, so BitPrism can make room before the picture
  exists. It asks for more bytes (`NeedMore`) if the header is longer. `image` then decodes the
  pixels in the background.
- **Pixel formats**: PBM and PGM return `gray8`, PPM returns `rgb8`. Small pictures use the
  `pixelated` filter so their pixels stay sharp.
- **Saying why**: `Invalid { reason }` puts a short message in the row.

Only the binary forms (`P4`, `P5`, `P6`) are read, with 8- or 16-bit samples.

See [Images](../../README.md#images) in the guide.
