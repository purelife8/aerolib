use aerolib_core::atmosphere::{self as isa, AltitudeType};
use aerolib_core::interpolation::{self as interp, Extrapolation as E, Method as M};
use aerolib_core::isentropic::{self as iso, MachBranch};
use aerolib_core::AeroError;

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance * expected.abs().max(1.0),
        "actual {actual}, expected {expected}"
    );
}

#[test]
fn isentropic_reference_and_inverse() {
    for g in [1.2, 1.4, 1.67] {
        for m in [0.0, 0.1, 0.8, 1.0, 3.0, 10.0] {
            let p = iso::pressure_ratio(m, g).unwrap();
            let t = iso::temperature_ratio(m, g).unwrap();
            let r = iso::density_ratio(m, g).unwrap();
            let q = iso::dynamic_pressure_ratio(m, g).unwrap();
            close(iso::mach_from_pressure_ratio(p, g).unwrap(), m, 1e-12);
            close(iso::mach_from_temperature_ratio(t, g).unwrap(), m, 1e-12);
            close(iso::mach_from_density_ratio(r, g).unwrap(), m, 1e-12);
            close(
                iso::mach_from_dynamic_pressure_ratio(q, g).unwrap(),
                m,
                1e-12,
            );
            close(
                iso::static_pressure(iso::total_pressure(101325.0, m, g).unwrap(), m, g).unwrap(),
                101325.0,
                1e-12,
            );
            close(
                iso::static_temperature(iso::total_temperature(288.15, m, g).unwrap(), m, g)
                    .unwrap(),
                288.15,
                1e-12,
            );
            assert_eq!(
                iso::pressure_coefficient(m.max(0.1), m.max(0.1), g).unwrap(),
                0.0
            );
        }
    }
    for (m, cp) in [
        (0.6, -1.294343590455283),
        (0.8, -0.4346404791552307),
        (0.9, -0.187857791836841),
        (1.0, 0.0),
    ] {
        close(
            iso::critical_pressure_coefficient(m, 1.4).unwrap(),
            cp,
            1e-12,
        );
    }
    assert_eq!(iso::mass_flow_parameter(0.0, 1.4).unwrap(), 0.0);
    assert!(iso::area_ratio(0.0, 1.4).is_err());
    assert!(iso::critical_pressure_coefficient(0.0, 1.4).is_err());
    assert!(iso::mach_from_density_ratio(0.9, 1.4).is_err());
}

#[test]
fn area_branches() {
    for gamma in [1.2, 1.4, 1.67] {
        for (m, branch) in [
            (0.001, MachBranch::Subsonic),
            (0.5, MachBranch::Subsonic),
            (0.999, MachBranch::Subsonic),
            (1.0, MachBranch::Subsonic),
            (1.001, MachBranch::Supersonic),
            (2.0, MachBranch::Supersonic),
            (20.0, MachBranch::Supersonic),
        ] {
            let a = iso::area_ratio(m, gamma).unwrap();
            let actual = iso::mach_from_area_ratio(a, branch, gamma).unwrap();
            close(actual, m, 1e-10);
            close(iso::area_ratio(actual, gamma).unwrap(), a, 1e-10);
        }
    }
}

#[test]
fn atmosphere_values_and_roundtrip() {
    let k = AltitudeType::Geopotential;
    for (h, t, p, r, a, re) in [
        (
            0.0,
            288.15,
            101325.0,
            1.225000018124288,
            340.293988026089,
            23296341.566220794,
        ),
        (
            5000.0,
            255.65,
            54019.888188145786,
            0.736115547399152,
            320.5293944425378,
            14491990.650376381,
        ),
        (
            10000.0,
            223.15,
            26436.2425926916,
            0.41270615318756876,
            299.4631648745802,
            8481886.141938265,
        ),
        (
            20000.0,
            216.65,
            5474.877424281044,
            0.08803468478868634,
            295.0694935090715,
            1827244.7140386547,
        ),
    ] {
        let s = isa::isa(h, k).unwrap();
        for (actual, expected) in [
            (s.temperature, t),
            (s.pressure, p),
            (s.density, r),
            (s.speed_of_sound, a),
            (s.sonic_unit_reynolds_number, re),
        ] {
            close(actual, expected, 1e-12);
        }
        close(isa::isa_reynolds_number(h, 0.5, 2.0, k).unwrap(), re, 1e-12);
        close(
            s.sonic_unit_reynolds_number,
            s.speed_of_sound / s.kinematic_viscosity,
            1e-12,
        );
    }
    for h in [
        -2000.0, 0.0, 11000.0, 20000.0, 32000.0, 47000.0, 51000.0, 71000.0, 80000.0,
    ] {
        let s = isa::isa(h, k).unwrap();
        assert!((isa::isa_pressure_altitude(s.pressure).unwrap() - h).abs() < 1e-6);
        close(
            isa::geometric_to_geopotential(isa::geopotential_to_geometric(h).unwrap()).unwrap(),
            h,
            1e-12,
        );
        if h > -2000.0 && h < 80000.0 {
            let below = isa::isa(h - 1e-6, k).unwrap().as_array();
            let above = isa::isa(h + 1e-6, k).unwrap().as_array();
            for (v, w) in below.into_iter().zip(above) {
                close(v, w, 1e-8);
            }
        }
    }
    assert!(matches!(
        isa::isa(80000.1, k),
        Err(AeroError::OutOfRange(_))
    ));
}

