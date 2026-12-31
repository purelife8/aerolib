# aerolib

Scientific and engineering routines for aerodynamics, written in Rust.

## v0.1.0 scientific computing routines

See the [confirmed initial specification](docs/initial-specification.md) for formulas, units, API signatures, errors, and array conventions.

- Isentropic flow, including critical pressure coefficient Cp*.
- ISO standard atmosphere, ISA temperature offset (ISA + ΔT), and sonic unit Reynolds number Re* [1/m].
- 1D nearest, linear, natural cubic, PCHIP, Akima and Makima interpolation, and multilinear rectilinear grids (1–16 dimensions).

### Example: isentropic pressure ratio

The library calculates the total-to-static pressure ratio for a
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
| `crates/excel` | Native Windows x64 XLL (xll-rs) |
| `crates/wasm` | wasm-bindgen JavaScript adapter and browser demo |

## Rust

Install stable Rust using [rustup](https://rustup.rs/) and run from the repository root:

```sh
cargo test -p aerolib-core
cargo run -p aerolib-core --example pressure_ratio
```

The existing Rust ISA functions remain available. For an offset in kelvins at
fixed reference pressure altitude, use
`atmosphere::isa_with_delta_t(10000.0, atmosphere::AltitudeType::Geopotential, 15.0)`.
The single-property and Reynolds-number functions have corresponding
`*_with_delta_t` variants.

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
`OverflowError`. NumPy is installed as a Python package dependency.
Examples:

```python
import aerolib
import numpy as np

cp_star = aerolib.critical_pressure_coefficient(np.arange(0.6, 1.01, 0.05))
state = aerolib.isa(10000)
print(state.sonic_unit_reynolds_number)
print(aerolib.isa([0, 5000, 10000]))  # N x 8
print(aerolib.isa(10000, delta_t=15.0))  # ISA + 15 K
print(aerolib.isa_reynolds_number(10000, 0.8, 2, delta_t=-15.0))
x = [0, 1, 2, 3, 4]
y = [0, 2, 1, 4, 3]
f = aerolib.Interpolator1D(x, y, method="akima")
print(f([0.5, 1.5, 2.5]))
```

## Excel (Windows x64)

Install 64-bit Rust with the MSVC toolchain and Visual Studio C++ build tools.
The adapter uses [xll-rs](https://crates.io/crates/xll-rs) for Excel registration, array returns and ABI handling, with explicit Q-type registration to support mixed cell values and errors. No Python runtime is needed.
From the repository root, in PowerShell:

```powershell
cargo build --release -p aerolib-excel --lib --target x86_64-pc-windows-msvc
Copy-Item target/x86_64-pc-windows-msvc/release/aerolib_excel.dll target/x86_64-pc-windows-msvc/release/aerolib.xll
cargo run --release -p aerolib-excel --bin generate-intellisense --target x86_64-pc-windows-msvc -- target/x86_64-pc-windows-msvc/release/aerolib.IntelliSense.xml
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

Dynamic-array Excel (Microsoft 365 / Excel 2021 or newer) supports spilling
query ranges directly. Examples:

```excel
=AEROLIB.CRITICAL_PRESSURE_COEFFICIENT(A2:A21)
=AEROLIB.ISA_SONIC_UNIT_REYNOLDS_NUMBER(A2:A21)
=AEROLIB.ISA(A2:A21)
=AEROLIB.ISA(A2:A21,,,15)
=AEROLIB.ISA_SONIC_UNIT_REYNOLDS_NUMBER(10000,,,-15)
=AEROLIB.ISA_REYNOLDS_NUMBER(10000,0.8,2,,,15)
=AEROLIB.INTERP1D(E2#,A2:A11,B2:B11,"akima")
=AEROLIB.INTERP2D(F1:J1,E2:E6,B1:D1,A2:A4,B2:D4)
```

The ISA state spills eight columns. For 2D values use rows y and columns x.
3D values stack z layers vertically, and INTERPN uses one column per axis with
explicit lengths and x-fastest flattened values. Invalid query cells produce
individual Excel errors. Structural errors invalidate the entire function.
Windows CI exercises XLOPER12 ABI wrappers and memory cleanup; actual Excel
registration, recalculation and spill behavior require a manual GUI test.

### Function help and optional in-cell IntelliSense

All 36 XLL functions register Japanese function and argument descriptions with
Excel's Function Arguments dialog. Type the function name (for example
`=AEROLIB.ISA`) and press Ctrl+A, or select it from Insert Function (fx).
Descriptions include units, valid options, defaults and array layouts.

For tooltips while editing a formula, optionally install the separate
[Excel-DNA IntelliSense](https://github.com/Excel-DNA/IntelliSense/releases)
64-bit add-in (`ExcelDna.IntelliSense64.xll`), following your organization's
add-in security policies. Keep the generated XML beside aerolib's XLL:

```text
aerolib-xll-windows-x64/
  aerolib.xll
  aerolib.IntelliSense.xml
```

Both files are included in the Windows XLL CI artifact. Load the IntelliSense
add-in and aerolib in Excel; type `=AEROLIB.ISA(` to see the argument help
(the XML marks optional arguments using square brackets). The separate
IntelliSense add-in is not bundled or required for numerical calculations
or the standard Function Arguments dialog. Keep the XML basename identical
to the XLL basename, even if you rename the XLL.

The [official IntelliSense usage instructions](https://github.com/Excel-DNA/IntelliSense/wiki/Usage-Instructions)
describe this external XML format. The standalone Rust generator and XLL
registration use a single metadata table, `crates/excel/src/function_help.rs`.
The generator also works on Linux, without Excel or the Windows toolchain:

```sh
cargo run -p aerolib-excel --bin generate-intellisense -- aerolib.IntelliSense.xml
```

### ISA temperature offset

The ISA state and all eight single-property functions take optional trailing
arguments `unit="m", altitude_type="geopotential", delta_t=0.0`. For Reynolds
number these follow `altitude, mach, length=1.0`. A positive or negative
`delta_t` in K shifts the temperature at the same ISA reference pressure
altitude: pressure stays unchanged and all other properties are recomputed.
It is not a hydrostatic non-standard-atmosphere model. For batches, a scalar
offset applies to every query. The pressure-altitude and geometric conversion
functions are unchanged. The corrected absolute temperature must be positive.

## WASM (browser)

Install stable Rust and [wasm-pack](https://github.com/wasm-bindgen/wasm-pack):

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
cd crates/wasm
wasm-pack build --target web --out-dir pkg
python -m http.server 8080 --bind 127.0.0.1
```

Open http://127.0.0.1:8080 in a browser. The HTML demo includes isentropic flow, ISA and interpolation; it executes the compiled
Rust functions locally in the browser, not on the HTTP server. Leave the gamma
field empty to use 1.4 and the ISA offset field empty to use 0 K. JavaScript may call `pressure_ratio(0.8)` or
`pressure_ratio(0.8, 1.4)`.

JavaScript also exposes `*_batch` functions returning Float64Array. Scalar
ISA returns an object, `isa_batch` returns an N×8 flattened array; coordinate
tuples for multi-input batch functions are passed consecutively.
For a temperature offset, use `isa(10000, undefined, undefined, 15)` or
`isa_batch([0, 10000], "m", "geopotential", 15)`.
For example: `interp1d_batch([0.5,1.5], [0,1,2], [0,2,1])`.

For a Node.js smoke test:

```sh
wasm-pack build --target nodejs --out-dir pkg-node
node tests/smoke.cjs
```

## Build artifacts

The GitHub Actions workflow checks the Rust core and builds/tests Python wheels
and a WASM module. It also builds the 64-bit Windows Excel add-in and its IntelliSense XML. Download
artifacts from a completed Actions run; installing into Excel is a manual test.

This is an initial implementation under development, not a production release. Nothing is published
to PyPI, crates.io, npm, or conda repositories. The initial XLL dependency
choice is provisional and should be evaluated before production deployment.
