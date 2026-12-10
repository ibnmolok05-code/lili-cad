//! `.lilim`: the shared Lili model file, as CAD writes and reads it.
//!
//! The container is `lili-doc`'s (the zip, `manifest.json`, `semantics.json`, the hashes). What CAD
//! adds is its own half: a drawing goes in as one ASCII DXF under `geometry/`, one layer of the
//! drawing becomes one item, and opening one takes the DXF back out and reads it with the reader
//! every other DXF goes through. Nothing here interprets STEP: a solid is carried and reported as
//! kept, not shown (section 5.1 of the specification).

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI32, Ordering};

use cadcraft_engine::doc::Drawing;
use lili_doc::{App, GeometryKind, Item, Layer, LilimDoc, OpenReport, Status};

/// The report of the last `.lilim` this run opened, until the command that opened it prints it.
static LAST_REPORT: Mutex<Option<OpenReport>> = Mutex::new(None);
/// That report's exit code: 4 when an item was skipped, 0 otherwise.
static LAST_EXIT: AtomicI32 = AtomicI32::new(0);

/// Whether a file name is a `.lilim`, whatever the case of its extension.
pub(crate) fn is_lilim(name: &str) -> bool {
    std::path::Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("lilim"))
}

/// The report the last open left, for the caller to print.
pub(crate) fn take_report() -> Option<OpenReport> {
    LAST_REPORT.lock().ok().and_then(|mut slot| slot.take())
}

/// 4 when the last `.lilim` opened skipped an item, 0 otherwise (0 when none was opened).
pub(crate) fn last_exit_code() -> i32 {
    LAST_EXIT.load(Ordering::Relaxed)
}

fn remember(report: OpenReport) {
    LAST_EXIT.store(report.exit_code(), Ordering::Relaxed);
    if let Ok(mut slot) = LAST_REPORT.lock() {
        *slot = Some(report);
    }
}

/// Reads a `.lilim` as a drawing: the one DXF it holds, through CAD's own DXF reader.
pub(crate) fn read(bytes: &[u8], name: &str) -> Result<Drawing, String> {
    let (doc, mut report) = LilimDoc::from_bytes(bytes).map_err(|e| format!("{name}: {e}"))?;
    let mut drawing: Option<Drawing> = None;
    for item in doc.items() {
        match item.geometry.as_deref() {
            Some(path) if path.ends_with(".dxf") => {
                let Some(entry) = doc.entry(path) else {
                    report.mark(&item.id, Status::Skipped, Some("missing_entry"));
                    continue;
                };
                if drawing.is_some() {
                    // v0 carries one drawing; a second DXF is reported, never silently merged.
                    report.mark(&item.id, Status::Skipped, Some("second_drawing"));
                    continue;
                }
                match cadcraft_io::read(entry, "drawing.dxf") {
                    Ok(d) => drawing = Some(d),
                    Err(_) => {
                        report.mark(&item.id, Status::Skipped, Some("dxf_not_readable"));
                    }
                }
            }
            // A solid this app cannot show: carried untouched, reported, and written back as it was.
            Some(_) => {
                report.mark(&item.id, Status::KeptNotShown, Some("not_a_drawing"));
            }
            None => {
                report.mark(&item.id, Status::Lowered, Some("no_geometry"));
            }
        }
    }
    remember(report);
    drawing.ok_or_else(|| format!("{name}: no drawing in this .lilim"))
}

/// Writes a drawing as a `.lilim`: its DXF under `geometry/`, and one item per layer in use.
pub(crate) fn write(d: &Drawing, name: &str) -> Result<Vec<u8>, String> {
    let mut doc = LilimDoc::new(App::Cad, env!("CARGO_PKG_VERSION"));
    if let Some(stem) = std::path::Path::new(name).file_stem().and_then(|s| s.to_str()) {
        doc.set_title(stem);
    }
    let dxf = cadcraft_io::write(d, "drawing.dxf").map_err(|e| e.to_string())?;
    let path = doc.add_geometry("drawing", GeometryKind::Dxf, &dxf).map_err(|e| e.to_string())?;
    for layer in d.layers.iter() {
        doc.semantics.layers.push(Layer {
            id: layer.name.clone(),
            name: layer.name.clone(),
            color: None,
            visible: Some(layer.on && !layer.frozen),
            extra: Default::default(),
        });
    }
    // One item per layer that holds something: the drawing's DXF is the geometry, and the layer is
    // what a reader places it on. `entities` is this app's own count, which other apps keep.
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for e in d.model.iter() {
        *counts.entry(e.common.layer.as_str()).or_default() += 1;
    }
    for (layer, count) in counts {
        let mut item = Item::new(layer, "generic");
        item.name = Some(layer.to_string());
        item.layer = Some(layer.to_string());
        item.geometry = Some(path.clone());
        item.extra.insert("entities".to_string(), serde_json::json!(count));
        doc.semantics.items.push(item);
    }
    doc.to_bytes().map_err(|e| e.to_string())
}
