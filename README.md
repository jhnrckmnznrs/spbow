# SPBoW

SPBoW is a Rust program for extracting stable persistence bag-of-words features from persistence diagram CSV files. It loads persistence diagrams, optionally applies voxel spacing metadata, samples persistence points, trains a Gaussian Mixture Model, and writes normalized feature vectors to a CSV file.

## Project structure

```text
spbow/
├── Cargo.toml
├── README.md
├── .gitignore
└── src/
    ├── main.rs
    ├── lib.rs
    ├── config.rs
    ├── error.rs
    ├── types.rs
    ├── io.rs
    ├── points.rs
    ├── sampling.rs
    ├── model.rs
    └── features.rs
```

## Requirements

Install Rust using `rustup` if it is not already installed.

```bash
rustc --version
cargo --version
```

The project is configured with Rust edition 2024. If your local Rust toolchain does not support edition 2024, change this line in `Cargo.toml`:

```toml
edition = "2024"
```

## Input data

The program expects persistence diagram CSV files in the directory configured in `src/config.rs`:

```rust
pub const ROOT_DIR: &str = "../PhD/images/pers_diag_2/original";
```

Each persistence diagram CSV should contain two columns:

```text
birth,death
```

If the diagram CSV files do not have headers, keep:

```rust
pub const DIAGRAM_CSV_HAS_HEADERS: bool = false;
```

If they do have headers, set it to `true`.

## Optional spacing metadata

Voxel spacing can be provided through `spacing.csv`, configured in `src/config.rs`:

```rust
pub const SPACING_CSV: Option<&str> = Some("./spacing.csv");
```

The spacing CSV should contain filenames and spacing values, for example:

```csv
filename,spacing
sample_001.tif,0.25
sample_002.tif,0.25
```

If you do not want to use spacing metadata, set:

```rust
pub const SPACING_CSV: Option<&str> = None;
```

## Configuration

Main parameters are in `src/config.rs`:

```rust
pub const GMM_K: usize = 25;
pub const GMM_N_RUNS: usize = 10;
pub const GMM_MAX_POINTS: usize = 50_000;

pub const PERSISTENCE_Q_LOW: f64 = 0.05;
pub const PERSISTENCE_Q_HIGH: f64 = 0.95;

pub const OUTPUT_CSV: &str = "grayfeatures2.csv";
```

## Build

Check that the project compiles:

```bash
cargo check
```

Build the debug version:

```bash
cargo build
```

Build the optimized release version:

```bash
cargo build --release
```

## Run

Run the program with:

```bash
cargo run
```

For a faster optimized run:

```bash
cargo run --release
```

The output CSV is written to the path configured by `OUTPUT_CSV` in `src/config.rs`.

## Output format

The output CSV contains one row per persistence diagram:

```csv
filename,f0,f1,f2,...
example.csv,0.123,0.045,0.089,...
```

The feature columns are normalized SPBoW features computed using posterior responsibilities from the trained Gaussian Mixture Model.

## Notes for GitHub

Recommended files to commit:

```text
Cargo.toml
Cargo.lock
README.md
.gitignore
src/
```

Do not commit generated outputs or local datasets unless they are small and intentionally part of the repository.

Recommended `.gitignore` entries include:

```gitignore
/target/
grayfeatures*.csv
*.features.csv
spacing.csv
data/
images/
PhD/
.vscode/
.idea/
.DS_Store
Thumbs.db
*.log
```
