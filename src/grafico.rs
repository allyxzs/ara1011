//! Deterministic SVG: suitability of the demo sea for the four activities.
use crate::core::{demo_conditions, guide, ACTIVITIES};

pub fn grafico_svg() -> String {
    let base = demo_conditions();
    let colors = ["#2dd4bf", "#38bdf8", "#a3e635", "#e7c873"];
    let labels = ["Fishing", "Diving", "Conservation", "Navigation"];
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" font-family=\"sans-serif\">\n");
    s.push_str("<rect width=\"880\" height=\"460\" fill=\"#071418\"/>\n");
    s.push_str("<text x=\"40\" y=\"44\" font-size=\"24\" font-weight=\"bold\" fill=\"#ecfeff\">ARA 1011 — Same sea, four decisions (demo)</text>\n");
    s.push_str("<text x=\"40\" y=\"72\" font-size=\"14\" fill=\"#94a3b8\">wind 20 km/h · waves 1.0 m · current 0.6 kn · visibility 8 km · water 24 °C</text>\n");
    for (i, act) in ACTIVITIES.iter().enumerate() {
        let mut c = base.clone();
        c.activity = act.to_string();
        let g = guide(&c);
        let y = 120 + i * 80;
        let w = g.score * 4.6;
        s.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-size=\"17\" fill=\"#ecfeff\">{}</text>\n",
            y + 22, labels[i]
        ));
        s.push_str(&format!(
            "<rect x=\"220\" y=\"{}\" width=\"{:.1}\" height=\"30\" rx=\"9\" fill=\"{}\"/>\n",
            y, w, colors[i]
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-size=\"16\" fill=\"#e2e8f0\">{:.1} · {}</text>\n",
            232.0 + w, y + 22, g.score, g.verdict
        ));
    }
    s.push_str("<line x1=\"542\" y1=\"104\" x2=\"542\" y2=\"420\" stroke=\"#fbbf24\" stroke-dasharray=\"5 5\"/>\n");
    s.push_str("<text x=\"548\" y=\"118\" font-size=\"13\" fill=\"#fbbf24\">go ≥ 70</text>\n");
    s.push_str("</svg>\n");
    s
}