#[test]
fn atmosphere_temperature_offset() {
    use aerolib_core::binding::{Options, Scalar};

    let k = AltitudeType::Geopotential;
    for h in [-2000.0, 0.0, 10000.0, 11000.0, 20000.0, 80000.0] {
        let standard = isa::isa(h, k).unwrap();
        assert_eq!(isa::isa_with_delta_t(h, k, 0.0).unwrap(), standard);
        for delta_t in [-15.0, 15.0] {
            let adjusted = isa::isa_with_delta_t(h, k, delta_t).unwrap();
            assert_eq!(adjusted.pressure, standard.pressure);
            assert_eq!(adjusted.temperature, standard.temperature + delta_t);
            close(
                isa::isa_pressure_altitude(adjusted.pressure).unwrap(),
                h,
                1e-10,
            );
            close(
                isa::isa_reynolds_number_with_delta_t(h, 0.8, 2.0, k, delta_t).unwrap(),
                adjusted.sonic_unit_reynolds_number * 1.6,
                1e-12,
            );
        }
    }

    let fields = [
        Scalar::IsaTemperature,
        Scalar::IsaPressure,
        Scalar::IsaDensity,
        Scalar::IsaSpeedOfSound,
        Scalar::IsaDynamicViscosity,
        Scalar::IsaKinematicViscosity,
        Scalar::IsaThermalConductivity,
        Scalar::IsaSonicUnitReynoldsNumber,
    ];
    for (delta_t, expected) in [
        (
            -15.0,
            [
                208.15,
                26436.2425926916,
                0.4424471683103818,
                289.22323012977364,
                1.3744993455570473e-5,
                3.10658411671158e-5,
                0.018798450972311472,
                9310008.010854242,
            ],
        ),
        (
            15.0,
            [
                238.15,
                26436.2425926916,
                0.386711644273802,
                309.3643440778203,
                1.5373342953839427e-5,
                3.9754021326946894e-5,
                0.021311722633482192,
                7781963.528507758,
            ],
        ),
    ] {
        let state = isa::isa_with_delta_t(10000.0, k, delta_t).unwrap();
        let options = Options {
            delta_t,
            ..Options::default()
        };
        for ((actual, expected), op) in state.as_array().into_iter().zip(expected).zip(fields) {
            close(actual / expected, 1.0, 1e-12);
            assert_eq!(op.evaluate(&[10000.0], options).unwrap(), actual);
        }
        close(
            state.sonic_unit_reynolds_number,
            state.speed_of_sound / state.kinematic_viscosity,
            1e-12,
        );
        let h = isa::geopotential_to_geometric(10000.0).unwrap();
        let geometric = isa::isa_with_delta_t(h, AltitudeType::Geometric, delta_t).unwrap();
        for (actual, expected) in geometric.as_array().into_iter().zip(state.as_array()) {
            close(actual / expected, 1.0, 1e-12);
        }
    }
    for delta_t in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -288.15, -300.0] {
        assert!(matches!(
            isa::isa_with_delta_t(0.0, k, delta_t),
            Err(AeroError::DomainError(_))
        ));
    }
    assert!(matches!(
        isa::isa_with_delta_t(0.0, k, f64::MAX),
        Err(AeroError::NumericalError(_))
    ));
    assert!(matches!(
        isa::isa_with_delta_t(80001.0, k, 15.0),
        Err(AeroError::OutOfRange(_))
    ));
}

