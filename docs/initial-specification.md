# aerolib 初期仕様（v0.1.0）

- 状態: 確定（2026-12-30）
- 対象: Rust コア、Excel XLL、Python、WebAssembly（WASM）
- 目的: 航空宇宙・流体力学を中心とした科学技術計算を、同一の Rust 実装から各環境で利用する。
- 先行試作: [PR #1](https://github.com/purelife8/aerolib/pull/1) の等エントロピー全圧比（マージ済み）。Excel・ブラウザで動作確認済み。試作の機能は維持し、初期版の機能を段階的に追加する。

本書は v0.1.0 の公開 API・数値仕様を定義する確定版である。未実装の機能は本仕様に基づいて順次実装する。仕様変更は別途レビューで決定する。

## 1. スコープと共通方針

| モジュール | 初期版の機能 |
| --- | --- |
| isentropic | 等エントロピー流れの関係式、逆算、音速圧力係数 |
| atmosphere | 国際標準大気（ISA）、温度偏差（ISA + ΔT）、物性値、音速、単位レイノルズ数、気圧高度 |
| interpolation | 1 次元（最近傍・線形・自然三次スプライン・PCHIP・Akima・Makima）、2/3/N 次元直交格子の多重線形補間、Excel スピル |

実装は純粋な Rust コアと、薄い Excel / Python / WASM バインディングに分離する。計算式、定数、入力検証、補間アルゴリズムはコアに一元化し、環境によって計算式を変更しない。既存の workspace 構成と pressure_ratio の公開 API を維持する。

- 数値型は倍精度浮動小数点（Rust f64、Excel double、Python float / float64、JavaScript Number）。
- 基本単位は SI。圧力は絶対圧 Pa、温度 K、長さ m、密度 kg/m³。比、マッハ数、圧力係数、通常のレイノルズ数は無次元。高度のみ明示的な ft 入力・出力もサポートする。
- 比熱比の既定値は γ = 1.4、空気の比気体定数 R = 287.05287 J/(kg·K)。Rust の単一の定数定義を共有する。
- Rust コアは γ などを明示する。Excel・Python・WASM では省略可能な引数に既定値を適用する。0 を省略とみなさない。
- 入力および結果は有限値でなければならない。入力の範囲外を無断でクリップしたり、欠損値・NaN・∞ を黙って置換したりしない。
- 公開計算は非破壊・決定的とし、I/O を含めない。最適化されたバッチ処理や補間係数の事前計算を可能にする。
- 公開 API はドキュメントに用途、引数、単位、範囲、エラー、例を記載する。
- 初期版の対象外: 衝撃波、非等エントロピー流れ、実在気体、変比熱、実気象・非標準大気の鉛直分布モデル、多次元高次補間、非構造点群補間、近似・回帰、単精度・任意精度、GPU。

## 2. 等エントロピー流れ（isentropic）

### 2.1 定義

熱量的完全気体（γ, R が一定）、断熱可逆流れを仮定する。添字 0 はよどみ状態、* は音速状態（M = 1）、∞ は主流状態。局所と主流でよどみ圧が等しい場合に圧力係数の関係式を利用できる。

$$
F(M)=1+\frac{\gamma-1}{2}M^2
$$

### 2.2 基本関数

表の関数名は Rust / Python / WASM の共通概念名とする。Excel 名は原則 AEROLIB. を付けた大文字（既存 pressure_ratio の登録名は互換のため維持）。γ 引数は表中で gamma と表記する。

| 関数・引数（γ は省略時 1.4） | 戻り値 | 定義 |
| --- | --- | --- |
| pressure_ratio(mach, gamma) | p₀/p | $F^{\gamma/(\gamma-1)}$ |
| temperature_ratio(mach, gamma) | T₀/T | $F$ |
| density_ratio(mach, gamma) | ρ₀/ρ | $F^{1/(\gamma-1)}$ |
| area_ratio(mach, gamma) | A/A* | $\frac{1}{M}[\frac{2}{\gamma+1}F]^{(\gamma+1)/(2(\gamma-1))}$ |
| dynamic_pressure_ratio(mach, gamma) | q/p | $\frac{\gamma}{2}M^2$ |
| mass_flow_parameter(mach, gamma) | 無次元流量 | $\frac{\dot m\sqrt{RT_0}}{A p_0}=\sqrt{\gamma}M F^{-(\gamma+1)/(2(\gamma-1))}$ |
| speed_of_sound(temperature, gamma, gas_constant) | a [m/s] | $\sqrt{\gamma RT}$ |
| dynamic_pressure(pressure, mach, gamma) | q [Pa] | $p\gamma M^2/2$ |
| total_pressure(pressure, mach, gamma) | p₀ [Pa] | $p(p_0/p)$ |
| static_pressure(total_pressure, mach, gamma) | p [Pa] | $p_0/(p_0/p)$ |
| total_temperature(temperature, mach, gamma) | T₀ [K] | $TF$ |
| static_temperature(total_temperature, mach, gamma) | T [K] | $T_0/F$ |

speed_of_sound の gas_constant 省略値は空気の R とする。dynamic_pressure の q は動圧であり、圧縮性流れのよどみ圧と静圧の差 p₀−p ではない。

### 2.3 マッハ数の逆算

| 関数 | 入力 |
| --- | --- |
| mach_from_pressure_ratio(ratio, gamma) | p₀/p ≥ 1 |
| mach_from_temperature_ratio(ratio, gamma) | T₀/T ≥ 1 |
| mach_from_density_ratio(ratio, gamma) | ρ₀/ρ ≥ 1 |
| mach_from_dynamic_pressure_ratio(ratio, gamma) | q/p ≥ 0 |
| mach_from_area_ratio(ratio, branch, gamma) | A/A* ≥ 1、branch = "subsonic" / "supersonic"（必須） |

圧力比からの逆算は次式とする。

$$
M=\sqrt{\frac{2}{\gamma-1}\left[(p_0/p)^{(\gamma-1)/\gamma}-1\right]}
$$

温度比、密度比、動圧比は対応する解析式を使用する。面積比のみ数値的に解く。A/A* = 1 は両分枝とも M = 1 を返し、A/A* > 1 の場合は指定分枝の開区間（亜音速 0 < M < 1、超音速 M > 1）で解く。log(M) 等による区間を保証した求根、相対面積比残差 1e-10 以下、最大 256 回を基準として、解が表現できない場合や収束しない場合は明示的にエラーとする。

### 2.4 圧力係数と音速圧力係数（追加要求）

一般の圧力係数：

$$
C_p=\frac{p-p_\infty}{q_\infty}
=\frac{2}{\gamma M_\infty^2}
\left[\left(\frac{F(M_\infty)}{F(M_\mathrm{local})}\right)^{\gamma/(\gamma-1)}-1\right]
$$

局所が音速の場合の臨界圧力係数（critical pressure coefficient）：

$$
C_p^*=\frac{2}{\gamma M_\infty^2}
\left[\left(\frac{1+\frac{\gamma-1}{2}M_\infty^2}{\frac{\gamma+1}{2}}\right)^{\gamma/(\gamma-1)}-1\right]
$$

| 関数 | 説明 |
| --- | --- |
| pressure_coefficient(mach_inf, mach_local, gamma) | Cₚ |
| critical_pressure_coefficient(mach_inf, gamma) | Cₚ*（局所 M = 1） |

- M∞ > 0、Mlocal ≥ 0。M∞ = 0 の圧力係数は定義できない。
- Cₚ* は主流マッハ数を指定したとき、局所が M = 1 に達するための圧力係数。主流 M = 1 なら Cₚ* = 0。
- 衝撃波等によって主流と局所の全圧が異なる場合には適用しない。
- Cₚ* と通常の Cₚ を比較して局所音速到達の目安に使えるが、本関数のみで実際の衝撃波・バフェットを予測するものではない。

γ = 1.4 の回帰テスト例：

| M∞ | Cₚ* |
| ---: | ---: |
| 0.60 | -1.294343590455 |
| 0.70 | -0.779065964560 |
| 0.80 | -0.434640479155 |
| 0.90 | -0.187857791837 |
| 1.00 | 0 |

### 2.5 入力制約と数値精度

- γ > 1。一般の M ≥ 0。area_ratio は M > 0。p、p₀、T、T₀、R は正。
- M = 0 では各よどみ比が 1、動圧比と無次元流量は 0。
- 逆算では 1 に近い比を正確に扱うため log1p / expm1 相当を活用する。圧力係数は微小な圧力差での桁落ちを抑える。
- 計算可能な一般的な工学範囲の値を対象に、解析解と相対誤差 1e-12 または絶対誤差 1e-12 を目安とする。面積比の逆算は 2.3 の条件を適用する。巨大・極小入力で非有限値になる場合は数値エラーとする。

## 3. 国際標準大気（atmosphere）

### 3.1 基準と高度

ISO 2533:1975 の標準大気（乾燥空気、一様組成領域）を基準にする。初期版はジオポテンシャル高度 H = −2,000 ～ 80,000 m（両端含む）の範囲とする。気圧高度基準の温度偏差は 3.6 のとおり対応する。追加の高度範囲、気象観測・非標準大気の鉛直分布モデルは対象外。

幾何高度 h とジオポテンシャル高度 H を区別する。既定入力は H。高度種別は altitude_type = "geopotential" / "geometric" とする。unit = "m"（既定）/ "ft"。1 ft = 0.3048 m。幾何高度を受ける場合、H に換算後に範囲を検証する。

$$
H=\frac{r_e h}{r_e+h},\qquad h=\frac{r_e H}{r_e-H}
$$

基準地球半径 rₑ = 6,356,766 m。変換関数は両方向で同じ単位を入出力し、特異点や非有限値を拒否する。

| 基準値 | 値 |
| --- | ---: |
| H = 0 の温度 T₀ | 288.15 K |
| H = 0 の圧力 p₀ | 101325 Pa |
| 標準重力 g₀ | 9.80665 m/s² |
| 比気体定数 R | 287.05287 J/(kg·K) |
| 比熱比 γ（ISA 固定） | 1.4 |

### 3.2 温度プロファイル

| H の区間 [km] | 温度勾配 L [K/km] |
| --- | ---: |
| −2 ～ 11 | −6.5 |
| 11 ～ 20 | 0 |
| 20 ～ 32 | +1.0 |
| 32 ～ 47 | +2.8 |
| 47 ～ 51 | 0 |
| 51 ～ 71 | −2.8 |
| 71 ～ 80 | −2.0 |

計算時は勾配を K/m に換算する。H = 0 の基準状態から各層境界の値を順次算出し、丸めた表の値を境界として再使用しない。

層の基準 Hᵦ, Tᵦ, pᵦ を用いて、

$$
T=T_b+L(H-H_b)
$$

$$
p=\begin{cases}
p_b(T/T_b)^{-g_0/(RL)} & L\ne0\\
p_b\exp[-g_0(H-H_b)/(RT_b)] & L=0
\end{cases}
$$

$$
\rho=\frac{p}{RT},\qquad a=\sqrt{\gamma RT}
$$

動粘度、粘性係数、熱伝導率は ISO 2533 の近似式に従う。

$$
\mu=\frac{1.458\times10^{-6}T^{3/2}}{T+110.4},\qquad
\nu=\frac{\mu}{\rho}
$$

$$
\lambda=\frac{2.648151\times10^{-3}T^{3/2}}{T+245.4\,10^{-12/T}}
$$

### 3.3 音速基準の単位レイノルズ数（追加要求）

$$
Re^*=\frac{\rho a}{\mu}=\frac{a}{\nu}\quad[\mathrm{m^{-1}}]
$$

本ライブラリでは Re* を音速 M = 1 における単位レイノルズ数（1 m あたり）として定義する。代表長さ 1 m、速度が音速の通常のレイノルズ数と数値が等しい。任意のマッハ数 M と代表長さ ℓ [m] に対して、

$$
Re_\ell=Re^*M\ell
$$

Reℓ は無次元。ここでの * は同じ気圧高度での大気物性（温度偏差指定時は 3.6 による補正済み物性）を用いる音速基準を表す。よどみ状態から等エントロピー変化させた限界状態の物性で計算するものではない。

### 3.4 関数

以下の高度関数は Excel・Python・WASM で共通の後置引数 (unit = "m", altitude_type = "geopotential", delta_t = 0.0) を持つ。delta_t [K] は 3.6 に従う。既存の引数順・関数名・戻り値を維持し、末尾の delta_t を省略した場合は従来の ISA と同じ結果になる。ただし Rust コアの高度は m で明示し、既存関数と別に末尾に delta_t を取る *_with_delta_t 関数を提供する。

| 関数（共通後置引数を省略） | 戻り値 | 単位 |
| --- | --- | --- |
| isa(altitude) | 全物性を返す状態 | 下記 |
| isa_temperature(altitude) | T | K |
| isa_pressure(altitude) | p | Pa |
| isa_density(altitude) | ρ | kg/m³ |
| isa_speed_of_sound(altitude) | a | m/s |
| isa_dynamic_viscosity(altitude) | μ | Pa·s |
| isa_kinematic_viscosity(altitude) | ν | m²/s |
| isa_thermal_conductivity(altitude) | λ | W/(m·K) |
| isa_sonic_unit_reynolds_number(altitude) | Re* | 1/m |
| isa_reynolds_number(altitude, mach, length = 1.0) | Reℓ | 無次元 |

length は常に m、mach ≥ 0、length > 0。高度 unit = "ft" の場合でも変わらない。

isa_pressure_altitude(pressure, unit = "m") は ISA 圧力に対応するジオポテンシャル高度を返す。圧力は Pa で、3.1 の高度範囲に対応する圧力のみ受理する。層を特定して解析式で逆算する。気圧高度の定義と幾何高度変換は温度偏差に依存しないため、これらの関数には delta_t を追加しない。

geometric_to_geopotential(altitude, unit = "m") と geopotential_to_geometric(altitude, unit = "m") は高度換算。換算単体は ISA の物性計算範囲を要求しないが、定義域内かつ有限値とする。

isa の状態は Rust struct / Python 属性付きオブジェクト / WASM オブジェクトで提供し、Excel では横方向にスピルする。フィールド名と固定順序：

1. temperature
2. pressure
3. density
4. speed_of_sound
5. dynamic_viscosity
6. kinematic_viscosity
7. thermal_conductivity
8. sonic_unit_reynolds_number

### 3.5 検証値

以下は本書の定数・式から計算した回帰テスト候補（ジオポテンシャル高度 m）。表示用に丸めているため、この表の桁数を超える精度の参照値には使わない。

| H [m] | T [K] | p [Pa] | ρ [kg/m³] | a [m/s] | Re* [1/m] |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 288.15 | 101325.000 | 1.22500002 | 340.293988 | 23296341.566 |
| 5000 | 255.65 | 54019.888 | 0.73611555 | 320.529394 | 14491990.650 |
| 10000 | 223.15 | 26436.243 | 0.41270615 | 299.463165 | 8481886.142 |
| 11000 | 216.65 | 22632.040 | 0.36391765 | 295.069494 | 7553461.462 |
| 20000 | 216.65 | 5474.877 | 0.08803468 | 295.069494 | 1827244.714 |

ISO 2533 の代表表との照合、全物性の層境界における連続性、全高度での圧力・密度の正値、圧力からの高度の往復計算（絶対誤差 1e-6 m を目安）、m/ft と高度定義の換算をテストする。境界のわずか外側はエラーとし、外挿しない。

### 3.6 ISA 温度偏差（ISA + ΔT）

飛行性能計算や解析条件の設定を目的として、**気圧高度基準**で ISA 温度からの偏差 delta_t = ΔT [K] を指定できるようにする。温度差は K と °C で同じ数値であり、絶対温度ではない。

1. 3.1 と 3.2 に従い、入力高度を基準 ISA のジオポテンシャル高度 H に換算して標準温度 T_ISA(H) と圧力 p_ISA(H) を求める。
2. 温度のみを補正し、その気圧高度における圧力は変更しない。

$$
T=T_{\mathrm{ISA}}(H)+\Delta T,\qquad p=p_{\mathrm{ISA}}(H)
$$

3. 補正済みの T と p から 3.2・3.3 の式で ρ、a、μ、ν、λ、Re*、Reℓ を再計算する。比熱比・比気体定数は ISA と同じ固定値とする。

- delta_t は有限の符号付きスカラー値であり、既定値は 0 K。高度が ft でも温度偏差の単位は K のままとする。高度・Mach の配列入力では一つの delta_t を全クエリに適用する。
- T_ISA + ΔT > 0 K、全物性値が有限かつ正であることを要求する。非有限の偏差または非正の補正温度は DomainError、物性計算が非有限または非正になる場合は NumericalError とする。Excel ではいずれも #NUM!。非数値や複数セルの delta_t は #VALUE!。高度の範囲制約は変更しない。
- geometric 入力も従来と同じ幾何高度からジオポテンシャル高度への変換を行い、ISA 上の対応する基準圧力を使う。温度偏差による実高度と気圧高度の差を求める機能ではない。
- 鉛直方向に温度偏差を積分して静水圧平衡を再計算する非標準大気モデル・実気象の再現は対象外。極端な偏差での完全気体・物性近似の物理的妥当性を保証するものではない。

H = 10,000 m での回帰例（表示値）：

| 物理量 | ISA − 15 K | ISA | ISA + 15 K |
| --- | ---: | ---: | ---: |
| T [K] | 208.15 | 223.15 | 238.15 |
| p [Pa] | 26436.243 | 26436.243 | 26436.243 |
| ρ [kg/m³] | 0.44244717 | 0.41270615 | 0.38671164 |
| a [m/s] | 289.223230 | 299.463165 | 309.364344 |
| μ [Pa·s] | 1.37449935e-5 | 1.45710858e-5 | 1.53733430e-5 |
| ν [m²/s] | 3.10658412e-5 | 3.53061996e-5 | 3.97540213e-5 |
| λ [W/(m·K)] | 0.01879845 | 0.02006389 | 0.02131172 |
| Re* [1/m] | 9310008.011 | 8481886.142 | 7781963.529 |

## 4. 補間（interpolation）

### 4.1 一次元

基本 API は interp1d(x_query, x_data, y_data, method = "linear", extrapolation = "error") とする。

| method | アルゴリズム | 最小データ点数 |
| --- | --- | ---: |
| nearest | 最近傍 | 1 |
| linear | 区分線形 | 2 |
| cubic | 自然三次スプライン（両端の二階微分 = 0） | 2 |
| pchip | 単調性保持の区分三次 Hermite（PCHIP） | 2 |
| akima | 秋間補間（Akima 区分三次 Hermite） | 5 |
| makima | 修正秋間補間（Modified Akima） | 5 |

- x_data / y_data は同長の一次元数値列。昇順・降順のどちらも受理し、降順の場合は内部でデータを対応させて反転する。不等間隔を許容する。
- 重複した x、非単調な x、欠損、非有限値、データ長の不一致、点数不足はエラー。無条件の自動ソートはしない。
- x がデータ点に一致する場合、その点の y を返す。nearest で距離が等しい場合は小さい x 側を選ぶ。
- cubic の二点入力と pchip の二点入力は線形となる。cubic は not-a-knot ではなく natural を採用する（将来、境界条件を追加できる）。
- 補間データを繰り返し使用する Rust の Interpolator1D と Python の対応クラスを用意し、作成時に軸検証・区間係数を計算する。単発 API は同じアルゴリズムを用いる。WASM は単発・一括評価を初期対象とする。
- x_query は単一値または配列。結果は入力点の順序を保持する。

### 4.2 秋間補間（追加要求）

隣り合うデータ点の区間勾配 mᵢ = (yᵢ₊₁−yᵢ)/(xᵢ₊₁−xᵢ) から、節点での一次導関数 dᵢ を局所的に求める。

$$
d_i=\frac{w_1 m_{i-1}+w_2 m_i}{w_1+w_2}
$$

Akima:

$$
w_1=|m_{i+1}-m_i|,\quad w_2=|m_{i-1}-m_{i-2}|
$$

Makima（修正 Akima）:

$$
w_1=|m_{i+1}-m_i|+\tfrac12|m_{i+1}+m_i|
$$

$$
w_2=|m_{i-1}-m_{i-2}|+\tfrac12|m_{i-1}+m_{i-2}|
$$

端点で必要な範囲外の区間勾配は隣接する 2 勾配から線形に外挿して定義する。w₁+w₂ = 0 なら (mᵢ₋₁+mᵢ)/2 を採用する。各区間は節点の値と一次導関数を使用した三次 Hermite 多項式で評価する。

Akima / Makima は C¹ 連続であるが、入力データの単調性や凸包内を一般に保証するものではない。単調性の保持を優先する用途では pchip を選ぶ。数値検証では SciPy の Akima1DInterpolator を参照し、退化ケースの重みゼロ処理等は本書の規約を優先する。

### 4.3 範囲外

extrapolation は次の列挙値を取る。

| 値 | ふるまい |
| --- | --- |
| error（既定） | 範囲外をエラーにする |
| clamp | 座標を最も近い範囲端点に制限して評価する |
| linear | 1D 線形は端点区間の勾配、三次系は端点の一次導関数による線形外挿。多次元では各軸の端のセルをそのまま用いる多重線形外挿。nearest との組合せは非対応 |

外挿を明示しない限り、範囲外に値を返さない。境界上は範囲内。nearest + linear は引数エラーとする。

### 4.4 多次元直交格子

初期版では各軸が独立した単調な座標列を持つ直交格子のみ扱う（格子間隔は任意、各軸 2 点以上）。2 次元は双線形、3 次元は三重線形、N 次元は多重線形。高次補間や散乱点群は対象外。

| API | 構成 |
| --- | --- |
| interp2d(x, y, x_data, y_data, values, extrapolation = "error") | values の形状 (ny, nx) |
| interp3d(x, y, z, x_data, y_data, z_data, values, extrapolation = "error") | values の形状 (nz, ny, nx) |
| interpn(points, axes, values, extrapolation = "error") | points は単一 N 次元点または Q×N の点列。axes は N 軸の列。値の形状は (nN, ..., n2, n1) |

配列のレイアウトは軸 1（x）が最速に変化する row-major。これは Excel の行 y・列 x の表とそのまま対応する。Python / Rust / WASM でも同じ添字規約に統一する。Python の NumPy 配列を用いる場合も axes=(x,y,z) なら shape=(nz,ny,nx)。

2D では、セル左下の添字を (i,j)、正規化座標を t=(x−xᵢ)/(xᵢ₊₁−xᵢ), u=(y−yⱼ)/(yⱼ₊₁−yⱼ) として、

$$
f(x,y)=(1-t)(1-u)v_{j,i}+t(1-u)v_{j,i+1}+(1-t)u v_{j+1,i}+tu v_{j+1,i+1}
$$

N 次元へは各軸の重みの積を使って一般化する。次元 1～16 を初期対応とし、点数の積・ストライド・頂点数は整数オーバーフローを検証する。全軸の昇順／降順に応じて values の対応する軸も反転する。軸データと values の組合せが不正な場合はクエリを評価する前にエラーにする。

## 5. 各言語インターフェース

### 5.1 Rust

- モジュール名前空間: isentropic, atmosphere, interpolation。
- スカラー関数は Result<f64, AeroError> 等を返す。ISA の全状態は Result<AtmosphereState, AeroError>。
- enum 等で高度種別、亜／超音速分枝、補間方式、外挿モードを表現する。
- データ列にはスライスを使用し、必要に応じて補間器に所有させる。バッチ評価で係数を再計算しない。
- 公開関数から不正入力による panic が発生しないようにする。
- 既存の圧力比サンプルの API と互換性を保つ。実装時に型・関数パスを確定する。
- ISA の既存 Rust コア API は保持する。例：isa(altitude, kind) と isa_with_delta_t(altitude, kind, delta_t)。単一物性関数とレイノルズ数も同様に *_with_delta_t を用意する。

### 5.2 Excel XLL

Windows x64、動的配列対応 Excel（Microsoft 365 / Excel 2021 以降を初期検証対象）。XLL で数値配列を返し、動的配列対応 Excel により結果をスピルさせる。従来の Excel での配列数式互換は初期保証の対象外。

既存公開名は維持し、新規関数名は AEROLIB. を先頭とする方針（XLL 登録時に動作確認）。例：

~~~excel
=AEROLIB.CRITICAL_PRESSURE_COEFFICIENT(A2)
=AEROLIB.CRITICAL_PRESSURE_COEFFICIENT(A2:A11,1.4)
=AEROLIB.ISA_SONIC_UNIT_REYNOLDS_NUMBER(A2)
=AEROLIB.ISA_SONIC_UNIT_REYNOLDS_NUMBER(A2:A11,"ft")
=AEROLIB.ISA(A2)
=AEROLIB.ISA(10000,,,15)
=AEROLIB.ISA_SONIC_UNIT_REYNOLDS_NUMBER(A2:A11,,,15)
=AEROLIB.ISA_REYNOLDS_NUMBER(10000,0.8,2,,,15)
=AEROLIB.INTERP1D(E2:E101,$A$2:$A$11,$B$2:$B$11,"akima")
=AEROLIB.INTERP1D(E2#,$A$2:$A$11,$B$2:$B$11,"makima","clamp")
~~~

#### 関数・引数ヘルプ（追加要求）

- 全公開 Excel 関数について、関数の概要と全引数の説明（単位、定義域、既定値、選択可能な値、必要に応じて配列形状）を登録し、Excel 標準の「関数の引数」ダイアログで確認できるようにする。引数名は従来どおり英語、説明は日本語とする。
- 同じメタデータから Excel-DNA IntelliSense の外部 XML 形式（名前空間 `http://schemas.excel-dna.net/intellisense/1.0`）を生成する。XML は UTF-8 とし、引数の順序を維持し、省略可能引数を角括弧で表示する。
- `aerolib.IntelliSense.xml` を `aerolib.xll` と同じフォルダに同梱する。Windows x64 用 Excel-DNA IntelliSense は別途インストールする任意のアドインとし、計算および標準ダイアログは IntelliSense がなくても動作する。
- 関数名、引数順・型、既定値、スピル仕様を変更しない。登録情報の整合性と XML の生成・構文を CI で確認し、Excel の実際のヘルプ表示は手動検証する。

#### スピルと配列の規約（追加要求）

- 1D 補間では x_query の形状をそのまま出力に保持する（1 値→1 値、列→列、行→行、矩形→同じ矩形）。x_data, y_data は行または列ベクトルを受け付け、対応は先頭からの順序で定める。
- 等エントロピー関数と ISA の単一物性関数も、数値クエリ引数の配列入力を受理する。補助オプション（方式、分枝、高度種別、単位、gamma、gas_constant、length、delta_t）は初期版では単一値。複数の座標／状態クエリ引数は以下のブロードキャスト規則を適用する。
- ブロードキャスト: 行数・列数それぞれについて全入力が同じ数か 1 の場合、共通の最大サイズへ拡張する。スカラーは 1×1。同形は要素ごと、行と列の組合せは直積、互換性のない形状は #VALUE!。
- 2D 補間の例: =AEROLIB.INTERP2D(F1:J1,E2:E6,B1:D1,A2:A4,B2:D4) は 5×5 にスピルする（F1:J1 が x、E2:E6 が y）。
- 3D 補間でも x/y/z を同様にブロードキャストする。Excel values は (nz×ny) 行、nx 列の表で渡す。z 層を順番に縦に結合し、各層では行 y・列 x とする。
- N 次元 Excel API: AEROLIB.INTERPN(query_points, grid_axes, axis_lengths, values, extrapolation)。query_points は Q×N（各行が 1 点）、grid_axes は各列が 1 軸の矩形表、axis_lengths は N 要素、values は軸 1 最速のフラットな行または列ベクトル。grid_axes の各列は指定された点数分のみを使用し、残りは空白のパディングとする。出力は Q×1。
- ISA 全物性のスピル: スカラー高度入力は 1×8、行または列の N 高度は N×8（入力順）。矩形の高度入力は拒否する。列順は 3.4 の固定順。
- x_query にエラーセル・非数値・範囲外がある場合、構造全体ではなくその要素に対応したエラーを返す。ISA 全物性では該当行の 8 セルにエラーを返す。軸・値データやオプションの不正では関数全体をエラーとする。
- 空白セルは数値 0 として扱わない。明示的な省略可能オプションの空欄は省略扱い。N 次元軸の指定パディング以外のデータ欠損はエラー。
- スピル先が埋まっている場合は Excel 標準の #SPILL!（日本語表示 #スピル!）に従う。自前で既存セルを上書きしない。

XLL 側の配列返却、メモリ解放、引数省略とエラー変換を個別テストする。配列の登録・返却は既存 crate での実現性を検証し、不足時は Excel C API の型・ライフタイム管理をバインディングに実装する。

### 5.3 Python

- インポート名は aerolib。例: aerolib.critical_pressure_coefficient(0.8)、aerolib.isa(10000).sonic_unit_reynolds_number。
- PyO3/maturin による既存バインディングを拡張する。ユーザー-facing API はキーワード引数、省略可能な引数をサポートする。
- スカラー関数は float、ISA 全状態は属性付きオブジェクトを返す。補間とスカラー値計算は list / tuple / NumPy ndarray を受理し、配列入力は float64 ndarray を返す（NumPy は Python 側の依存、Rust コアには不要）。1D 補間はクエリの形状を保持する。2D/3D は NumPy 形状ブロードキャスト、N 次元は Q×N の点列で形状 (Q,)。
- ISA 全状態のバッチは 1D 高度列に対して (N,8) ndarray とし、物性列の順序は Excel と共通。
- 温度偏差の例: aerolib.isa(10000, delta_t=15.0)、aerolib.isa_sonic_unit_reynolds_number([0, 10000], delta_t=-15.0)。
- データ全体を一度検証し、バッチ結果の途中でエラーが生じる場合は該当箇所を含む例外を返す。スカラー入力に対する float と、配列入力に対する ndarray を区別する。
- NumPy 型・配列の所有と連続性をバインディングで適切に処理する。Python 関数呼び出しごとの形式変換による大きなオーバーヘッドを抑える。

### 5.4 WASM / JavaScript

- wasm-bindgen による既存のブラウザ用バインディングを拡張する。
- 既存の pressure_ratio と同様に公開し、オプションは undefined または省略により既定値を使う。初期版の例: critical_pressure_coefficient(0.8)、isa_sonic_unit_reynolds_number(0)。
- ISA 全状態は JS オブジェクト。バッチは順序を保持した Float64Array とし、ISA 全状態のバッチは N×8 を row-major にフラット化する。
- 温度偏差の例: isa(10000, undefined, undefined, 15)、isa_batch([0, 10000], "m", "geopotential", 15)。Web デモにも温度偏差入力欄を追加する。
- 1D 補間は数値の Array / Float64Array としてクエリ列・データ列を受け取る。2D/3D/N 次元の格子データは本書の x 最速のレイアウトを使い、軸長と値の総数を検証する。座標クエリの一括評価は点列（各点 N 要素をフラット化）を受け付ける。
- スカラー値とバッチ値で返り型が異なる場合は明示的に単発 / _batch のエントリポイントを設ける。配列中の値のエラーは添字を含む例外を返す。
- Web デモでは等エントロピー、ISA、補間の 3 モジュールを利用可能にする。WASM は HTTP(S) 経由でロードし、ローカル例は python -m http.server 8080 --bind 127.0.0.1 を案内する（試作で 8080 の動作確認済み）。file:// の直接読み込みを動作対象にしない。

## 6. エラーの扱い

Rust のエラーを各バインディングで対応する例外・Excel エラーに変換する。

| 原因 | Rust のエラー種別 | Excel | Python / WASM |
| --- | --- | --- | --- |
| 引数型・形状・オプションが不正 | InvalidArgument | #VALUE! | ValueError または TypeError / TypeError または RangeError |
| データ点数不足、軸の非単調・重複、値の形状不一致 | InvalidData | #VALUE! | ValueError / RangeError |
| 物理的定義域外、非有限値、オーバーフロー | DomainError / NumericalError | #NUM! | ValueError または OverflowError / RangeError |
| 範囲外クエリ（ISA、外挿なしの補間等） | OutOfRange | #N/A | ValueError / RangeError |
| 数値解法の非収束 | NonConvergence | #NUM! | RuntimeError / Error |

データ型の変換はバインディング境界で行い、物理・数値検証はコアで行う。Excel ではクエリの個別エラーと構造全体のエラーを区別する（5.2）。Python / WASM の一括評価では失敗したクエリを示す例外として報告する。

## 7. テスト・完了条件

- Rust: unit / integration テスト、cargo fmt --check、cargo clippy、cargo test。物理式・補間を各バインディング向けに重複実装しない。
- 等エントロピー: 圧力比 M=0.8, γ=1.4 で 1.52434000956（先行試作と一致）、音速臨界圧力係数の表、M=0/1、γ の変更、比→M の往復、面積比の両分枝、無効入力と数値エラー。
- ISA: 3.5 の検証項目に加え、Re* = a/ν、Reℓ = Re* Mℓ の一致、粘性・熱伝導率の既知値の照合、幾何高度とジオポテンシャル高度の区別、範囲外、3.6 の正負の温度偏差・ゼロ偏差の互換性・圧力不変性・非有限値や非正の補正温度・配列形状を検証する。
- 補間: 節点一致、定数・一次関数再現、(bi/tri/N)-linear の解析関数による検証、非等間隔、昇順／降順、連続性（cubic は C²、pchip/akima/makima は C¹）、PCHIP の単調性、Akima の定数／直線／極値／端点／重みゼロ。SciPy と独立比較し、本書との差は記録する。
- Excel: スカラー、縦横スピル、矩形クエリ、行×列直積、#VALUE!、#NUM!、#N/A、既存セルがスピルを妨げる場合、スピル範囲演算子 #、ISA 全状態列順、既定値、XLL メモリ管理。ABI テストに加え、関数・引数ヘルプの登録と XML 生成を検証し、標準ダイアログおよび IntelliSense 表示は実際の Windows Excel で手動確認する。
- Python: wheel をインストールした環境でスカラー・配列・例外・型・形状・既定値を pytest 等で検証する。
- WASM: ブラウザの HTTP(S) デモ、スカラー・Float64Array・エラー・既定値、JS からの呼び出し。
- 各環境で代表値が一致することを共通テストデータで確認する。通常値のクロス環境比較は相対誤差 1e-12 / 絶対誤差 1e-12 を目安とし、アルゴリズムごとの許容誤差を設定する。桁丸めされた表示値を過剰な精度で比較しない。
- CI のビルド、テストおよび各配布形式のスモークテストが通っていること。Excel の GUI 手動確認結果は CI 成功と区別して記録する。

## 8. 実装・配布計画

初期版 v0.1.0 を段階的に開発する。各段階で Rust コアのテストと各バインディングの利用例を同時に更新する。

1. 初期仕様の確定、試作 PR #1 のマージ（完了）。
2. 共通定数、エラー型、バインディングの構造とテスト基盤。
3. 等エントロピー関係式（音速圧力係数を含む）。
4. ISA（音速基準の単位レイノルズ数、温度偏差を含む）。
5. 一次元補間（Akima / Makima を含む）、多次元補間、Excel スピル。
6. 全環境の統合検証、API リファレンス、利用例。
7. GitHub Actions による release 用成果物の作成・検証（Windows x64 XLL と IntelliSense XML、Python wheel、WASM web パッケージ、Rust crate）。公開先（PyPI / crates.io / npm など）、ライセンス、GitHub Pages の公開運用は別途確定する。

初期版の確定事項:

- ISA: ジオポテンシャル高度を既定、範囲 −2～80 km とする。温度偏差は気圧高度基準で補正し、既定値は 0 K。
- 補間: cubic = 自然三次スプライン、Akima / Makima とも 5 点以上、範囲外は error を既定とする。
- 多次元: x が最速の値格納順とし、16 次元までの多重線形補間に対応する。
- Excel: AEROLIB. 接頭辞（既存互換は維持）、単一物性のスピルと ISA 全状態の固定列順を採用し、近年の動的配列対応 Excel を対象とする。
- Python の配列戻り値は NumPy ndarray、WASM のバッチは Float64Array とする。

## 9. 参考資料

- [NASA Glenn — Isentropic Flow Equations](https://www.grc.nasa.gov/WWW/K-12/airplane/isentrop.html)
- [NASA Glenn — Mass Flow Rate Equations](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/mass-flow-rate-equations/)
- [ISO 2533:1975 — Standard Atmosphere](https://www.iso.org/standard/7472.html)
- [NASA Glenn — Similarity Parameters](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/similarity-parameters/)
- H. Akima, “A New Method of Interpolation and Smooth Curve Fitting Based on Local Procedures”, 1970, [DOI: 10.1145/321607.321609](https://doi.org/10.1145/321607.321609)
- [SciPy — Akima1DInterpolator](https://docs.scipy.org/doc/scipy/reference/generated/scipy.interpolate.Akima1DInterpolator.html)
- [SciPy — RegularGridInterpolator](https://docs.scipy.org/doc/scipy/reference/generated/scipy.interpolate.RegularGridInterpolator.html)
- [Microsoft — スピル範囲演算子](https://support.microsoft.com/ja-jp/excel/spilled-range-operator)
