//! Shared scalar dispatch and options for foreign-language adapters.

use crate::atmosphere::{self as isa, AltitudeType, AltitudeUnit};
use crate::isentropic::{self as iso, MachBranch};
use crate::{AeroError, Result, AIR_GAS_CONSTANT, DEFAULT_GAMMA};

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub gamma: f64,
    pub gas_constant: f64,
    pub branch: Option<MachBranch>,
    pub altitude_type: AltitudeType,
    pub unit: AltitudeUnit,
    pub length: f64,
    pub delta_t: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            gamma: DEFAULT_GAMMA,
            gas_constant: AIR_GAS_CONSTANT,
            branch: None,
            altitude_type: AltitudeType::Geopotential,
            unit: AltitudeUnit::Metres,
            length: 1.0,
            delta_t: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Scalar {
    PressureRatio,
    TemperatureRatio,
    DensityRatio,
    AreaRatio,
    DynamicPressureRatio,
    MassFlowParameter,
    SpeedOfSound,
    DynamicPressure,
    TotalPressure,
    StaticPressure,
    TotalTemperature,
    StaticTemperature,
    MachFromPressureRatio,
    MachFromTemperatureRatio,
    MachFromDensityRatio,
    MachFromDynamicPressureRatio,
    MachFromAreaRatio,
    PressureCoefficient,
    CriticalPressureCoefficient,
    IsaTemperature,
    IsaPressure,
    IsaDensity,
    IsaSpeedOfSound,
    IsaDynamicViscosity,
    IsaKinematicViscosity,
    IsaThermalConductivity,
    IsaSonicUnitReynoldsNumber,
    IsaReynoldsNumber,
    IsaPressureAltitude,
    GeometricToGeopotential,
    GeopotentialToGeometric,
}

impl Scalar {
    pub fn arity(self) -> usize {
        match self {
            Self::DynamicPressure
            | Self::TotalPressure
            | Self::StaticPressure
            | Self::TotalTemperature
            | Self::StaticTemperature
            | Self::PressureCoefficient
            | Self::IsaReynoldsNumber => 2,
            _ => 1,
        }
    }

    pub fn evaluate(self, query: &[f64], options: Options) -> Result<f64> {
        if query.len() != self.arity() {
            return Err(AeroError::InvalidArgument(
                "wrong number of query arguments",
            ));
        }
        let x = query[0];
        let y = query.get(1).copied().unwrap_or_default();
        let g = options.gamma;
        let h = options.unit.to_metres(x);
        let kind = options.altitude_type;
        let delta_t = options.delta_t;
        match self {
            Self::PressureRatio => Ok(iso::pressure_ratio(x, g)?),
            Self::TemperatureRatio => iso::temperature_ratio(x, g),
            Self::DensityRatio => iso::density_ratio(x, g),
            Self::AreaRatio => iso::area_ratio(x, g),
            Self::DynamicPressureRatio => iso::dynamic_pressure_ratio(x, g),
            Self::MassFlowParameter => iso::mass_flow_parameter(x, g),
            Self::SpeedOfSound => iso::speed_of_sound(x, g, options.gas_constant),
            Self::DynamicPressure => iso::dynamic_pressure(x, y, g),
            Self::TotalPressure => iso::total_pressure(x, y, g),
            Self::StaticPressure => iso::static_pressure(x, y, g),
            Self::TotalTemperature => iso::total_temperature(x, y, g),
            Self::StaticTemperature => iso::static_temperature(x, y, g),
            Self::MachFromPressureRatio => iso::mach_from_pressure_ratio(x, g),
            Self::MachFromTemperatureRatio => iso::mach_from_temperature_ratio(x, g),
            Self::MachFromDensityRatio => iso::mach_from_density_ratio(x, g),
            Self::MachFromDynamicPressureRatio => iso::mach_from_dynamic_pressure_ratio(x, g),
            Self::MachFromAreaRatio => iso::mach_from_area_ratio(
                x,
                options
                    .branch
                    .ok_or(AeroError::InvalidArgument("Mach branch is required"))?,
                g,
            ),
            Self::PressureCoefficient => iso::pressure_coefficient(x, y, g),
            Self::CriticalPressureCoefficient => iso::critical_pressure_coefficient(x, g),
            Self::IsaTemperature => isa::isa_temperature_with_delta_t(h, kind, delta_t),
            Self::IsaPressure => isa::isa_pressure_with_delta_t(h, kind, delta_t),
            Self::IsaDensity => isa::isa_density_with_delta_t(h, kind, delta_t),
            Self::IsaSpeedOfSound => isa::isa_speed_of_sound_with_delta_t(h, kind, delta_t),
            Self::IsaDynamicViscosity => isa::isa_dynamic_viscosity_with_delta_t(h, kind, delta_t),
            Self::IsaKinematicViscosity => {
                isa::isa_kinematic_viscosity_with_delta_t(h, kind, delta_t)
            }
            Self::IsaThermalConductivity => {
                isa::isa_thermal_conductivity_with_delta_t(h, kind, delta_t)
            }
            Self::IsaSonicUnitReynoldsNumber => {
                isa::isa_sonic_unit_reynolds_number_with_delta_t(h, kind, delta_t)
            }
            Self::IsaReynoldsNumber => {
                isa::isa_reynolds_number_with_delta_t(h, y, options.length, kind, delta_t)
            }
            Self::IsaPressureAltitude => crate::finite(
                options
                    .unit
                    .convert_from_metres(isa::isa_pressure_altitude(x)?),
            ),
            Self::GeometricToGeopotential => crate::finite(
                options
                    .unit
                    .convert_from_metres(isa::geometric_to_geopotential(h)?),
            ),
            Self::GeopotentialToGeometric => crate::finite(
                options
                    .unit
                    .convert_from_metres(isa::geopotential_to_geometric(h)?),
            ),
        }
    }
}

