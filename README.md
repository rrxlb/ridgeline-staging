# Ridgeline

A small Rust command-line tool for drawing mountain posters. This public example doubles as a gallery submission and screenshot test for built.rs. The landscapes are fictional.

## Draw a poster

With stable Rust installed, run either command from the repository root.

```sh
cargo run --locked -- dawn dawn.svg
cargo run --locked -- dusk dusk.svg
```

Open the resulting SVG in a browser. Choose a new output filename each time. The tool refuses to overwrite existing files.

## How it works

Each mountain range starts with a broad silhouette. Several sine waves add detail along the ridge. A fixed seed makes repeated runs reproducible. Both palettes use the same 1440 × 900 canvas and require no dependencies, images or network access.

Run `cargo test --locked` to check the output.
