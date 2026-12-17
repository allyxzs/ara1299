//! Deterministic SVG: agents per theme, rainbow neon bars.
use crate::nucleo::themes;
const COLORS: &[&str] = &["#f43f5e","#f97316","#facc15","#a3e635","#22c55e","#2dd4bf","#22d3ee","#38bdf8","#818cf8","#c084fc","#e879f9","#fb7185"];
pub fn chart_svg() -> String {
    let th = themes(); let (w, rowh) = (980, 34); let h = 90 + th.len() as i32 * rowh;
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n<rect width=\"100%\" height=\"100%\" fill=\"#0b0714\"/>\n<text x=\"36\" y=\"44\" fill=\"#ffffff\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\">ARA 12xx — agents per theme / agentes por tema</text>\n", w, h, w, h);
    for (i, (theme, count)) in th.iter().enumerate() {
        let y = 70 + i as i32 * rowh; let bw = (*count as i32) * 90; let c = COLORS[i % COLORS.len()];
        s += &format!("<text x=\"36\" y=\"{}\" fill=\"#e9e4ff\" font-family=\"sans-serif\" font-size=\"15\">{}</text><rect x=\"330\" y=\"{}\" width=\"{}\" height=\"20\" rx=\"10\" fill=\"{}\"/><text x=\"{}\" y=\"{}\" fill=\"#ffffff\" font-family=\"sans-serif\" font-size=\"15\" font-weight=\"bold\">{}</text>\n",
            y + 16, theme, y, bw, c, 342 + bw, y + 16, count);
    }
    s += "</svg>\n"; s
}
