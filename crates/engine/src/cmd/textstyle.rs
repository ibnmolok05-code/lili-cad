//! The font a text style uses, for the ribbon's font picker: choose a font, and the new text of a
//! drawing draws in it. Existing text and the other styles keep the fonts they have.

use cadcraft_doc::TextStyle;
use serde_json::{Value, json};

use super::{CommandSpec, bad, str_param};
use crate::{Result, Session};

pub fn specs() -> Vec<CommandSpec> {
    vec![CommandSpec::new("textstyle.font", "Font for New Text", run_font).params(
        "{font, style? (default the current TEXTSTYLE), name? (a style to create or update)} → \
         {style, font, previous, created} (that style's font becomes `font` and TEXTSTYLE becomes that style; \
         text already drawn and every other style are untouched; a font that is not installed keeps its name \
         and draws through the fallback, as before)",
    )]
}

fn run_font(s: &mut Session, p: &Value) -> Result<Value> {
    let font = str_param(p, "font").map(str::trim).filter(|f| !f.is_empty()).ok_or_else(|| bad("textstyle.font", "`font` is required"))?.to_string();
    let asked = str_param(p, "name").or_else(|| str_param(p, "style")).map(str::trim).filter(|n| !n.is_empty()).map(str::to_string);
    let d = s.doc_mut()?;
    let current = d.header.str("TEXTSTYLE", "Standard");
    let style = asked.unwrap_or(current);
    let (previous, created) = match d.text_styles.by_name_mut(&style) {
        Some(st) => {
            let previous = st.font.clone();
            if previous != font {
                st.font.clone_from(&font);
            }
            (previous, false)
        }
        None => {
            d.text_styles.push(TextStyle { name: style.clone(), font: font.clone(), ..TextStyle::default() });
            (String::new(), true)
        }
    };
    if !d.header.str("TEXTSTYLE", "Standard").eq_ignore_ascii_case(&style) {
        d.header.set_str("TEXTSTYLE", &style);
    }
    Ok(json!({ "style": style, "font": font, "previous": previous, "created": created }))
}
