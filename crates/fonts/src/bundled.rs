//! Arabic fonts that ship inside the program, so Arabic text draws on a clean Windows machine and
//! on the web, where no system fonts exist. Both are SIL OFL 1.1 variable fonts; see
//! `assets/FONTS.md` for licence, upstream commit and checksums.

use crate::ttf;

/// Cairo: the default Arabic fallback (sans, with Latin).
const CAIRO: &[u8] = include_bytes!("../assets/Cairo-VF.ttf");
/// Noto Naskh Arabic: for serif and body text.
const NASKH: &[u8] = include_bytes!("../assets/NotoNaskhArabic-VF.ttf");

/// Register Cairo as "cairo" and Noto Naskh Arabic as "notonaskharabic" (the name the Arabic
/// script fallback list already looks for), and put Cairo on the end of the FONTFALLBACK list
/// unless it is already there. Call once at start-up, before the host's own FONTFALLBACK value is
/// applied or after it: either order keeps the user's fonts first.
pub fn register() {
    ttf::register("cairo", CAIRO.to_vec());
    ttf::register("notonaskharabic", NASKH.to_vec());
    let current = ttf::fallback_fonts();
    let has_cairo = current.split([';', ',']).any(|n| n.trim().eq_ignore_ascii_case("cairo"));
    if !has_cairo {
        let list = if current.trim().is_empty() { "cairo".to_string() } else { format!("{};cairo", current.trim()) };
        ttf::set_fallback_fonts(&list);
    }
}
