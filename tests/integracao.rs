use ara1463::grafico::chart_svg;
use ara1463::json::parse_satellites;
use ara1463::nucleo::{demo_satellites, solution_json, solve, Satellite};
use ara1463::web::PAGE;

fn sat(name: &str, x: f64, y: f64, pseudorange: f64) -> Satellite {
    Satellite { name: name.into(), x, y, pseudorange }
}

/// Exact pseudoranges for a known receiver (30, -40) with 7 m clock bias.
fn exact_satellites() -> Vec<Satellite> {
    let (rx, ry, bias) = (30.0, -40.0, 7.0);
    [("SV-01", -300.0, 200.0), ("SV-02", 400.0, 250.0),
     ("SV-03", 350.0, -300.0), ("SV-04", -250.0, -200.0)]
        .iter()
        .map(|(n, x, y)| sat(n, *x, *y, (rx - x).hypot(ry - y) + bias))
        .collect()
}

#[test]
fn exact_recovery() {
    let s = solve(&exact_satellites()).unwrap();
    assert!((s.x - 30.0).abs() < 1e-6, "x={}", s.x);
    assert!((s.y + 40.0).abs() < 1e-6, "y={}", s.y);
    assert!((s.clock_bias - 7.0).abs() < 1e-6, "bias={}", s.clock_bias);
    assert!(s.rms < 1e-6, "rms={}", s.rms);
    assert!(s.gdop > 0.0 && s.gdop < 5.0, "gdop={}", s.gdop);
    assert_eq!(s.satellites.len(), 4);
}

#[test]
fn demo_solution() {
    let s = solve(&demo_satellites()).unwrap();
    assert!((s.x - 120.5).abs() < 0.1, "x={}", s.x);
    assert!((s.y - 79.88).abs() < 0.1, "y={}", s.y);
    assert!((s.clock_bias - 15.1).abs() < 0.1, "bias={}", s.clock_bias);
    assert!((s.rms - 0.722).abs() < 0.01, "rms={}", s.rms);
    assert!((s.gdop - 1.015).abs() < 0.01, "gdop={}", s.gdop);
    assert_eq!(s.satellites.len(), 5);
    // Corrected range is the drawn circle radius: pseudorange minus bias.
    for a in &s.satellites {
        assert!((a.corrected_range - (a.pseudorange - s.clock_bias)).abs() < 1e-9);
    }
}

#[test]
fn three_satellites_minimum() {
    let sats = exact_satellites()[..3].to_vec();
    let s = solve(&sats).unwrap();
    assert!((s.x - 30.0).abs() < 1e-4, "x={}", s.x);
    assert!((s.y + 40.0).abs() < 1e-4, "y={}", s.y);
}

#[test]
fn validation_errors() {
    // Fewer than 3 satellites.
    assert!(solve(&exact_satellites()[..2]).is_err());
    assert!(solve(&[]).is_err());
    // Negative pseudorange.
    let mut bad = exact_satellites();
    bad[0].pseudorange = -1.0;
    assert!(solve(&bad).is_err());
    // Non-finite coordinate.
    let mut bad = exact_satellites();
    bad[1].x = f64::NAN;
    assert!(solve(&bad).is_err());
    // Duplicate satellite position.
    let mut bad = exact_satellites();
    bad[1].x = bad[0].x;
    bad[1].y = bad[0].y;
    assert!(solve(&bad).is_err());
    // Collinear satellites: degenerate geometry.
    let collinear = vec![
        sat("A", -300.0, 0.0, 400.0),
        sat("B", 0.0, 0.0, 200.0),
        sat("C", 300.0, 0.0, 400.0),
        sat("D", 600.0, 0.0, 700.0),
    ];
    let err = solve(&collinear).unwrap_err();
    assert!(err.contains("degenerate"), "{err}");
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/satelites.json").unwrap();
    let sats = parse_satellites(&raw).unwrap();
    assert_eq!(sats.len(), 5);
    assert_eq!(sats[0].name, "SV-01");
    let s = solve(&sats).unwrap();
    let json = solution_json(&s);
    assert!(json.contains("\"agent\":\"ara1463\""));
    assert!(json.contains("\"gdop\":"));
    assert!(json.contains("\"residual\":"));
    // Bare array also parses; missing name gets SV-NN.
    let bare = parse_satellites(
        "[{\"x\":0,\"y\":0,\"pseudorange\":10},{\"x\":100,\"y\":0,\"pseudorange\":90},{\"x\":0,\"y\":100,\"pseudorange\":90}]",
    )
    .unwrap();
    assert_eq!(bare.len(), 3);
    assert_eq!(bare[0].name, "SV-01");
    assert!(parse_satellites("{}").is_err());
}

#[test]
fn chart_deterministic() {
    let a = chart_svg(&demo_satellites());
    assert_eq!(a, chart_svg(&demo_satellites()));
    assert!(a.contains("SV-01"));
    assert!(a.contains("<circle"));
    assert!(a.contains("GDOP="));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1463-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "/api/solve", "input type=\"range\""] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Every i18n key exists exactly once per language (3 total).
    for key in ["title", "subtitle", "circles", "position", "clockbias", "rms",
                "gdop", "iterations", "controls", "controlshint", "satellite",
                "pseudorange", "residual", "reset", "how", "howtext", "limits",
                "ok", "err", "receiver", "metres"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif",
                     "assets/print.png", "assets/grafico.svg", "14630"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
