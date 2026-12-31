//! One source of truth for Excel registration and the IntelliSense XML.
//! No Excel or Windows dependency: the XML generator also runs on Linux.

use std::collections::HashSet;

#[derive(Clone, Copy)]
pub(crate) struct ArgumentHelp {
    pub name: &'static str,
    pub description: &'static str,
    pub optional: bool,
}

const fn required(name: &'static str, description: &'static str) -> ArgumentHelp {
    ArgumentHelp {
        name,
        description,
        optional: false,
    }
}

const fn optional(name: &'static str, description: &'static str) -> ArgumentHelp {
    ArgumentHelp {
        name,
        description,
        optional: true,
    }
}

pub(crate) struct FunctionHelp {
    pub symbol: &'static str,
    pub types: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub arguments: &'static [ArgumentHelp],
}

impl FunctionHelp {
    pub fn argument_names(&self) -> String {
        self.arguments
            .iter()
            .map(|arg| arg.name)
            .collect::<Vec<_>>()
            .join(", ")
    }

    pub fn argument_help(&self) -> Vec<&'static str> {
        let mut help: Vec<_> = self.arguments.iter().map(|arg| arg.description).collect();
        // Work around truncation of the final argument description in Excel.
        // https://learn.microsoft.com/office/client-developer/excel/known-issues-in-excel-xll-development
        help.push("");
        help
    }
}

const MACH: ArgumentHelp = required("mach", "マッハ数 M（無次元、0 以上）。数値またはセル範囲。");
const GAMMA: ArgumentHelp = optional("gamma", "比熱比 γ（無次元、1 より大）。省略時 1.4。");
const MACH_INF: ArgumentHelp = required("mach_inf", "主流マッハ数 M∞（無次元、正値）。");
const PRESSURE: ArgumentHelp = required("pressure", "絶対静圧 p [Pa]（正値）。");
const TEMPERATURE: ArgumentHelp = required("temperature", "絶対静温 T [K]（正値）。");
const ALTITUDE: ArgumentHelp = required(
    "altitude",
    "高度（unit と altitude_type に従う）。換算後のジオポテンシャル高度は -2000 ～ 80000 m。",
);
const UNIT: ArgumentHelp = optional(
    "unit",
    "高度の単位 m または ft。省略時 m。大気物性は SI 単位。",
);
const ALTITUDE_TYPE: ArgumentHelp = optional(
    "altitude_type",
    "高度の種類 geopotential（ジオポテンシャル高度）または geometric（幾何高度）。省略時 geopotential。",
);
const DELTA_T: ArgumentHelp = optional(
    "delta_t",
    "ISA からの温度偏差 [K]。省略時 0。標準圧力は不変、補正後の絶対温度は正値。配列では全点共通。",
);
const X: ArgumentHelp = required("x", "補間する x 座標。数値またはセル範囲。");
const Y: ArgumentHelp = required("y", "補間する y 座標。数値またはセル範囲。");
const Z: ArgumentHelp = required("z", "補間する z 座標。数値またはセル範囲。");
const X_DATA: ArgumentHelp = required(
    "x_data",
    "x 軸の節点座標。厳密な昇順または降順の行・列ベクトル。",
);
const Y_DATA: ArgumentHelp = required(
    "y_data",
    "y 軸の節点座標（2 点以上、厳密な昇順または降順の行・列ベクトル）。",
);
const Z_DATA: ArgumentHelp = required(
    "z_data",
    "z 軸の節点座標（2 点以上、厳密な昇順または降順の行・列ベクトル）。",
);
const EXTRAPOLATION: ArgumentHelp = optional(
    "extrapolation",
    "範囲外の処理 error（既定、#N/A）、clamp（端点に制限）、linear（外挿）。nearest と linear の併用不可。",
);

// Keep the existing native symbol and Q-type ABI explicit. Argument names
// and descriptions are shared with the XML, rather than duplicated.
macro_rules! function {
    ($symbol:ident, $types:literal, $name:literal, $description:literal, [$($arg:expr),+ $(,)?]) => {
        FunctionHelp {
            symbol: stringify!($symbol),
            types: $types,
            name: concat!("AEROLIB.", $name),
            description: $description,
            arguments: &[$($arg),+],
        }
    };
}

