//! Interpolation on strictly monotonic one-dimensional and rectilinear grids.

use crate::{finite, AeroError, Result};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Method {
    Nearest,
    #[default]
    Linear,
    Cubic,
    Pchip,
    Akima,
    Makima,
}

impl std::str::FromStr for Method {
    type Err = AeroError;
    fn from_str(value: &str) -> Result<Self> {
        match value {
            "nearest" => Ok(Self::Nearest),
            "linear" => Ok(Self::Linear),
            "cubic" => Ok(Self::Cubic),
            "pchip" => Ok(Self::Pchip),
            "akima" => Ok(Self::Akima),
            "makima" => Ok(Self::Makima),
            _ => Err(AeroError::InvalidArgument("unknown interpolation method")),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Extrapolation {
    #[default]
    Error,
    Clamp,
    Linear,
}

impl std::str::FromStr for Extrapolation {
    type Err = AeroError;
    fn from_str(value: &str) -> Result<Self> {
        match value {
            "error" => Ok(Self::Error),
            "clamp" => Ok(Self::Clamp),
            "linear" => Ok(Self::Linear),
            _ => Err(AeroError::InvalidArgument("unknown extrapolation mode")),
        }
    }
}

fn check_values(values: &[f64]) -> Result<()> {
    if values.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(AeroError::InvalidData(
            "data must contain only finite numbers",
        ))
    }
}

/// Check monotonicity, normalize to increasing order, and report reversal.
fn axis(values: &[f64], minimum: usize) -> Result<(Vec<f64>, bool)> {
    if values.len() < minimum {
        return Err(AeroError::InvalidData("not enough axis points"));
    }
    check_values(values)?;
    let increasing = values.windows(2).all(|w| w[1] > w[0]);
    let decreasing = values.windows(2).all(|w| w[1] < w[0]);
    if !increasing && !decreasing {
        return Err(AeroError::InvalidData("axis must be strictly monotonic"));
    }
    let reversed = !increasing;
    let mut values = values.to_vec();
    if reversed {
        values.reverse();
    }
    for pair in values.windows(2) {
        finite(pair[1] - pair[0])?;
    }
    Ok((values, reversed))
}

fn coordinate(x: f64, axis: &[f64], extrapolation: Extrapolation) -> Result<f64> {
    if !x.is_finite() {
        return Err(AeroError::DomainError("query coordinate must be finite"));
    }
    let lo = axis[0];
    let hi = axis[axis.len() - 1];
    if x >= lo && x <= hi {
        return Ok(x);
    }
    match extrapolation {
        Extrapolation::Error => Err(AeroError::OutOfRange("query outside interpolation domain")),
        Extrapolation::Clamp => Ok(x.clamp(lo, hi)),
        Extrapolation::Linear => Ok(x),
    }
}

fn interval(axis: &[f64], x: f64) -> usize {
    axis.partition_point(|v| *v <= x)
        .saturating_sub(1)
        .min(axis.len() - 2)
}

fn slopes(x: &[f64], y: &[f64]) -> Result<(Vec<f64>, Vec<f64>)> {
    let mut h = Vec::with_capacity(x.len() - 1);
    let mut m = Vec::with_capacity(x.len() - 1);
    for (xx, yy) in x.windows(2).zip(y.windows(2)) {
        let width = finite(xx[1] - xx[0])?;
        h.push(width);
        m.push(finite((yy[1] - yy[0]) / width)?);
    }
    Ok((h, m))
}

fn pchip_endpoint(h0: f64, h1: f64, m0: f64, m1: f64) -> f64 {
    let mut d = ((2.0 * h0 + h1) * m0 - h0 * m1) / (h0 + h1);
    if d.signum() != m0.signum() || m0 == 0.0 {
        d = 0.0;
    } else if m0.signum() != m1.signum() && d.abs() > 3.0 * m0.abs() {
        d = 3.0 * m0;
    }
    d
}

fn pchip_derivatives(h: &[f64], m: &[f64]) -> Vec<f64> {
    if m.len() == 1 {
        return vec![m[0]; 2];
    }
    let n = m.len() + 1;
    let mut d = vec![0.0; n];
    d[0] = pchip_endpoint(h[0], h[1], m[0], m[1]);
    d[n - 1] = pchip_endpoint(h[n - 2], h[n - 3], m[n - 2], m[n - 3]);
    for i in 1..n - 1 {
        if m[i - 1] != 0.0 && m[i] != 0.0 && m[i - 1].signum() == m[i].signum() {
            let w1 = 2.0 * h[i] + h[i - 1];
            let w2 = h[i] + 2.0 * h[i - 1];
            d[i] = (w1 + w2) / (w1 / m[i - 1] + w2 / m[i]);
        }
    }
    d
}

/// Natural cubic: solve the tridiagonal system for second derivatives,
/// then convert to first derivatives at the knots.
fn cubic_derivatives(h: &[f64], m: &[f64]) -> Vec<f64> {
    let n = m.len() + 1;
    let mut second = vec![0.0; n];
    let mut upper = vec![0.0; n];
    for i in 1..n - 1 {
        let diag = 2.0 * (h[i - 1] + h[i]) - h[i - 1] * upper[i - 1];
        upper[i] = h[i] / diag;
        second[i] = (6.0 * (m[i] - m[i - 1]) - h[i - 1] * second[i - 1]) / diag;
    }
    for i in (1..n - 1).rev() {
        second[i] -= upper[i] * second[i + 1];
    }
    let mut d = Vec::with_capacity(n);
    for i in 0..n - 1 {
        d.push(m[i] - h[i] * (2.0 * second[i] + second[i + 1]) / 6.0);
    }
    d.push(m[n - 2] + h[n - 2] * (second[n - 2] + 2.0 * second[n - 1]) / 6.0);
    d
}

fn akima_derivatives(m: &[f64], modified: bool) -> Vec<f64> {
    let mut extended = vec![0.0; m.len() + 4];
    let n = m.len() + 1;
    extended[2..n + 1].copy_from_slice(m);
    extended[1] = 2.0 * extended[2] - extended[3];
    extended[0] = 2.0 * extended[1] - extended[2];
    extended[n + 1] = 2.0 * extended[n] - extended[n - 1];
    extended[n + 2] = 2.0 * extended[n + 1] - extended[n];
    let weight = |a: f64, b: f64| (a - b).abs() + if modified { 0.5 * (a + b).abs() } else { 0.0 };
    (0..n)
        .map(|i| {
            let w1 = weight(extended[i + 3], extended[i + 2]);
            let w2 = weight(extended[i + 1], extended[i]);
            let w = w1 + w2;
            if w == 0.0 {
                0.5 * extended[i + 1] + 0.5 * extended[i + 2]
            } else {
                (w1 / w) * extended[i + 1] + (w2 / w) * extended[i + 2]
            }
        })
        .collect()
}

/// Prepared one-dimensional interpolator. Data is owned and validated once.
#[derive(Debug, Clone)]
pub struct Interpolator1D {
    x: Vec<f64>,
    y: Vec<f64>,
    derivatives: Vec<f64>,
    method: Method,
    extrapolation: Extrapolation,
}

impl Interpolator1D {
    pub fn new(x: &[f64], y: &[f64], method: Method, extrapolation: Extrapolation) -> Result<Self> {
        if x.len() != y.len() {
            return Err(AeroError::InvalidData("x and y lengths differ"));
        }
        if method == Method::Nearest && extrapolation == Extrapolation::Linear {
            return Err(AeroError::InvalidArgument(
                "nearest does not support linear extrapolation",
            ));
        }
        let minimum = match method {
            Method::Nearest => 1,
            Method::Akima | Method::Makima => 5,
            _ => 2,
        };
        let (x, reverse) = axis(x, minimum)?;
        check_values(y)?;
        let mut y = y.to_vec();
        if reverse {
            y.reverse();
        }
        let derivatives = match method {
            Method::Nearest => Vec::new(),
            _ => {
                let (h, m) = slopes(&x, &y)?;
                match method {
                    Method::Cubic => cubic_derivatives(&h, &m),
                    Method::Pchip => pchip_derivatives(&h, &m),
                    Method::Akima => akima_derivatives(&m, false),
                    Method::Makima => akima_derivatives(&m, true),
                    _ => m,
                }
            }
        };
        for &d in &derivatives {
            finite(d)?;
        }
        Ok(Self {
            x,
            y,
            derivatives,
            method,
            extrapolation,
        })
    }

    pub fn evaluate(&self, query: f64) -> Result<f64> {
        let x = coordinate(query, &self.x, self.extrapolation)?;
        let n = self.x.len();
        if n == 1 {
            return Ok(self.y[0]);
        }
        let i = interval(&self.x, x);
        if x == self.x[i] {
            return Ok(self.y[i]);
        }
        if x == self.x[i + 1] {
            return Ok(self.y[i + 1]);
        }
        let h = self.x[i + 1] - self.x[i];
        if self.method == Method::Nearest {
            return Ok(if x - self.x[i] <= self.x[i + 1] - x {
                self.y[i]
            } else {
                self.y[i + 1]
            });
        }
        if self.method == Method::Linear {
            return finite(self.y[i] + (x - self.x[i]) * self.derivatives[i]);
        }
        if x < self.x[0] {
            return finite(self.y[0] + (x - self.x[0]) * self.derivatives[0]);
        }
        if x > self.x[n - 1] {
            return finite(self.y[n - 1] + (x - self.x[n - 1]) * self.derivatives[n - 1]);
        }
        let t = (x - self.x[i]) / h;
        let s = 1.0 - t;
        finite(
            (1.0 + 2.0 * t) * s * s * self.y[i]
                + t * s * s * h * self.derivatives[i]
                + t * t * (3.0 - 2.0 * t) * self.y[i + 1]
                - t * t * s * h * self.derivatives[i + 1],
        )
    }
}

pub fn interp1d(
    query: f64,
    x: &[f64],
    y: &[f64],
    method: Method,
    extrapolation: Extrapolation,
) -> Result<f64> {
    Interpolator1D::new(x, y, method, extrapolation)?.evaluate(query)
}

/// Prepared rectilinear grid. Axis 0 varies fastest in the flat value slice.
/// Each axis is normalized once; reversed axes map to original strides.
#[derive(Debug, Clone)]
pub struct GridInterpolator {
    axes: Vec<Vec<f64>>,
    reversed: Vec<bool>,
    strides: Vec<usize>,
    values: Vec<f64>,
    extrapolation: Extrapolation,
}

impl GridInterpolator {
    pub fn new(axes: &[&[f64]], values: &[f64], extrapolation: Extrapolation) -> Result<Self> {
        if !(1..=16).contains(&axes.len()) {
            return Err(AeroError::InvalidData("grid must have 1 to 16 axes"));
        }
        let mut count = 1usize;
        let mut strides = Vec::with_capacity(axes.len());
        let mut normalized = Vec::with_capacity(axes.len());
        let mut reversed = Vec::with_capacity(axes.len());
        for &a in axes {
            strides.push(count);
            count = count
                .checked_mul(a.len())
                .ok_or(AeroError::InvalidData("grid size overflow"))?;
            let (a, r) = axis(a, 2)?;
            normalized.push(a);
            reversed.push(r);
        }
        if count != values.len() {
            return Err(AeroError::InvalidData(
                "value count does not match grid shape",
            ));
        }
        check_values(values)?;
        Ok(Self {
            axes: normalized,
            reversed,
            strides,
            values: values.to_vec(),
            extrapolation,
        })
    }

    pub fn evaluate(&self, point: &[f64]) -> Result<f64> {
        let n = self.axes.len();
        if point.len() != n {
            return Err(AeroError::InvalidArgument(
                "query dimension does not match grid",
            ));
        }
        let mut coordinates = Vec::with_capacity(n);
        for (d, (&x, axis)) in point.iter().zip(&self.axes).enumerate() {
            let x = coordinate(x, axis, self.extrapolation)?;
            let i = interval(axis, x);
            let t = finite((x - axis[i]) / (axis[i + 1] - axis[i]))?;
            let (left, right) = if self.reversed[d] {
                (axis.len() - 1 - i, axis.len() - 2 - i)
            } else {
                (i, i + 1)
            };
            coordinates.push((left * self.strides[d], right * self.strides[d], t));
        }
        let mut value = 0.0;
        for corner in 0..(1usize << n) {
            let mut weight = 1.0;
            let mut index = 0usize;
            for (d, &(left, right, t)) in coordinates.iter().enumerate() {
                if corner & (1usize << d) == 0 {
                    weight *= 1.0 - t;
                    index += left;
                } else {
                    weight *= t;
                    index += right;
                }
                if weight == 0.0 {
                    break;
                }
            }
            if weight != 0.0 {
                value += weight * self.values[index];
            }
        }
        finite(value)
    }
}

pub fn interpn(
    point: &[f64],
    axes: &[&[f64]],
    values: &[f64],
    extrapolation: Extrapolation,
) -> Result<f64> {
    GridInterpolator::new(axes, values, extrapolation)?.evaluate(point)
}

pub fn interp2d(
    x: f64,
    y: f64,
    x_data: &[f64],
    y_data: &[f64],
    values: &[f64],
    extrapolation: Extrapolation,
) -> Result<f64> {
    interpn(&[x, y], &[x_data, y_data], values, extrapolation)
}

#[allow(clippy::too_many_arguments)]
pub fn interp3d(
    x: f64,
    y: f64,
    z: f64,
    x_data: &[f64],
    y_data: &[f64],
    z_data: &[f64],
    values: &[f64],
    extrapolation: Extrapolation,
) -> Result<f64> {
    interpn(&[x, y, z], &[x_data, y_data, z_data], values, extrapolation)
}