impl std::str::FromStr for Scalar {
    type Err = AeroError;

    fn from_str(name: &str) -> Result<Self> {
        Ok(match name {
            "pressure_ratio" => Self::PressureRatio,
            "temperature_ratio" => Self::TemperatureRatio,
            "density_ratio" => Self::DensityRatio,
            "area_ratio" => Self::AreaRatio,
            "dynamic_pressure_ratio" => Self::DynamicPressureRatio,
            "mass_flow_parameter" => Self::MassFlowParameter,
            "speed_of_sound" => Self::SpeedOfSound,
            "dynamic_pressure" => Self::DynamicPressure,
            "total_pressure" => Self::TotalPressure,
            "static_pressure" => Self::StaticPressure,
            "total_temperature" => Self::TotalTemperature,
            "static_temperature" => Self::StaticTemperature,
            "mach_from_pressure_ratio" => Self::MachFromPressureRatio,
            "mach_from_temperature_ratio" => Self::MachFromTemperatureRatio,
            "mach_from_density_ratio" => Self::MachFromDensityRatio,
            "mach_from_dynamic_pressure_ratio" => Self::MachFromDynamicPressureRatio,
            "mach_from_area_ratio" => Self::MachFromAreaRatio,
            "pressure_coefficient" => Self::PressureCoefficient,
            "critical_pressure_coefficient" => Self::CriticalPressureCoefficient,
            "isa_temperature" => Self::IsaTemperature,
            "isa_pressure" => Self::IsaPressure,
            "isa_density" => Self::IsaDensity,
            "isa_speed_of_sound" => Self::IsaSpeedOfSound,
            "isa_dynamic_viscosity" => Self::IsaDynamicViscosity,
            "isa_kinematic_viscosity" => Self::IsaKinematicViscosity,
            "isa_thermal_conductivity" => Self::IsaThermalConductivity,
            "isa_sonic_unit_reynolds_number" => Self::IsaSonicUnitReynoldsNumber,
            "isa_reynolds_number" => Self::IsaReynoldsNumber,
            "isa_pressure_altitude" => Self::IsaPressureAltitude,
            "geometric_to_geopotential" => Self::GeometricToGeopotential,
            "geopotential_to_geometric" => Self::GeopotentialToGeometric,
            _ => return Err(AeroError::InvalidArgument("unknown scalar function")),
        })
    }
}