pub(crate) const REGISTRATIONS: &[FunctionHelp] = &[
    function!(
        xl_pressure_ratio,
        "QQQ$",
        "PRESSURE_RATIO",
        "等エントロピー流れの全圧／静圧比 p₀/p（無次元）。",
        [MACH, GAMMA]
    ),
    function!(
        xl_temperature_ratio,
        "QQQ$",
        "TEMPERATURE_RATIO",
        "等エントロピー流れの全温／静温比 T₀/T（無次元）。",
        [MACH, GAMMA]
    ),
    function!(
        xl_density_ratio,
        "QQQ$",
        "DENSITY_RATIO",
        "等エントロピー流れの全状態密度／静密度比 ρ₀/ρ（無次元）。",
        [MACH, GAMMA]
    ),
    function!(
        xl_area_ratio,
        "QQQ$",
        "AREA_RATIO",
        "等エントロピー流れの断面積／音速断面積比 A/A*（無次元）。",
        [required("mach", "マッハ数 M（無次元、正値）。"), GAMMA]
    ),
    function!(
        xl_dynamic_pressure_ratio,
        "QQQ$",
        "DYNAMIC_PRESSURE_RATIO",
        "動圧／静圧比 q/p（無次元）。q = γpM²/2。",
        [MACH, GAMMA]
    ),
    function!(
        xl_mass_flow_parameter,
        "QQQ$",
        "MASS_FLOW_PARAMETER",
        "無次元流量パラメータ。質量流量 × √(RT₀) / (A p₀)。",
        [MACH, GAMMA]
    ),
    function!(
        xl_mach_from_pressure_ratio,
        "QQQ$",
        "MACH_FROM_PRESSURE_RATIO",
        "全圧／静圧比からマッハ数を逆算する。",
        [required("ratio", "全圧／静圧比 p₀/p（1 以上）。"), GAMMA]
    ),
    function!(
        xl_mach_from_temperature_ratio,
        "QQQ$",
        "MACH_FROM_TEMPERATURE_RATIO",
        "全温／静温比からマッハ数を逆算する。",
        [required("ratio", "全温／静温比 T₀/T（1 以上）。"), GAMMA]
    ),
    function!(
        xl_mach_from_density_ratio,
        "QQQ$",
        "MACH_FROM_DENSITY_RATIO",
        "全状態密度／静密度比からマッハ数を逆算する。",
        [required("ratio", "全状態密度／静密度比 ρ₀/ρ（1 以上）。"), GAMMA]
    ),
    function!(
        xl_mach_from_dynamic_pressure_ratio,
        "QQQ$",
        "MACH_FROM_DYNAMIC_PRESSURE_RATIO",
        "動圧／静圧比からマッハ数を逆算する。",
        [required("ratio", "動圧／静圧比 q/p（0 以上）。"), GAMMA]
    ),
    function!(
        xl_critical_pressure_coefficient,
        "QQQ$",
        "CRITICAL_PRESSURE_COEFFICIENT",
        "局所が音速（M = 1）に達する臨界圧力係数 Cp*（無次元、主流と局所の全圧が等しい場合）。",
        [MACH_INF, GAMMA]
    ),
    function!(
        xl_dynamic_pressure,
        "QQQQ$",
        "DYNAMIC_PRESSURE",
        "動圧 q [Pa]。全圧と静圧の差ではなく γpM²/2。",
        [PRESSURE, MACH, GAMMA]
    ),
    function!(
        xl_total_pressure,
        "QQQQ$",
        "TOTAL_PRESSURE",
        "静圧とマッハ数から等エントロピー全圧 p₀ [Pa] を求める。",
        [PRESSURE, MACH, GAMMA]
    ),
    function!(
        xl_static_pressure,
        "QQQQ$",
        "STATIC_PRESSURE",
        "全圧とマッハ数から等エントロピー静圧 p [Pa] を求める。",
        [required("total_pressure", "絶対全圧 p₀ [Pa]（正値）。"), MACH, GAMMA]
    ),
    function!(
        xl_total_temperature,
        "QQQQ$",
        "TOTAL_TEMPERATURE",
        "静温とマッハ数から全温 T₀ [K] を求める。",
        [TEMPERATURE, MACH, GAMMA]
    ),
    function!(
        xl_static_temperature,
        "QQQQ$",
        "STATIC_TEMPERATURE",
        "全温とマッハ数から静温 T [K] を求める。",
        [required("total_temperature", "絶対全温 T₀ [K]（正値）。"), MACH, GAMMA]
    ),
    function!(
        xl_pressure_coefficient,
        "QQQQ$",
        "PRESSURE_COEFFICIENT",
        "主流と局所の全圧が等しいときの圧力係数 Cp（無次元）。",
        [MACH_INF, required("mach_local", "局所マッハ数（無次元、0 以上）。"), GAMMA]
    ),
    function!(
        xl_isa_temperature,
        "QQQQQ$",
        "ISA_TEMPERATURE",
        "国際標準大気（ISA + ΔT）の絶対温度 T [K]。",
        [ALTITUDE, UNIT, ALTITUDE_TYPE, DELTA_T]
    ),
    function!(
        xl_isa_pressure,
        "QQQQQ$",
        "ISA_PRESSURE",
        "指定高度の ISA 絶対静圧 p [Pa]。温度偏差を指定しても圧力は不変。",
        [ALTITUDE, UNIT, ALTITUDE_TYPE, DELTA_T]
    ),
    function!(
        xl_isa_density,
        "QQQQQ$",
        "ISA_DENSITY",
        "ISA + ΔT の空気密度 ρ [kg/m³]。",
        [ALTITUDE, UNIT, ALTITUDE_TYPE, DELTA_T]
    ),
    function!(
        xl_isa_speed_of_sound,
        "QQQQQ$",
        "ISA_SPEED_OF_SOUND",
        "ISA + ΔT の音速 a [m/s]。",
        [ALTITUDE, UNIT, ALTITUDE_TYPE, DELTA_T]
    ),
    function!(
        xl_isa_dynamic_viscosity,
        "QQQQQ$",
        "ISA_DYNAMIC_VISCOSITY",
        "ISA + ΔT の粘性係数 μ [Pa·s]。",
        [ALTITUDE, UNIT, ALTITUDE_TYPE, DELTA_T]
    ),
    function!(
        xl_isa_kinematic_viscosity,
        "QQQQQ$",
        "ISA_KINEMATIC_VISCOSITY",
        "ISA + ΔT の動粘性係数 ν [m²/s]。",
        [ALTITUDE, UNIT, ALTITUDE_TYPE, DELTA_T]
    ),
    function!(
        xl_isa_thermal_conductivity,
        "QQQQQ$",
        "ISA_THERMAL_CONDUCTIVITY",
        "ISA + ΔT の熱伝導率 λ [W/(m·K)]。",
        [ALTITUDE, UNIT, ALTITUDE_TYPE, DELTA_T]
    ),
    function!(
        xl_isa_sonic_unit_reynolds_number,
        "QQQQQ$",
        "ISA_SONIC_UNIT_REYNOLDS_NUMBER",
        "ISA + ΔT の音速基準単位レイノルズ数 Re* = a/ν [1/m]。",
        [ALTITUDE, UNIT, ALTITUDE_TYPE, DELTA_T]
    ),
    function!(
        xl_isa_pressure_altitude,
        "QQQ$",
        "ISA_PRESSURE_ALTITUDE",
        "絶対静圧に対応する ISA 気圧高度（ジオポテンシャル高度）。",
        [required("pressure", "絶対静圧 [Pa]。ISA の高度 -2000 ～ 80000 m に対応する範囲。"), UNIT]
    ),
    function!(
        xl_geometric_to_geopotential,
        "QQQ$",
        "GEOMETRIC_TO_GEOPOTENTIAL",
        "幾何高度をジオポテンシャル高度に換算する。入出力は同じ単位。",
        [required("altitude", "幾何高度 h。ISA の物性計算範囲に制限されない。"), UNIT]
    ),
    function!(
        xl_geopotential_to_geometric,
        "QQQ$",
        "GEOPOTENTIAL_TO_GEOMETRIC",
        "ジオポテンシャル高度を幾何高度に換算する。入出力は同じ単位。",
        [required("altitude", "ジオポテンシャル高度 H。ISA の物性計算範囲に制限されない。"), UNIT]
    ),
    function!(
        xl_speed_of_sound,
        "QQQQ$",
        "SPEED_OF_SOUND",
        "熱量的完全気体の音速 a = √(γRT) [m/s]。",
        [TEMPERATURE, GAMMA, optional("gas_constant", "比気体定数 R [J/(kg·K)]（正値）。省略時 287.05287。")]
    ),
    function!(
        xl_mach_from_area_ratio,
        "QQQQ$",
        "MACH_FROM_AREA_RATIO",
        "面積比から亜音速側または超音速側のマッハ数を逆算する。",
        [required("ratio", "面積比 A/A*（1 以上）。"), required("branch", "必須。subsonic（亜音速側）または supersonic（超音速側）。"), GAMMA]
    ),
    function!(
        xl_isa_reynolds_number,
        "QQQQQQQ$",
        "ISA_REYNOLDS_NUMBER",
        "ISA + ΔT の代表長さに基づくレイノルズ数 Re = Re* × M × length（無次元）。",
        [ALTITUDE, MACH, optional("length", "代表長さ [m]（正値）。高度の unit に関係なく m。省略時 1。"), UNIT, ALTITUDE_TYPE, DELTA_T]
    ),
    function!(
        xl_isa,
        "QQQQQ$",
        "ISA",
        "ISA + ΔT の全物性を8列にスピル：温度 K、圧力 Pa、密度 kg/m³、音速 m/s、粘性 Pa·s、動粘性 m²/s、熱伝導率 W/(m·K)、Re* 1/m。",
        [ALTITUDE, UNIT, ALTITUDE_TYPE, DELTA_T]
    ),
    function!(
        xl_interp1d,
        "QQQQQQ$",
        "INTERP1D",
        "一次元補間。x_query と同じ形状の結果を返す。",
        [required("x_query", "補間点の x 座標。数値または任意形状のセル範囲。"), X_DATA, required("y_data", "各 x_data に対応する値の行・列ベクトル（同じ長さ）。"), optional("method", "nearest（1点以上）、linear（既定）、cubic（自然三次）、pchip（各2点以上）、akima、makima（各5点以上）。"), EXTRAPOLATION]
    ),
    function!(
        xl_interp2d,
        "QQQQQQQ$",
        "INTERP2D",
        "二次元直交格子の双線形補間。x、y の行・列をブロードキャスト。",
        [X, Y, required("x_data", "x 軸の節点座標（2 点以上、厳密な昇順または降順の行・列ベクトル）。"), Y_DATA, required("values", "ny 行 × nx 列の格子値。行が y、列が x。"), EXTRAPOLATION]
    ),
    function!(
        xl_interp3d,
        "QQQQQQQQQ$",
        "INTERP3D",
        "三次元直交格子の三重線形補間。x、y、z の行・列をブロードキャスト。",
        [X, Y, Z, required("x_data", "x 軸の節点座標（2 点以上、厳密な昇順または降順の行・列ベクトル）。"), Y_DATA, Z_DATA, required("values", "nz×ny 行、nx 列の格子値。z 層を縦に並べ、各層は行 y・列 x。"), EXTRAPOLATION]
    ),
    function!(
        xl_interpn,
        "QQQQQQ$",
        "INTERPN",
        "N 次元（1～16）の直交格子の多重線形補間。点ごとに1列で返す。",
        [required("query_points", "Q 行 × N 列のクエリ点（各行が1点、各列が1軸）。"), required("grid_axes", "各列が1軸の座標表。厳密な昇順または降順で、短い軸の余分なセルは空白。"), required("axis_lengths", "各軸の点数（2 以上の整数）を N 要素の行・列ベクトルで指定。"), required("values", "軸1（x）が最速に変化するフラットな行・列ベクトル。長さは全軸の点数の積。"), EXTRAPOLATION]
    ),
];

