# LiliCad (fork of storytold/cadcraft, MIT OR Apache-2.0)

Status: pre-alpha. Changes so far: Ribbon (crates/ui-egui/src/ribbon.rs, tabs Home, Insert, Annotate, Parametric, View, Layout) hooked in crates/ui-egui/src/lib.rs; a fix in apps/cadcraft-web/src/host.rs; visible names changed to LiliCad (window title, app name, dialogs). Internal crate names and data folders still say cadcraft.
The web build compiled and linked in a sandbox. Nothing has been seen running yet: no screenshot exists.

CI: .github/workflows/lilicad-build.yml builds Windows and macOS binaries and the web bundle.

Windows by hand: install Rust 1.95+ and VS Build Tools (C++), then `cargo run --release -p cadcraft -- --sample`.
Web by hand: `rustup target add wasm32-unknown-unknown`, `cargo install trunk`, `cd apps/cadcraft-web && trunk serve` (needs 8 GB+ RAM).

Keep LICENSE-MIT, LICENSE-APACHE, NOTICE, ATTRIBUTION.md. Remove ArtCraft names and logos (docs/brand) before distributing. AutoCAD and DWG are trademarks of Autodesk.
