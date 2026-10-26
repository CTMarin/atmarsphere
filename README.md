# Atmarsphere

A Rust toolkit to ingest and analyse atmospheric pressure data measured by the REMS weather station on NASA's Curiosity rover (Gale crater), as published in the NASA PDS. It currently covers the first Martian year (~668 sols): the seasonal pressure cycle and the daily pressure cycle (thermal tide).

## Features

- Parser for REMS MODRDR `.TAB` files (headerless CSV, `-999.00` missing values, LMST/LTST sol times, pressure confidence flags).
- Ingestion of a whole directory into one Parquet file per sol, with a report of written, skipped and failed files, and logging.
- Lazy analysis with Polars.
- Branded SVG figures with Plotters (custom palette, embedded IBM Plex Sans font, signature).

## Requirements

- Rust (stable, edition 2024, so Rust 1.85 or newer)
- `rclone` or `wget` to download the data
- Optional: `rsvg-convert` (librsvg) to export the SVG figures to PNG

## Getting started

### 1. Download the data

The analysis uses the calibrated **MODRDR** products from the REMS instrument on board Curiosity, published in the [PDS Atmospheres Node](https://atmos.nmsu.edu/PDS/data/mslrem_1001/DATA/). These are the `*RMD*.TAB` files. All downloads are stored under `data/raw/`. The full dataset is large (several GB), so consider downloading only a subset of sols (see below).

#### Using `rclone` (recommended)

`rclone` downloads files in parallel and resumes interrupted transfers, so it is the fastest option:

```bash
rclone copy :http: data/raw \
  --http-url https://atmos.nmsu.edu/PDS/data/mslrem_1001/DATA/ \
  --include "*RMD*.TAB" \
  --transfers 8 --checkers 4 --tpslimit 5 \
  -P
```

#### Using `wget`

If `rclone` is not available, use `wget` instead:

```bash
wget -r -np -nH --cut-dirs=4 -A "*RMD*.TAB" -R "index.html*" -P data/raw \
  https://atmos.nmsu.edu/PDS/data/mslrem_1001/DATA/
```

#### Download a subset of sols

You don't need to download the whole `DATA/` directory. You can select only the sols you want to work with.

For example, the following command downloads the first seven sol blocks. Together they cover sols 1–707, a little more than one Martian year (~668 sols):

```bash
rclone copy :http: data/raw \
  --http-url https://atmos.nmsu.edu/PDS/data/mslrem_1001/DATA/ \
  --include "/{SOL_00001_00089,SOL_00090_00179,SOL_00180_00269,SOL_00270_00359,SOL_00360_00449,SOL_00450_00583,SOL_00584_00707}/*/*RMD*.TAB" \
  --transfers 8 --checkers 4 --tpslimit 5 \
  -P
```

With `wget`:

```bash
wget -r -np -nH --cut-dirs=4 -A "*RMD*.TAB" -R "index.html*" -P data/raw \
  https://atmos.nmsu.edu/PDS/data/mslrem_1001/DATA/{SOL_00001_00089,SOL_00090_00179,SOL_00180_00269,SOL_00270_00359,SOL_00360_00449,SOL_00450_00583,SOL_00584_00707}/
```

### 2. Ingest into Parquet

```bash
cargo run --release
```

This reads `data/raw/**/*RMD*.TAB` and writes one Parquet file per input file to `data/processed/`. Files that were already processed are skipped on re-runs. Logging is controlled with `RUST_LOG` (default `info`):

```bash
RUST_LOG=debug cargo run --release
```

### 3. Run the analyses

| Command | Output | Description |
|---|---|---|
| `cargo run --release --example seasonal_cycle` | `figures/seasonal_cycle.svg` | Daily (per-sol) mean pressure over the first Martian year. |
| `cargo run --release --example daily_pressure_cycle` | `figures/daily_pressure_cycle.svg` | Heatmap of the hourly pressure anomaly (hourly mean minus that sol's mean) by LTST hour and sol. |

The seasonal cycle is computed as hourly means in LMST, then the mean of the 24 hourly means, keeping only sols with all 24 hours. Sampling is uneven (5-minute blocks every hour plus some full-hour extended blocks), so a plain mean would over-weight the extended hours.

Both analyses use the same quality filter: non-null pressure and both confidence flags (oscillator, shadow effect) good.

To export a figure to PNG:

```bash
rsvg-convert -w 2400 figures/seasonal_cycle.svg -o figures/seasonal_cycle.png
```

## Project structure

```
src/main.rs          Ingestion binary
src/parser.rs        TAB file parser (with parser/columns.rs)
src/model/           Records, time, pressure, confidence flags, errors
src/storage.rs       DataFrame construction and Parquet output
src/ingest.rs        Directory ingestion and report
src/plot.rs          Branded figures
examples/            Analyses (seasonal_cycle, daily_pressure_cycle)
tests/               Integration tests and fixture
assets/fonts/        Embedded IBM Plex Sans fonts
```

## Tests

```bash
cargo test
```

## Customising the figures

Style constants live at the top of `src/plot.rs`: the signature text (`SIGNATURE_TEXT`), the optional logo (`LOGO_SVG_PATH`), the palette and the sizes.

## Data source and credits

REMS data comes from the NASA PDS Atmospheres Node, volume `mslrem_1001`: <https://atmos.nmsu.edu/PDS/data/mslrem_1001/>. REMS was developed by the Centro de Astrobiología (CSIC-INTA).

Reference: Gómez-Elvira, J. et al. (2012), REMS: The Environmental Sensor Suite for the Mars Science Laboratory Rover, Space Science Reviews 170, 583–640, <https://doi.org/10.1007/s11214-012-9921-1>.

## License

The code is released under the MIT License (see `LICENSE`). The fonts in `assets/fonts/` are IBM Plex Sans, © IBM Corp., distributed under the SIL Open Font License 1.1 (see `assets/fonts/OFL.txt`). They are embedded into the generated SVGs, so nothing has to be installed.
