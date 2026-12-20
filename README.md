# Data-Visualizer

Cross-platform (Windows / Linux / macOS) desktop app to explore datasets:
summary statistics, skewness measures, charts and exports.

## Layout
- `crates/dv-core`: dataset model, statistics and chart data (pure Rust, no GUI)
- `crates/dv-data`: reading datasets from CSV, JSON, XLSX and typed-in text
- `crates/dv-config`: settings (theme) and the recent files list
- `crates/dv-app`: the desktop app (iced GUI)

## Run
```
cargo run -p dv-app      # start the app
cargo test               # run all tests
```

See `TODO.md` for the project goals and open questions.
