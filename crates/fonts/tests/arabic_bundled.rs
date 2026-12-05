//! A registered Arabic face is reachable as fallback and shapes a mixed Arabic and Latin string.
//! Run in its own binary: font registration is process-wide.

use cadcraft_fonts::ttf;

#[test]
fn a_registered_arabic_font_letters_a_mixed_string() {
    cadcraft_fonts::bundled::register();
    assert!(ttf::fallback_fonts().contains("cairo"));
    let naskh = ttf::find("notonaskharabic").expect("Naskh registered");
    assert!(naskh.has_glyph('م'));
    let face = ttf::find("cairo").expect("registered face found");
    assert!(face.has_glyph('غ'), "Cairo covers Arabic");
    // Reachable as the fallback for a character other faces lack.
    let fb = ttf::fallback_for('غ').expect("fallback found for an Arabic letter");
    assert!(fb.has_glyph('غ'));
    let s = "غرفة المعيشة 24 م²";
    let sh = ttf::shape(&face, s, 2.5, 1.0, 0.0).expect("shaped");
    let n = sh.glyphs.len();
    assert!(n >= 10, "glyph count {n}");
    let w = ttf::width(&face, s, 2.5, 1.0).expect("width");
    assert!(w > 10.0, "width {w}");
    if let Ok(path) = std::env::var("ARABIC_DUMP") {
        let mut out = String::new();
        for g in &sh.glyphs {
            for c in g {
                let pts: Vec<String> = c.iter().map(|p| format!("{:.3},{:.3}", p.x, p.y)).collect();
                out.push_str(&pts.join(" "));
                out.push('\n');
            }
        }
        std::fs::write(path, out).unwrap();
    }
}
