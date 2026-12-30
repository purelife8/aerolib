# aerolib

Scientific and engineering routines for aerodynamics, written in Rust.

## First sample: isentropic pressure ratio

This proof of concept calculates the total-to-static pressure ratio for a
calorically perfect gas undergoing isentropic deceleration:

```math
\frac{p_0}{p} = \left(1 + \frac{\gamma - 1}{2}M^2\right)^{\gamma/(\gamma-1)}
```

For Mach 0.8 and gamma 1.4, the expected result is **1.524340009559**.
The core function is implemented once and shared by all adapters. Python, Excel,
and JavaScript use 1.4 (the calorically perfect air model) when gamma is omitted.
An explicit gamma is always validated, even if it is zero. The Rust core retains
its explicit two-argument signature and exposes the shared `DEFAULT_GAMMA` constant.

| Crate | Purpose |
| --- | --- |
| `crates/core` | Pure Rust calculation and tests |
| `crates/python` | PyO3 Python extension |
| `crates/excel` | Native Windows x64 XLL (xll-rs/xllgen) |
| `crates/wasm` | wasm-bindgen JavaScript adapter and browser demo |

## Rust

Install stable Rust using [rustup](https://rustup.rs/) and run from the repository root:

```sh
cargo test -p aerolib-core
cargo run -p aerolib-core --example pressure_ratio
```

## Python (Linux or Windows)

Install stable Rust, Python 3.10 or newer, and the platform's native linker
(MSVC C++ build tools on Windows). The following commands assume an activated
virtual environment or conda environment:

```sh
python -m pip install maturin
cd crates/python
maturin develop --release
python -c "import aerolib; print(aerolib.pressure_ratio(0.8))"
python tests/smoke.py
```

To build a wheel instead of installing into the development environment,
run `maturin build --release` in the same directory. Install the generated wheel
from `target/wheels` using pip.

Both `pressure_ratio(0.8)` and `pressure_ratio(0.8, gamma=1.4)` return the
same value. `gamma=None` also uses the default. Other specific heat ratios are
supported by passing them explicitly.

Invalid Mach/gamma values raise `ValueError`; a non-finite result raises
`OverflowError`.

## Excel (Windows x64)

Install 64-bit Rust with the MSVC toolchain and Visual Studio C++ build tools.
This proof of concept uses the experimental Rust ecosystem crates
[xll-rs](https://crates.io/crates/xll-rs) and [xllgen](https://crates.io/crates/xllgen),
which supply Excel registration and ABI handling; no Python runtime is needed.
From the repository root, in PowerShell:

```powershell
cargo build --release -p aerolib-excel --target x86_64-pc-windows-msvc
Copy-Item target/x86_64-pc-windows-msvc/release/aerolib_excel.dll target/x86_64-pc-windows-msvc/release/aerolib.xll
```

In 64-bit desktop Excel, select File > Options > Add-ins > Manage Excel Add-ins >
Go > Browse, then select the generated `aerolib.xll`. This loads the registered
native add-in. Follow your organization's policies for loading trusted add-ins.

In a cell enter:

```excel
=AEROLIB.PRESSURE_RATIO(0.8)
=AEROLIB.PRESSURE_RATIO(0.8,1.4)
=AEROLIB.PRESSURE_RATIO(0.8,1.67)
```

The first two formulas return 1.524340009559. The third uses the specified
value 1.67. The second argument is optional; explicitly invalid numeric inputs
(such as 0 or 1 for gamma) return `#NUM!`.

This initial adapter supports scalar numeric arguments only. An actual Excel
session is necessary to verify function registration and recalculation; the
Windows CI job builds the XLL and tests the generated XLOPER12 ABI wrapper
with missing, explicit, and invalid gamma arguments, but does not automate Excel itself.

## WASM (browser)

Install stable Rust and [wasm-pack](https://github.com/wasm-bindgen/wasm-pack):

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
cd crates/wasm
wasm-pack build --target web --out-dir pkg
python -m http.server 8000
```

Open http://localhost:8000 in a browser. The HTML demo executes the compiled
Rust function locally in the browser, not on the HTTP server. Leave the gamma
field empty to use 1.4. JavaScript may call `pressure_ratio(0.8)` or
`pressure_ratio(0.8, 1.4)`.

For a Node.js smoke test:

```sh
wasm-pack build --target nodejs --out-dir pkg-node
node tests/smoke.cjs
```

## Build artifacts

The GitHub Actions workflow checks the Rust core and builds/tests Python wheels
and a WASM module. It also builds the 64-bit Windows Excel add-in. Download
artifacts from a completed Actions run; installing into Excel is a manual test.

This is a development sample, not a production release. Nothing is published
to PyPI, crates.io, npm, or conda repositories. The initial XLL dependency
choice is provisional and should be evaluated before production deployment.