// Reject inconsistent or unusable metadata before registering or generating.
pub(crate) fn validate_registrations() -> Result<(), String> {
    let mut symbols = HashSet::new();
    let mut names = HashSet::new();
    let valid_help = |value: &str| {
        !value.trim().is_empty()
            && value.encode_utf16().count() <= 255
            && !value.chars().any(char::is_control)
    };
    for info in REGISTRATIONS {
        if !symbols.insert(info.symbol)
            || !names.insert(info.name)
            || !info.name.starts_with("AEROLIB.")
            || info.types != format!("{}$", "Q".repeat(1 + info.arguments.len()))
            || !valid_help(info.description)
            || !valid_help(&info.argument_names())
        {
            return Err(format!("Invalid Excel function metadata: {}", info.name));
        }
        let helps = info.argument_help();
        let mut arg_names = HashSet::new();
        let mut optional_seen = false;
        for (arg, help) in info.arguments.iter().zip(helps) {
            if !arg_names.insert(arg.name)
                || !valid_help(arg.name)
                || !valid_help(help)
                || (optional_seen && !arg.optional)
            {
                return Err(format!(
                    "Invalid Excel argument: {}.{}",
                    info.name, arg.name
                ));
            }
            optional_seen |= arg.optional;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_registrations_have_valid_help() {
        validate_registrations().unwrap();
        assert_eq!(REGISTRATIONS.len(), 36);
        let isa = REGISTRATIONS
            .iter()
            .find(|f| f.name == "AEROLIB.ISA")
            .unwrap();
        assert_eq!(
            isa.argument_names(),
            "altitude, unit, altitude_type, delta_t"
        );
        assert_eq!(
            isa.arguments.iter().map(|a| a.optional).collect::<Vec<_>>(),
            [false, true, true, true]
        );
        assert_eq!(isa.argument_help().last(), Some(&""));
    }
}
