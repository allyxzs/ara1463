use crate::nucleo::{solve, Satellite};

const COLORS: [&str; 6] = ["#60a5fa", "#38bdf8", "#818cf8", "#22d3ee", "#93c5fd", "#a5b4fc"];

/// Trilateration circles intersecting at the receiver, deterministic.
/// World metres -> SVG: centre (50, 100) m at (440, 330) px, 0.40 px/m.
pub fn chart_svg(sats: &[Satellite]) -> String {
    let s = solve(sats).expect("demo satellites are valid");
    let (cx, cy, scale) = (440.0f64, 330.0f64, 0.40f64);
    let px = |x: f64| cx + (x - 50.0) * scale;
    let py = |y: f64| cy - (y - 100.0) * scale;
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 640\" role=\"img\" aria-label=\"Trilateration circles\">\n");
    out.push_str("<defs><clipPath id=\"plot\"><rect x=\"30\" y=\"70\" width=\"820\" height=\"500\" rx=\"18\"/></clipPath></defs>\n");
    out.push_str("<rect width=\"880\" height=\"640\" fill=\"#050b18\"/>\n");
    out.push_str("<text x=\"40\" y=\"44\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#e0f2fe\">ARA 1463 — Trilateration circles (2D lab)</text>\n");
    out.push_str("<g clip-path=\"url(#plot)\">\n");
    out.push_str("<rect x=\"30\" y=\"70\" width=\"820\" height=\"500\" fill=\"#071426\"/>\n");
    // Grid every 100 m.
    for gx in (-500..=600).step_by(100) {
        out.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"70\" x2=\"{:.1}\" y2=\"570\" stroke=\"#12325e\" stroke-width=\"1\"/>\n",
            px(gx as f64), px(gx as f64)
        ));
    }
    for gy in (-400..=700).step_by(100) {
        out.push_str(&format!(
            "<line x1=\"30\" y1=\"{:.1}\" x2=\"850\" y2=\"{:.1}\" stroke=\"#12325e\" stroke-width=\"1\"/>\n",
            py(gy as f64), py(gy as f64)
        ));
    }
    // One circle per satellite: radius = pseudorange - clock bias.
    for (i, a) in s.satellites.iter().enumerate() {
        let color = COLORS[i % COLORS.len()];
        out.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2.5\" stroke-opacity=\"0.85\"/>\n",
            px(a.x), py(a.y), a.corrected_range.abs() * scale, color
        ));
        out.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1\" stroke-dasharray=\"4 5\" stroke-opacity=\"0.55\"/>\n",
            px(a.x), py(a.y), px(s.x), py(s.y), color
        ));
    }
    for (i, a) in s.satellites.iter().enumerate() {
        let color = COLORS[i % COLORS.len()];
        out.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"9\" fill=\"{}\" stroke=\"#e0f2fe\" stroke-width=\"2\"/>\n",
            px(a.x), py(a.y), color
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#e0f2fe\">{}</text>\n",
            px(a.x) + 14.0, py(a.y) - 10.0, a.name
        ));
    }
    // Receiver crosshair.
    out.push_str(&format!(
        "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"16\" fill=\"none\" stroke=\"#facc15\" stroke-width=\"2.5\"/>\n",
        px(s.x), py(s.y)
    ));
    out.push_str(&format!(
        "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"#facc15\"/>\n",
        px(s.x), py(s.y)
    ));
    out.push_str("</g>\n");
    out.push_str("<rect x=\"30\" y=\"70\" width=\"820\" height=\"500\" rx=\"18\" fill=\"none\" stroke=\"#1e3a5f\" stroke-width=\"2\"/>\n");
    out.push_str(&format!(
        "<text x=\"40\" y=\"606\" font-family=\"monospace\" font-size=\"17\" fill=\"#93c5fd\">receiver x={:.2} m  y={:.2} m  clock bias={:.2} m  RMS={:.3} m  GDOP={:.2}</text>\n",
        s.x, s.y, s.clock_bias, s.rms, s.gdop
    ));
    out.push_str("</svg>\n");
    out
}
