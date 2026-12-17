//! Deterministic SVG chart: mean risk per system across demo buildings.
use crate::nucleo::{demo_buildings, Building};
pub fn chart_svg(buildings: &[Building]) -> String {
    let m = |f: fn(&Building) -> f64| buildings.iter().map(f).sum::<f64>() / buildings.len() as f64;
    let bars = [("Fire", m(|b| b.fire), "#ef4444"), ("Electrical", m(|b| b.electrical), "#ff8a3d"),
        ("Structural", m(|b| b.structural), "#facc15"), ("Hydraulic", m(|b| b.hydraulic), "#38bdf8")];
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"380\" viewBox=\"0 0 760 380\">\n<rect width=\"760\" height=\"380\" fill=\"#120d0a\"/>\n<text x=\"36\" y=\"44\" fill=\"#fff7ed\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\">ARA 1083 — mean risk per system (0-10)</text>\n");
    for (i, (lab, v, col)) in bars.iter().enumerate() {
        let y = 84 + i * 72; let w = v * 52.0;
        s += &format!("<text x=\"36\" y=\"{}\" fill=\"#e7ddd2\" font-family=\"sans-serif\" font-size=\"17\">{}</text>\n", y + 22, lab);
        s += &format!("<rect x=\"170\" y=\"{}\" width=\"520\" height=\"30\" rx=\"15\" fill=\"#ffffff\" opacity=\"0.12\"/>\n", y);
        s += &format!("<rect x=\"170\" y=\"{}\" width=\"{:.1}\" height=\"30\" rx=\"15\" fill=\"{}\"/>\n", y, w, col);
        s += &format!("<text x=\"700\" y=\"{}\" fill=\"#fff7ed\" font-family=\"sans-serif\" font-size=\"17\" font-weight=\"bold\">{:.2}</text>\n", y + 22, v);
    }
    s += "</svg>\n"; s
}
pub fn demo_chart() -> String { chart_svg(&demo_buildings()) }
