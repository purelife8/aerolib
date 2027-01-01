# aerolib

aerolib は、航空宇宙・流体力学を中心とした科学技術計算ライブラリです。
数値計算のコアは Rust で実装し、同一の計算処理を Excel アドイン（XLL）、Python、WebAssembly（WASM）から利用できます。

**現在のバージョン：v0.1.0**

- [ダウンロード（GitHub Releases）](https://github.com/purelife8/aerolib/releases)
- [v0.1.0 仕様書（計算式、関数一覧、単位、エラー、配列規約）](docs/initial-specification.md)
- [変更履歴](docs/releases/v0.1.0.md)

## 1. 機能概要

| 分野 | 主な機能 |
| --- | --- |
| 等エントロピー流れ | 全圧比、全温比、全密度比、面積比、動圧、無次元流量、マッハ数の逆算、音速、圧力係数 Cp・音速圧力係数 Cp* |
| 国際標準大気（ISA） | ISO 2533 に基づく温度・圧力・密度・音速・粘性係数・動粘性係数・熱伝導率、音速基準の単位レイノルズ数 Re*、レイノルズ数、気圧高度・幾何高度換算、ISA 温度偏差 ΔT |
| 一次元補間 | 最近傍（nearest）、線形（linear）、自然三次スプライン（cubic）、PCHIP（pchip）、秋間（akima）、修正秋間（makima） |
| 多次元補間 | 直交格子上の双線形・三重線形・N 次元多重線形補間（1～16 次元）、範囲外処理（error、clamp、linear） |

- 計算は倍精度浮動小数点（Rust f64）で行い、基準単位は SI です。
- Excel、Python、WASM では比熱比を省略すると γ = 1.4 を使用します。
- ISA の高度範囲はジオポテンシャル高度 −2,000 ～ 80,000 m。高度の単位として m と ft を指定できます。
- ISA + ΔT は気圧高度を固定して温度を補正し、圧力は標準大気の値を維持します。その他の物性は補正後の温度から計算します。実気象の鉛直分布モデルではありません。
- Excel は配列のスピル、日本語の関数・引数ヘルプに対応します。Python は NumPy 配列、WASM は一括計算用 API に対応します。
- 物理的定義域外や非有限値等は明示的なエラーとし、外挿は明示指定しない限り行いません。

例えば、マッハ数 0.8、比熱比 1.4 の等エントロピー全圧比は約 **1.52434000956** です。

## 2. インストール・利用方法

ビルド済みファイルは [v0.1.0 の GitHub Release](https://github.com/purelife8/aerolib/releases/tag/v0.1.0) からダウンロードします。
ソースコードも GitHub Release の Source code（zip / tar.gz）から取得できます。

| 配布ファイル | 対応環境 |
| --- | --- |
| `aerolib-v0.1.0-xll-windows-x64.zip` | Windows、64 ビット版 Excel（動的配列対応の Microsoft 365 / Excel 2021 以降） |
| `aerolib-0.1.0-cp314-cp314-win_amd64.whl` | Windows x64、CPython 3.14 |
| `aerolib-0.1.0-cp314-cp314-manylinux_2_34_x86_64.whl` | Linux x86-64（glibc 2.34 以降）、CPython 3.14 |
| `aerolib-v0.1.0-wasm-web.zip` | WASM 対応のウェブブラウザ |
| Source code | Rust ソースコード（各インターフェースのビルド用） |
| `THIRD_PARTY_NOTICES.txt` | CI で取得した Rust 依存ライブラリのライセンス情報・通知文 |
| `SHA256SUMS.txt` | 配布ファイルの SHA-256 チェックサム |

Python wheel は v0.1.0 では通常の CPython 3.14 用のみを提供します。ほかの Python バージョンや OS ではソースからビルドしてください。PyPI、crates.io、npm、conda チャネルへの公開は行っていません。

### 2.1 Excel（Windows x64）

#### XLL の登録

1. Excel 用 ZIP を任意のフォルダに展開します。
2. Excel の **ファイル → オプション → アドイン** を開きます。
3. 画面下部の「管理」で「Excel アドイン」を選び、「設定」をクリックします。
4. 「参照」から展開した `aerolib.xll` を選び、登録します。
5. セルに `=AEROLIB.PRESSURE_RATIO(0.8)` と入力し、約 1.52434 が返ることを確認します。

XLL を利用するだけであれば Rust や Python のインストールは不要です。ダウンロードした XLL が Excel にブロックされる場合は、配布元とチェックサムを確認のうえ、Windows のファイルのプロパティから当該ファイルのブロック解除が許可されているか確認してください。組織のセキュリティポリシーに従い、Excel のセキュリティ設定を一律に無効化しないでください。

#### 関数・引数ヘルプ

すべての 36 関数に日本語の説明が登録されています。数式入力時に関数名の直後で Ctrl+A を押すか、数式バーの fx ボタンから「関数の引数」ダイアログを開くと、引数の単位・既定値等を確認できます。

数式入力中の IntelliSense（ツールチップ）を利用する場合は、次の手順を追加します。

1. [Excel-DNA IntelliSense の公式リリース](https://github.com/Excel-DNA/IntelliSense/releases)から **`ExcelDna.IntelliSense64.xll`** を入手します。通常の `ExcelDna64.xll` とは異なります。
2. `aerolib.xll` と `aerolib.IntelliSense.xml` を同じフォルダに置きます。
3. `ExcelDna.IntelliSense64.xll` も Excel アドインとして登録し、Excel を再起動します。

```text
AddIns/
├── aerolib.xll
├── aerolib.IntelliSense.xml
└── ExcelDna.IntelliSense64.xll  # 任意。別途入手
```

XML 自体を Excel に登録する必要はありません。XLL と XML のベース名を一致させてください。
Excel-DNA IntelliSense は任意の外部アドインであり、aerolib の計算や標準の引数ダイアログには不要です。

#### 使用例

```excel
=AEROLIB.PRESSURE_RATIO(0.8)
=AEROLIB.CRITICAL_PRESSURE_COEFFICIENT(0.8)
=AEROLIB.ISA(10000)
=AEROLIB.ISA(10000,,,15)
=AEROLIB.ISA_SONIC_UNIT_REYNOLDS_NUMBER(10000)
=AEROLIB.ISA_REYNOLDS_NUMBER(10000,0.8,2,,,15)
=AEROLIB.INTERP1D(E2:E101,$A$2:$A$11,$B$2:$B$11,"akima")
```

- `ISA(10000,,,15)` は高度 10,000 m で ISA + 15 K の物性を計算します。
- ISA 全状態は温度 [K]、圧力 [Pa]、密度 [kg/m³]、音速 [m/s]、粘性係数 [Pa·s]、動粘性係数 [m²/s]、熱伝導率 [W/(m·K)]、Re* [1/m] の順で 8 列にスピルします。
- `=AEROLIB.ISA(A2:A11,,,15)` のように高度範囲を指定すると N 行 × 8 列に展開します。スピル先は空欄にしておきます。
- 一次元補間の結果はクエリ範囲と同じ形状です。二次元補間の値表は「行 = y、列 = x」とし、三次元では z 層を縦に連結します。詳細は[仕様書](docs/initial-specification.md)を参照してください。

### 2.2 Python（Windows / Linux）

利用する Python 3.14 環境（venv、conda 等）を有効化し、ダウンロードした wheel をインストールします。NumPy は pip が依存パッケージとしてインストールします。

Windows：

```powershell
python -m pip install .\aerolib-0.1.0-cp314-cp314-win_amd64.whl
```

Linux：

```bash
python -m pip install ./aerolib-0.1.0-cp314-cp314-manylinux_2_34_x86_64.whl
```

```python
import aerolib
import numpy as np

# 等エントロピー流れ
print(aerolib.pressure_ratio(0.8))
print(aerolib.critical_pressure_coefficient(np.arange(0.6, 1.01, 0.05)))

# ISA + 15 K
state = aerolib.isa(10000, delta_t=15.0)
print(state.temperature)  # 238.15 K
print(state.sonic_unit_reynolds_number)
print(aerolib.isa([0, 5000, 10000], delta_t=15.0))  # (3, 8) ndarray

# 一次元秋間補間（補間器を繰り返し利用可能）
f = aerolib.Interpolator1D([0, 1, 2, 3, 4], [0, 2, 1, 4, 3], method="akima")
print(f([0.5, 1.5, 2.5]))
```

単一値の計算は float（ISA 全状態は AtmosphereState）、配列計算は NumPy ndarray を返します。入力値が不正な場合は例外が発生します。

### 2.3 WebAssembly（ブラウザ）

1. WASM 用 ZIP を展開します。
2. 展開した `index.html` と `pkg/` のあるディレクトリで、Python の HTTP サーバーを起動します。

```bash
python -m http.server 8080 --bind 127.0.0.1
```

3. ブラウザで [http://127.0.0.1:8080/](http://127.0.0.1:8080/) を開きます。

等エントロピー流れ、ISA、一次元補間のデモが表示されます。数値計算はブラウザ内で実行され、HTTP サーバーはファイル配信のみを行います。`index.html` のダブルクリック（file://）ではモジュールの読み込みが失敗するため、HTTP(S) を使用してください。

JavaScript からも直接利用できます（同じディレクトリの HTML に記述する例）。

```html
<script type="module">
  import init, { pressure_ratio, isa, interp1d_batch } from "./pkg/aerolib_wasm.js";
  await init();

  console.log(pressure_ratio(0.8));
  console.log(isa(10000, undefined, undefined, 15));
  console.log(interp1d_batch([0.5, 1.5], [0, 1, 2], [0, 2, 1]));
</script>
```

### 2.4 Rust

Rust プロジェクトからコアを使う場合は、利用側の `Cargo.toml` に Git 依存を追加します。

```toml
[dependencies]
aerolib-core = { git = "https://github.com/purelife8/aerolib.git", tag = "v0.1.0" }
```

```rust
use aerolib_core::{atmosphere, isentropic};

fn main() -> aerolib_core::Result<()> {
    println!("{}", isentropic::pressure_ratio(0.8, 1.4)?);
    let state = atmosphere::isa_with_delta_t(
        10000.0,
        atmosphere::AltitudeType::Geopotential,
        15.0,
    )?;
    println!("{}", state.temperature);
    Ok(())
}
```

Rust コアの比熱比などの引数は明示的に指定します。

## 3. ソースからのビルド方法

### 3.1 共通準備

[Rust（rustup）](https://rustup.rs/) で stable ツールチェーンをインストールします。
Windows では MSVC ツールチェーンと Visual Studio C++ Build Tools、Linux ではネイティブリンカー等のビルド環境が必要です。

```bash
git clone --branch v0.1.0 https://github.com/purelife8/aerolib.git
cd aerolib
rustup update stable
```

以下、特に断りがない限りリポジトリルートから実行します。

### 3.2 Rust コア

```bash
cargo build --release -p aerolib-core
cargo test -p aerolib-core
cargo run -p aerolib-core --example pressure_ratio
```

### 3.3 Excel XLL

Windows x64 の PowerShell で実行します。

```powershell
rustup target add x86_64-pc-windows-msvc
cargo test -p aerolib-excel --target x86_64-pc-windows-msvc
cargo build --release -p aerolib-excel --lib --target x86_64-pc-windows-msvc
Copy-Item target/x86_64-pc-windows-msvc/release/aerolib_excel.dll target/x86_64-pc-windows-msvc/release/aerolib.xll
cargo run --release -p aerolib-excel --bin generate-intellisense --target x86_64-pc-windows-msvc -- target/x86_64-pc-windows-msvc/release/aerolib.IntelliSense.xml
```

生成物は `target/x86_64-pc-windows-msvc/release/` にある `aerolib.xll` と `aerolib.IntelliSense.xml` です。2.1 の手順で Excel に登録します。

XLL の関数説明と XML の生成に使うメタデータは `crates/excel/src/function_help.rs` に一元管理されています。XML の生成だけであれば Linux でも実行できます。

```bash
cargo run -p aerolib-excel --bin generate-intellisense -- aerolib.IntelliSense.xml
```

### 3.4 Python wheel

Python 3.10 以降が必要です（CI のビルド・テスト対象は CPython 3.14）。目的の Python 環境を有効化して実行します。

```bash
python -m pip install "maturin>=1.9,<2"
cd crates/python
maturin build --release --out dist
```

`crates/python/dist/` に出力された環境に合う wheel を pip でインストールします。
開発時は有効な venv / conda 環境内で `maturin develop --release` を実行することもできます。

動作確認：

```bash
python -c "import aerolib; print(aerolib.pressure_ratio(0.8))"
python tests/smoke.py
```

### 3.5 WASM

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
cd crates/wasm
wasm-pack build --target web --out-dir pkg
python -m http.server 8080 --bind 127.0.0.1
```

ブラウザ用配布物は `crates/wasm/index.html` と `crates/wasm/pkg/` です。Node.js 22 でスモークテストする場合は `crates/wasm/` で次を実行します。

```bash
wasm-pack build --target nodejs --out-dir pkg-node
node tests/smoke.cjs
```

## 4. リポジトリ構成

| ディレクトリ | 内容 |
| --- | --- |
| `crates/core/` | 純粋な Rust 数値計算コア、単体テスト・回帰テスト |
| `crates/excel/` | Windows x64 XLL、スピル、関数登録、IntelliSense XML 生成 |
| `crates/python/` | PyO3 / maturin による Python バインディング |
| `crates/wasm/` | wasm-bindgen による WASM バインディング、ブラウザデモ |
| `docs/` | 仕様書・変更履歴 |
| `.github/workflows/` | CI・リリース成果物のビルド |

## 5. テストとリリース

GitHub Actions では Rust のフォーマット・Clippy・回帰テスト、Windows x64 XLL の ABI テスト、XML の生成・検証、Python wheel のインストールとスモークテスト、WASM のビルドと Node.js テストを実施しています。Excel の実機でのアドイン登録・引数ヘルプ・スピルは手動確認します。

リリースを作成する際は、バージョンが一致した状態で main ブランチの GitHub Actions「Aerolib CI」を手動実行し、`release_tag` に対象バージョン（例：`v0.1.0`）を指定します。全ジョブが成功した場合のみ、検証済みの ZIP・wheel・チェックサムを GitHub Release として公開します。空欄での実行は通常の CI のみです。

詳細な計算式や API の利用条件は[仕様書](docs/initial-specification.md)を参照してください。初期版のため適用範囲や入力条件を確認して利用してください。

## 6. ライセンス

aerolib のソースコードは [MIT License](LICENSE) で提供します。
外部依存ライブラリにはそれぞれのライセンスが適用されます。
Excel-DNA IntelliSense は別プロジェクトであり、本リリースには同梱していません。
