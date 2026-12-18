//! Core of ARA 1463 GPS and Navigation Lab.
//!
//! Educational 2D trilateration: each satellite at (x, y) reports a
//! pseudorange `rho = distance(receiver, satellite) + clock_bias`, where the
//! receiver clock bias is expressed in metres. We solve for the receiver
//! position (x, y) plus the bias by iterative Gauss-Newton least squares,
//! and report per-satellite residuals, RMS and an approximate GDOP from
//! `sqrt(trace((H^T H)^-1))`. This is a simplified teaching model, not a
//! real GNSS receiver.

#[derive(Debug, Clone, PartialEq)]
pub struct Satellite {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub pseudorange: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SatResult {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub pseudorange: f64,
    /// Pseudorange minus the solved clock bias: the circle radius drawn.
    pub corrected_range: f64,
    /// Observed minus predicted pseudorange, in metres.
    pub residual: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Solution {
    pub x: f64,
    pub y: f64,
    pub clock_bias: f64,
    pub rms: f64,
    pub gdop: f64,
    pub iterations: usize,
    pub satellites: Vec<SatResult>,
}

fn validate(sats: &[Satellite]) -> Result<(), String> {
    if sats.len() < 3 {
        return Err("need at least 3 satellites".into());
    }
    if sats.len() > 32 {
        return Err("at most 32 satellites".into());
    }
    for s in sats {
        if s.name.is_empty() {
            return Err("satellite without name".into());
        }
        for v in [s.x, s.y, s.pseudorange] {
            if !v.is_finite() {
                return Err(format!("non-finite value in {}", s.name));
            }
        }
        if s.pseudorange < 0.0 {
            return Err(format!("negative pseudorange in {}", s.name));
        }
        if s.x.abs() > 1e7 || s.y.abs() > 1e7 || s.pseudorange > 1e7 {
            return Err(format!("value out of range in {}", s.name));
        }
    }
    for i in 0..sats.len() {
        for j in (i + 1)..sats.len() {
            let d = (sats[i].x - sats[j].x).hypot(sats[i].y - sats[j].y);
            if d < 1e-9 {
                return Err(format!(
                    "duplicate satellite position: {} and {}",
                    sats[i].name, sats[j].name
                ));
            }
        }
    }
    // Collinear satellites leave a mirror ambiguity: degenerate geometry.
    let n = sats.len() as f64;
    let mx = sats.iter().map(|s| s.x).sum::<f64>() / n;
    let my = sats.iter().map(|s| s.y).sum::<f64>() / n;
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for s in sats {
        sxx += (s.x - mx) * (s.x - mx);
        syy += (s.y - my) * (s.y - my);
        sxy += (s.x - mx) * (s.y - my);
    }
    let trace = sxx + syy;
    let det = sxx * syy - sxy * sxy;
    if trace <= 0.0 || det <= 1e-10 * trace * trace {
        return Err("degenerate geometry: satellites are (nearly) collinear".into());
    }
    Ok(())
}

/// Solve a 3x3 linear system by Gaussian elimination with partial pivoting.
fn solve3(a: [[f64; 3]; 3], b: [f64; 3]) -> Option<[f64; 3]> {
    let mut m = [[0.0; 4]; 3];
    for i in 0..3 {
        m[i][..3].copy_from_slice(&a[i]);
        m[i][3] = b[i];
    }
    for col in 0..3 {
        let mut piv = col;
        for r in (col + 1)..3 {
            if m[r][col].abs() > m[piv][col].abs() {
                piv = r;
            }
        }
        if m[piv][col].abs() < 1e-12 {
            return None;
        }
        m.swap(col, piv);
        let d = m[col][col];
        for r in 0..3 {
            if r != col {
                let f = m[r][col] / d;
                for c in col..4 {
                    m[r][c] -= f * m[col][c];
                }
            }
        }
    }
    Some([m[0][3] / m[0][0], m[1][3] / m[1][1], m[2][3] / m[2][2]])
}

/// Invert a 3x3 matrix (for the GDOP covariance), None if singular.
fn invert3(a: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let mut inv = [[0.0; 3]; 3];
    for (j, col) in inv.iter_mut().enumerate() {
        let mut e = [0.0; 3];
        e[j] = 1.0;
        let sol = solve3(a, e)?;
        for i in 0..3 {
            col[i] = sol[i];
        }
    }
    // inv was filled column-wise into rows; transpose back.
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = inv[j][i];
        }
    }
    Some(out)
}