#[test]
fn interpolation_knots_linear_and_extrapolation() {
    let x = [-2.0, 0.0, 1.0, 3.0, 7.0];
    let y = x.map(|v| 2.0 * v + 1.0);
    let xr = [-2.0, 0.0, 1.0, 3.0, 7.0]
        .into_iter()
        .rev()
        .collect::<Vec<_>>();
    let yr = xr.iter().map(|v| 2.0 * v + 1.0).collect::<Vec<_>>();
    for method in [M::Linear, M::Cubic, M::Pchip, M::Akima, M::Makima] {
        let f = interp::Interpolator1D::new(&x, &y, method, E::Linear).unwrap();
        for q in [-3.0, -2.0, -1.0, 0.0, 0.5, 3.0, 5.3, 8.0] {
            close(f.evaluate(q).unwrap(), 2.0 * q + 1.0, 1e-12);
            close(
                interp::interp1d(q, &xr, &yr, method, E::Linear).unwrap(),
                2.0 * q + 1.0,
                1e-12,
            );
        }
        for (&q, &value) in x.iter().zip(&y) {
            assert_eq!(f.evaluate(q).unwrap(), value);
        }
    }
    assert_eq!(
        interp::interp1d(0.5, &[0.0, 1.0], &[8.0, 9.0], M::Nearest, E::Error).unwrap(),
        8.0
    );
    assert_eq!(
        interp::interp1d(4.0, &[0.0], &[8.0], M::Nearest, E::Clamp).unwrap(),
        8.0
    );
    assert!(interp::Interpolator1D::new(&[0.0, 0.0], &[0.0, 1.0], M::Linear, E::Error).is_err());
    assert!(interp::Interpolator1D::new(&x[..4], &y[..4], M::Akima, E::Error).is_err());
    assert!(interp::interp1d(-3.0, &x, &y, M::Linear, E::Error).is_err());
    assert_eq!(
        interp::interp1d(-3.0, &x, &y, M::Linear, E::Clamp).unwrap(),
        y[0]
    );
}

#[test]
fn pchip_monotonicity_and_akima_degenerate() {
    let x = [0.0, 1.0, 2.0, 4.0, 6.0, 9.0];
    let y = [0.0, 1.0, 1.0, 1.2, 3.0, 4.0];
    let i = interp::Interpolator1D::new(&x, &y, M::Pchip, E::Error).unwrap();
    let mut prev = 0.0;
    for k in 0..=900 {
        let v = i.evaluate(k as f64 / 100.0).unwrap();
        assert!(v >= prev - 1e-12);
        prev = v;
    }
    for m in [M::Akima, M::Makima] {
        let f = interp::Interpolator1D::new(&x, &[7.0; 6], m, E::Error).unwrap();
        close(f.evaluate(2.5).unwrap(), 7.0, 1e-12);
    }
}

#[test]
fn multilinear_order_reversal_and_extrapolation() {
    let x = [0.0, 2.0, 5.0];
    let y = [2.0, 0.0];
    let z = [1.0, 4.0];
    let f = |x: f64, y: f64, z: f64| 2.0 * x + 3.0 * y + 4.0 * z + x * y * z;
    let mut values = Vec::new();
    for c in z {
        for b in y {
            for a in x {
                values.push(f(a, b, c));
            }
        }
    }
    let g = interp::GridInterpolator::new(&[&x, &y, &z], &values, E::Linear).unwrap();
    for p in [[1.0, 0.5, 2.0], [5.0, 2.0, 4.0], [-1.0, 4.0, 2.0]] {
        close(g.evaluate(&p).unwrap(), f(p[0], p[1], p[2]), 1e-12);
    }
    assert!(interp::GridInterpolator::new(&[&x, &y], &values, E::Error).is_err());
    let values = [0.0, 2.0, 5.0, 10.0, 12.0, 15.0];
    close(
        interp::interp2d(1.0, 0.5, &x, &[0.0, 2.0], &values, E::Error).unwrap(),
        3.5,
        1e-12,
    );
}

#[test]
fn scipy_reference_nonuniform() {
    // Independent SciPy reference: CubicSpline(bc_type="natural"),
    // PchipInterpolator, Akima1DInterpolator(method=...).
    let x = [0.0, 0.7, 1.4, 2.9, 3.5, 5.2, 6.0];
    let y = [0.0, 2.0, 1.0, 5.0, 4.0, 8.0, 3.0];
    let q = [0.2, 1.0, 2.0, 3.0, 4.0, 5.8];
    let cases = [
        (
            M::Cubic,
            [
                0.8305040486056315,
                1.6192327418930152,
                2.4479364467309948,
                4.899648048065731,
                4.972886613496257,
                4.61146550497339,
            ],
        ),
        (
            M::Pchip,
            [
                0.9067055393586005,
                1.606413994169096,
                2.4080000000000004,
                4.9259259259259265,
                4.834520659474863,
                4.794080882352943,
            ],
        ),
        (
            M::Akima,
            [
                0.8795388285184204,
                1.6269641960249692,
                2.4701785539241397,
                4.963693016582153,
                4.794883631946552,
                4.953791583380926,
            ],
        ),
        (
            M::Makima,
            [
                0.8051910605013479,
                1.559811135997612,
                2.4892939742282625,
                4.960430031567405,
                4.655326808402217,
                4.779333259496189,
            ],
        ),
    ];
    for (method, expected) in cases {
        let f = interp::Interpolator1D::new(&x, &y, method, E::Error).unwrap();
        for (point, value) in q.into_iter().zip(expected) {
            close(f.evaluate(point).unwrap(), value, 1e-12);
        }
    }
}
