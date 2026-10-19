# Atmarsphere

A data analysis framework for Martian atmospheric data.

## Getting Started

### Download the data

The analysis uses the calibrated **MODRDR** products from the REMS instrument on board Curiosity, published in the [PDS Atmospheres Node](https://atmos.nmsu.edu/PDS/data/mslrem_1001/DATA/). These are the `*RMD*.TAB` files. All downloads are stored under `data/raw/`.

#### Using `rclone` (recommended)

`rclone` downloads files in parallel and resumes interrupted transfers, so it is the fastest option:

```bash
rclone copy :http: data/raw \
  --http-url https://atmos.nmsu.edu/PDS/data/mslrem_1001/DATA/ \
  --include "*RMD*.TAB" \
  --transfers 4 --checkers 4 --tpslimit 5 \
  -P
```

#### Using `wget`

If `rclone` is not available, use `wget` instead:

```bash
wget -r -np -nH --cut-dirs=4 -A "*RMD*.TAB" -R "index.html*" -P data/raw \
  https://atmos.nmsu.edu/PDS/data/mslrem_1001/DATA/
```

### Download a subset of sols

You don't need to download the whole `DATA/` directory. You can select only the sols you want to work with.

For example, the following command downloads the first seven sol blocks. Together they cover sols 1–707, a little more than one Martian year (~668 sols):

```bash
rclone copy :http: data/raw \
  --http-url https://atmos.nmsu.edu/PDS/data/mslrem_1001/DATA/ \
  --include "/{SOL_00001_00089,SOL_00090_00179,SOL_00180_00269,SOL_00270_00359,SOL_00360_00449,SOL_00450_00583,SOL_00584_00707}/*/*RMD*.TAB" \
  --transfers 4 --checkers 4 --tpslimit 5 \
  -P
```

With `wget`:

```bash
wget -r -np -nH --cut-dirs=4 -A "*RMD*.TAB" -R "index.html*" -P data/raw \
  https://atmos.nmsu.edu/PDS/data/mslrem_1001/DATA/{SOL_00001_00089,SOL_00090_00179,SOL_00180_00269,SOL_00270_00359,SOL_00360_00449,SOL_00450_00583,SOL_00584_00707}/
```
