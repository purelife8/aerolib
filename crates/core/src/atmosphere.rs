//! ISO 2533 standard atmosphere, geopotential altitude -2 to 80 km.

use crate::{finite, positive, AeroError, Result, AIR_GAS_CONSTANT, DEFAULT_GAMMA};

pub const EARTH_RADIUS: f64 = 6_356_766.0;
pub const MIN_ALTITUDE: f64 = -2000.0;
pub const MAX_ALTITUDE: f64 = 80_000.0;
pub const STANDARD_GRAVITY: f64 = 9.80665;
pub const SEA_LEVEL_TEMPERATURE: f64 = 288.15;
pub const SEA_LEVEL_PRESSURE: f64 = 101_325.0;

const BOUNDS: [f64; 8] = [
    0.0, 11_000.0, 20_000.0, 32_000.0, 47_000.0, 51_000.0, 71_000.0, 80_000.0,
];
const LAPSE: [f64; 7] = [-0.0065, 0.0, 0.001, 0.0028, 0.0, -0.0028, -0.002];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AltitudeType {
    Geopotential,
    Geometric,
}

impl std::str::FromStr for AltitudeType {
    type Err = AeroError;
    fn from_str(value: &str) -> Result<Self> {
        match value {
            "geopotential" => Ok(Self::Geopotential),
            "geometric" => Ok(Self::Geometric),
            _ => Err(AeroError::InvalidArgument("unknown altitude type")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AltitudeUnit {
    Metres,
    Feet,
}

impl std::str::FromStr for AltitudeUnit {
    type Err = AeroError;
    fn from_str(value: &str) -> Result<Self> {
        match value {
            "m" => Ok(Self::Metres),
            "ft" => Ok(Self::Feet),
            _ => Err(AeroError::InvalidArgument("altitude unit must be m or ft")),
        }
    }
}

impl AltitudeUnit {
    pub fn to_metres(self, value: f64) -> f64 {
        match self {
            Self::Metres => value,
            Self::Feet => value * 0.3048,
        }
    }

    pub fn convert_from_metres(self, value: f64) -> f64 {
        match self {
            Self::Metres => value,
            Self::Feet => value / 0.3048,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AtmosphereState {
    pub temperature: f64,
    pub pressure: f64,
    pub density: f64,
    pub speed_of_sound: f64,
    pub dynamic_viscosity: f64,
    pub kinematic_viscosity: f64,
    pub thermal_conductivity: f64,
    pub sonic_unit_reynolds_number: f64,
}

impl AtmosphereState {
    /// Fixed column order used by every adapter.
    pub fn as_array(self) -> [f64; 8] {
        [
            self.temperature,
            self.pressure,
            self.density,
            self.speed_of_sound,
            self.dynamic_viscosity,
            self.kinematic_viscosity,
            self.thermal_conductivity,
            self.sonic_unit_reynolds_number,
        ]
    }
}

pub fn geometric_to_geopotential(altitude: f64) -> Result<f64> {
    if !altitude.is_finite() || altitude <= -EARTH_RADIUS {
        return Err(AeroError::DomainError("invalid geometric altitude"));
    }
    finite(EARTH_RADIUS * (altitude / (EARTH_RADIUS + altitude)))
}

pub fn geopotential_to_geometric(altitude: f64) -> Result<f64> {
    if !altitude.is_finite() || altitude >= EARTH_RADIUS {
        return Err(AeroError::DomainError("invalid geopotential altitude"));
    }
    finite(EARTH_RADIUS * (altitude / (EARTH_RADIUS - altitude)))
}

fn layer(t: f64, p: f64, dh: f64, lapse: f64) -> (f64, f64) {
    let temperature = t + lapse * dh;
    let log_ratio = if lapse == 0.0 {
        -STANDARD_GRAVITY * dh / (AIR_GAS_CONSTANT * t)
    } else {
        -STANDARD_GRAVITY / (AIR_GAS_CONSTANT * lapse) * (lapse * dh / t).ln_1p()
    };
    (temperature, p * log_ratio.exp())
}

fn geopotential(altitude: f64, kind: AltitudeType) -> Result<f64> {
    if !altitude.is_finite() {
        return Err(AeroError::DomainError("altitude must be finite"));
    }
    let h = match kind {
        AltitudeType::Geopotential => altitude,
        AltitudeType::Geometric => geometric_to_geopotential(altitude)?,
    };
    if !(MIN_ALTITUDE..=MAX_ALTITUDE).contains(&h) {
        return Err(AeroError::OutOfRange("ISA altitude outside -2000..80000 m"));
    }
    Ok(h)
}

pub fn isa(altitude: f64, kind: AltitudeType) -> Result<AtmosphereState> {
    isa_with_delta_t(altitude, kind, 0.0)
}

/// Validate a scalar temperature offset in kelvins, including for empty batches.
pub fn validate_delta_t(delta_t: f64) -> Result<()> {
    if !delta_t.is_finite() {
        return Err(AeroError::DomainError("delta_t must be finite"));
    }
    Ok(())
}

/// ISA state at the reference pressure altitude, with a temperature offset in K.
/// Pressure remains the ISA pressure, including for geometric altitude input.
pub fn isa_with_delta_t(
    altitude: f64,
    kind: AltitudeType,
    delta_t: f64,
) -> Result<AtmosphereState> {
    validate_delta_t(delta_t)?;
    let h = geopotential(altitude, kind)?;
    let mut t = SEA_LEVEL_TEMPERATURE;
    let mut p = SEA_LEVEL_PRESSURE;
    for (i, &lapse) in LAPSE.iter().enumerate() {
        let end = h.min(BOUNDS[i + 1]);
        (t, p) = layer(t, p, end - BOUNDS[i], lapse);
        if h <= BOUNDS[i + 1] {
            break;
        }
    }
    // Apply the offset after computing the standard temperature and pressure.
    t += delta_t;
    positive(t, "ISA temperature plus delta_t must be positive and finite")?;
    let density = p / (AIR_GAS_CONSTANT * t);
    let speed_of_sound = (DEFAULT_GAMMA * AIR_GAS_CONSTANT * t).sqrt();
    let dynamic_viscosity = 1.458e-6 * t.powf(1.5) / (t + 110.4);
    let kinematic_viscosity = dynamic_viscosity / density;
    let thermal_conductivity = 2.648151e-3 * t.powf(1.5) / (t + 245.4 * 10.0_f64.powf(-12.0 / t));
    let state = AtmosphereState {
        temperature: t,
        pressure: p,
        density,
        speed_of_sound,
        dynamic_viscosity,
        kinematic_viscosity,
        thermal_conductivity,
        sonic_unit_reynolds_number: speed_of_sound / kinematic_viscosity,
    };
    if state.as_array().iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return Err(AeroError::NumericalError(
            "ISA properties must be finite and positive",
        ));
    }
    Ok(state)
}

macro_rules! property {
    ($function:ident, $with_delta_t:ident, $field:ident) => {
        pub fn $function(altitude: f64, kind: AltitudeType) -> Result<f64> {
            Ok(isa(altitude, kind)?.$field)
        }

        pub fn $with_delta_t(
            altitude: f64,
            kind: AltitudeType,
            delta_t: f64,
        ) -> Result<f64> {
            Ok(isa_with_delta_t(altitude, kind, delta_t)?.$field)
        }
    };
}
property!(isa_temperature, isa_temperature_with_delta_t, temperature);
property!(isa_pressure, isa_pressure_with_delta_t, pressure);
property!(isa_density, isa_density_with_delta_t, density);
property!(isa_speed_of_sound, isa_speed_of_sound_with_delta_t, speed_of_sound);
property!(
    isa_dynamic_viscosity,
    isa_dynamic_viscosity_with_delta_t,
    dynamic_viscosity
);
property!(
    isa_kinematic_viscosity,
    isa_kinematic_viscosity_with_delta_t,
    kinematic_viscosity
);
property!(
    isa_thermal_conductivity,
    isa_thermal_conductivity_with_delta_t,
    thermal_conductivity
);
property!(
    isa_sonic_unit_reynolds_number,
    isa_sonic_unit_reynolds_number_with_delta_t,
    sonic_unit_reynolds_number
);

pub fn isa_reynolds_number(
    altitude: f64,
    mach: f64,
    length: f64,
    kind: AltitudeType,
) -> Result<f64> {
    isa_reynolds_number_with_delta_t(altitude, mach, length, kind, 0.0)
}

pub fn isa_reynolds_number_with_delta_t(
    altitude: f64,
    mach: f64,
    length: f64,
    kind: AltitudeType,
    delta_t: f64,
) -> Result<f64> {
    positive(length, "length must be finite and positive")?;
    if !mach.is_finite() || mach < 0.0 {
        return Err(AeroError::DomainError(
            "Mach must be finite and non-negative",
        ));
    }
    finite(isa_sonic_unit_reynolds_number_with_delta_t(altitude, kind, delta_t)? * mach * length)
}

/// ISA pressure altitude, in geopotential metres.
pub fn isa_pressure_altitude(pressure: f64) -> Result<f64> {
    positive(pressure, "pressure must be finite and positive")?;
    let kind = AltitudeType::Geopotential;
    if pressure > isa_pressure(MIN_ALTITUDE, kind)? || pressure < isa_pressure(MAX_ALTITUDE, kind)?
    {
        return Err(AeroError::OutOfRange("pressure outside ISA altitude range"));
    }
    let mut t = SEA_LEVEL_TEMPERATURE;
    let mut p = SEA_LEVEL_PRESSURE;
    for (i, &lapse) in LAPSE.iter().enumerate() {
        let (next_t, next_p) = layer(t, p, BOUNDS[i + 1] - BOUNDS[i], lapse);
        if pressure >= next_p {
            let q = (pressure / p).ln();
            let dh = if lapse == 0.0 {
                -q * AIR_GAS_CONSTANT * t / STANDARD_GRAVITY
            } else {
                t / lapse * (-q * AIR_GAS_CONSTANT * lapse / STANDARD_GRAVITY).exp_m1()
            };
            // Account only for roundoff at the already-validated endpoints.
            return Ok((BOUNDS[i] + dh).clamp(MIN_ALTITUDE, MAX_ALTITUDE));
        }
        (t, p) = (next_t, next_p);
    }
    Ok(MAX_ALTITUDE)
}
