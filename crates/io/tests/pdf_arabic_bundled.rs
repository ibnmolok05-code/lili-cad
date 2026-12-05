//! Arabic text in a PDF plot with the bundled (variable) Cairo: the plot must come out, and the
//! test records whether the text was embedded as text or fell back to outlines.

use cadcraft_doc::{Common, Drawing, EntityKind, Space, Text, TextStyle};
use cadcraft_geom::Vec3;
use cadcraft_io::plot;
use serde_json::json;

#[path = "support/pdf_read.rs"]
mod pdf_read;

#[test]
fn bundled_arabic_plots_to_pdf() {
    cadcraft_fonts::bundled::register();
    let mut d = Drawing::new_metric();
    d.text_styles.push(TextStyle { name: "Ar".into(), font: "cairo".into(), ..TextStyle::default() });
    let t = Text {
        insert: Vec3::new(10.0, 10.0, 0.0),
        align_pt: None,
        height: 10.0,
        value: "غرفة المعيشة 24 م²".into(),
        rotation: 0.0,
        width_factor: 1.0,
        oblique: 0.0,
        style: "Ar".into(),
        halign: Default::default(),
        valign: Default::default(),
        backwards: false,
        upside_down: false,
    };
    d.add(&Space::Model, Common::default(), EntityKind::Text(t)).unwrap();
    let bytes = plot(&d, &Space::Model, &json!({"compress": false})).unwrap();
    if let Ok(p) = std::env::var("ARABIC_PDF") {
        std::fs::write(p, &bytes).unwrap();
    }
    let doc = pdf_read::read(&bytes);
    let embedded = doc.pages.iter().flat_map(|p| &p.fonts).filter(|f| f.font_file.is_some()).count();
    let fills = pdf_read::count(doc.content(), "f");
    eprintln!("embedded font files: {embedded}, filled paths: {fills}");
    assert!(embedded > 0 || fills > 0, "Arabic text drawn neither as text nor as outlines");
}
