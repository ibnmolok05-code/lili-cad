//! The built-in stroke font is "Lili CAD Stroke"; drawings saved earlier name it "CADCraft Stroke",
//! and that still means the same font.

use cadcraft_fonts::{BUILTIN_FONT, LEGACY_BUILTIN_FONT, is_builtin_font, ttf};

#[test]
fn old_and_new_names_are_the_built_in_font() {
    assert_eq!(BUILTIN_FONT, "Lili CAD Stroke");
    assert!(is_builtin_font("Lili CAD Stroke") && is_builtin_font(" lili cad stroke ") && is_builtin_font(LEGACY_BUILTIN_FONT));
    assert!(!is_builtin_font("Arial") && !is_builtin_font(""));
    assert!(ttf::available("Lili CAD Stroke") && ttf::available("CADCraft Stroke"));
}
