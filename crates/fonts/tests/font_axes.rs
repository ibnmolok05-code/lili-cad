//! A variable font's real axes, read from the font file, for the ribbon's font picker.

use std::sync::Arc;

use cadcraft_fonts::ttf::{Face, axes_of};

fn bundled(name: &str) -> Face {
    let path = format!("{}/assets/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    Face::new(Arc::new(bytes), 0).expect("a font")
}

#[test]
fn bundled_variable_fonts_report_their_axes() {
    for name in ["Cairo-VF.ttf", "NotoNaskhArabic-VF.ttf"] {
        let axes = bundled(name).axes();
        let wght = axes.iter().find(|a| a.tag == "wght").unwrap_or_else(|| panic!("{name} has wght: {axes:?}"));
        assert!(wght.min <= 400.0 && wght.max >= 700.0 && (wght.default - 400.0).abs() < 0.5, "{name}: {wght:?}");
        assert!(!wght.name.trim().is_empty() && wght.name != wght.tag, "{name}: {wght:?}");
        assert!(!wght.hidden);
    }
    // Cairo also carries a slant axis; its range is the font's, not ours.
    let slnt = bundled("Cairo-VF.ttf").axes().into_iter().find(|a| a.tag == "slnt").expect("Cairo has slnt");
    assert!(slnt.min <= slnt.default && slnt.default <= slnt.max, "{slnt:?}");
}

#[test]
fn a_missing_font_has_no_axes() {
    assert!(axes_of("No Such Font 12345").is_empty());
    assert!(axes_of("").is_empty());
}
