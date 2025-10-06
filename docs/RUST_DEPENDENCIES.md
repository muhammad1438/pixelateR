# Rust Dependencies for PixelateR (Updated)

This document lists the Rust crates we will use to re‑implement pyxelate with close functional parity and improved performance. It aligns with the staged plan in `CONVERSION_PLAN.md` and explains trade‑offs versus Python libraries.

## Python → Rust Mapping (Target Choices)

- numpy → `ndarray`: core n‑dimensional arrays and numerics.
- scikit‑image → `image` for I/O + custom implementations for filters, color spaces, CLAHE, padding rules to match behavior precisely.
- scikit‑learn (BGM, KMeans) → custom implementations (we implement KMeans first, then a minimal Bayesian GMM).
- numba → native Rust (compilation by default, no JIT needed).
- scipy (SVD, linalg) → `ndarray-linalg` (LAPACK bindings) with BLAS backend.
- argparse → `clap`.

Optional/fallback crates are noted but not in the default stack to preserve parity and control.

## Recommended Cargo.toml (Baseline)

```toml
[package]
name = "pixelate-r"
version = "0.1.0"
edition = "2021"

[dependencies]
# Arrays and numerics (NumPy replacement)
ndarray = { version = "0.15", features = ["rayon", "serde"] }

# Linear algebra (SVD, eigens, etc.)
ndarray-linalg = { version = "0.16" }

# Image I/O (PNG/JPEG/TIFF)
image = { version = "0.24", features = ["png", "jpeg", "tiff"] }

# CLI
clap = { version = "4.4", features = ["derive", "cargo"] }

# Parallelism
rayon = "1.8"

# Error handling and utilities
thiserror = "1.0"
anyhow = "1.0"
serde = { version = "1.0", features = ["derive"] }

# Randomness
rand = "0.8"
rand_distr = "0.4"

# Math helpers
num-traits = "0.2"
approx = "0.5"

[dev-dependencies]
criterion = { version = "0.5", features = ["html_reports"] }
proptest = "1.4"
approx = "0.5"

[features]
# Enable a BLAS backend via feature flags as needed
openblas = ["ndarray-linalg/openblas-static"]
netlib = ["ndarray-linalg/netlib-static"]
intel-mkl = ["ndarray-linalg/intel-mkl-static"]

[[bench]]
name = "performance"
harness = false
```

Notes:
- We intentionally avoid `imageproc`, `palette`, and `lab` in the baseline to keep behavior identical to pyxelate by writing precise custom implementations (HSV/LAB conversions, DeltaE, CLAHE, Sobel padding rules).
- `nalgebra` can be added if we find ergonomic benefits, but `ndarray` + `ndarray-linalg` should suffice.
- SIMD helpers like `wide` or `std::simd` can be considered in the optimization phase; not required initially.

## Crate Rationale and Usage

- `ndarray`: N‑dim arrays, broadcasting, views; used across image buffers and math.
- `ndarray-linalg`: SVD for the preprocessing step and any needed matrix decompositions.
- `image`: reading/writing images and basic pixel buffers.
- `clap`: robust CLI with derive macros; mirrors Python CLI UX.
- `rayon`: per‑channel and per‑tile parallelization in hot paths.
- `thiserror`/`anyhow`: ergonomic error types and context.
- `serde`: serialization where helpful (e.g., fixtures, debug dumps).
- `rand`/`rand_distr`: KMeans init, BGM priors/sampling where needed.
- `approx`: tolerance‑based float comparisons in tests.

## Optional/Fallback Crates (Not default)

- `palette` and/or `lab`: ready‑made color conversions. We prefer bespoke code to match scikit‑image numerics exactly; consider only if development time outweighs minor numeric differences.
- `smartcore`: KMeans is available, but we will implement our own for tighter control and parity; can be used temporarily if needed.
- `nalgebra`: add if matrix operations outside `ndarray-linalg` become ergonomic bottlenecks.
- `wide` or `std::simd`: for SIMD acceleration during the optimization phase.

## BLAS Backend Selection

`ndarray-linalg` needs a BLAS/LAPACK backend for good performance:

- OpenBLAS (general Linux/macOS): enable `--features openblas`.
- Intel MKL (Intel CPUs, fastest): enable `--features intel-mkl`.
- Netlib (reference, slower): enable `--features netlib`.

Select one feature at build time; don’t enable multiple backends together.

## Areas Requiring Custom Implementation

1) Bayesian Gaussian Mixture (BGM)
- Minimal tied‑covariance BGM with pyxelate’s init logic and priors (auto vs fixed palettes), including sqrt adjustment for monochrome probabilities.

2) KMeans
- Simple, deterministic KMeans for init/palette learning with configurable iterations and tolerance.

3) Color Spaces and Metrics
- RGB↔HSV, RGB↔LAB, and DeltaE CIEDE2000 aligned to scikit‑image semantics.

4) Image Processing
- Sobel with padding rules identical to pyxelate’s `_pad` and tile aggregation.
- Median filter in HSV (3x3), alpha‑edge dilation (`square(3)`), CLAHE‑like local contrast.

5) Dithering Algorithms
- Naive, Bayer (4x4), Floyd‑Steinberg, Atkinson matching python behavior and edge handling.

## Testing and Parity Strategy

- Golden outputs: generate with Python pyxelate using the venv at `/home/muhammad/AIagent/vllm_env`.
- Exact comparisons for fixed‑palette + no‑dither paths on small fixtures.
- Tolerance‑based (MSE/PSNR) for auto‑palette and dithered outputs.
- Determinism: fix seeds and inputs; document any stochastic components.

Example (manual):
```
source /home/muhammad/AIagent/vllm_env/bin/activate
python -m pyxelate.pyxelate.main input.png output.png --palette 8 --dither none --sobel 3 --depth 1 --alpha 0.6
```

## Performance Considerations

- Start with correctness; add `rayon` parallelism in channel/tile loops.
- Introduce BLAS features once SVD lands; benchmark with `criterion`.
- Consider SIMD after parity is stable.
- Reuse buffers to reduce allocations and cache misses.

## Recommendation

Proceed with the baseline dependency set and custom implementations where parity is sensitive. Keep optional crates as escape hatches, but default to precise, controllable code paths to match pyxelate behavior and enable targeted optimizations later.