/// Design matrix rows and residuals at a candidate (x, y, bias).
fn linearize(sats: &[Satellite], x: f64, y: f64, bias: f64) -> Result<(Vec<[f64; 3]>, Vec<f64>), String> {
    let mut h = Vec::with_capacity(sats.len());
    let mut r = Vec::with_capacity(sats.len());
    for s in sats {
        let dx = x - s.x;
        let dy = y - s.y;
        let d = dx.hypot(dy);
        if d < 1e-9 {
            return Err(format!("receiver coincides with {}", s.name));
        }
        h.push([dx / d, dy / d, 1.0]);
        r.push(s.pseudorange - (d + bias));
    }
    Ok((h, r))
}

fn normal_equations(h: &[[f64; 3]], r: &[f64]) -> ([[f64; 3]; 3], [f64; 3]) {
    let mut a = [[0.0; 3]; 3];
    let mut b = [0.0; 3];
    for (row, &res) in h.iter().zip(r) {
        for i in 0..3 {
            b[i] += row[i] * res;
            for j in 0..3 {
                a[i][j] += row[i] * row[j];
            }
        }
    }
    (a, b)
}

/// Solve receiver position + clock bias by Gauss-Newton least squares.
pub fn solve(sats: &[Satellite]) -> Result<Solution, String> {
    validate(sats)?;
    let n = sats.len() as f64;
    // Initial guess: satellite centroid, bias = mean leftover pseudorange.
    let mut x = sats.iter().map(|s| s.x).sum::<f64>() / n;
    let mut y = sats.iter().map(|s| s.y).sum::<f64>() / n;
    let mut bias = sats
        .iter()
        .map(|s| s.pseudorange - (x - s.x).hypot(y - s.y))
        .sum::<f64>()
        / n;

    let mut iterations = 0usize;
    for it in 1..=100 {
        iterations = it;
        let (h, r) = linearize(sats, x, y, bias)?;
        let (a, b) = normal_equations(&h, &r);
        let step = solve3(a, b)
            .ok_or_else(|| "degenerate geometry: singular normal equations".to_string())?;
        x += step[0];
        y += step[1];
        bias += step[2];
        if !x.is_finite() || !y.is_finite() || !bias.is_finite() {
            return Err("solver diverged".into());
        }
        if step.iter().all(|v| v.abs() < 1e-10) {
            break;
        }
        if it == 100 {
            return Err("solver did not converge in 100 iterations".into());
        }
    }

    let (h, residuals) = linearize(sats, x, y, bias)?;
    let (a, _) = normal_equations(&h, &residuals);
    let cov = invert3(a)
        .ok_or_else(|| "degenerate geometry: singular normal equations".to_string())?;
    let gdop = (cov[0][0] + cov[1][1] + cov[2][2]).max(0.0).sqrt();
    let rms = (residuals.iter().map(|r| r * r).sum::<f64>() / n).sqrt();
    let satellites = sats
        .iter()
        .zip(&residuals)
        .map(|(s, &residual)| SatResult {
            name: s.name.clone(),
            x: s.x,
            y: s.y,
            pseudorange: s.pseudorange,
            corrected_range: s.pseudorange - bias,
            residual,
        })
        .collect();
    Ok(Solution { x, y, clock_bias: bias, rms, gdop, iterations, satellites })
}

/// Deterministic demo: true receiver near (120, 80), bias 15 m, small fixed
/// pseudorange noise per satellite. Reference date 2026-12-18, offline.
pub fn demo_satellites() -> Vec<Satellite> {
    vec![
        Satellite { name: "SV-01".into(), x: -400.0, y: 300.0, pseudorange: 580.424 },
        Satellite { name: "SV-02".into(), x: 500.0, y: 350.0, pseudorange: 479.954 },
        Satellite { name: "SV-03".into(), x: 450.0, y: -300.0, pseudorange: 518.789 },
        Satellite { name: "SV-04".into(), x: -350.0, y: -280.0, pseudorange: 606.730 },
        Satellite { name: "SV-05".into(), x: 0.0, y: 600.0, pseudorange: 549.667 },
    ]
}

pub fn solution_json(s: &Solution) -> String {
    let items: Vec<String> = s
        .satellites
        .iter()
        .map(|a| {
            format!(
                "{{\"name\":\"{}\",\"x\":{:.3},\"y\":{:.3},\"pseudorange\":{:.3},\"corrected_range\":{:.3},\"residual\":{:.3}}}",
                crate::json::escape(&a.name),
                a.x, a.y, a.pseudorange, a.corrected_range, a.residual
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1463\",\"date\":\"2026-12-18\",\"x\":{:.3},\"y\":{:.3},\"clock_bias\":{:.3},\"rms\":{:.3},\"gdop\":{:.3},\"iterations\":{},\"satellites\":[{}]}}",
        s.x, s.y, s.clock_bias, s.rms, s.gdop, s.iterations,
        items.join(",")
    )
}
