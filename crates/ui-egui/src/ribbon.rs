//! LiliCad Ribbon: tabs (Home, Insert, Annotate, Parametric, View, Layout) of command groups, like AutoCAD on Windows.
//! Every button runs an existing engine command through `CadApp::start`.

use egui::{Align2, FontId, Rect, Sense, Stroke, pos2, vec2};

use crate::CadApp;
use crate::icons::{self, Icon};
use crate::palettes::DRAFTING;
use crate::theme::Tokens;

type Tool = (Icon, &'static str, &'static str);

/// Height of the tab row and of the panel row below it.
const TAB_H: f32 = 26.0;
const BODY_H: f32 = 96.0;
pub const RIBBON_H: f32 = TAB_H + BODY_H;
const BIG_W: f32 = 56.0;
const SMALL_W: f32 = 118.0;
const SMALL_H: f32 = 22.0;
const OVF_W: f32 = 36.0;

fn group_w(g: &Group) -> f32 {
    g.big.len() as f32 * BIG_W + g.small.len().div_ceil(3) as f32 * SMALL_W + 6.0
}

struct Group {
    name: &'static str,
    big: &'static [Tool],
    small: &'static [Tool],
}

const LAYERS: Group = Group {
    name: "Layers",
    big: &[(Icon::LayerProps, "ui.dialog.layers", "Layer Properties")],
    small: &[
        (Icon::MakeCurrent, "laymcur", "Make Current"),
        (Icon::LayerMatch, "laymch", "Match Layer"),
        (Icon::LayerPrev, "layerp", "Previous"),
        (Icon::LayerIso, "layiso", "Isolate"),
        (Icon::LayerOff, "layoff", "Turn Off"),
        (Icon::LayerFreeze, "layfrz", "Freeze"),
        (Icon::LayerLock, "laylck", "Lock"),
        (Icon::Unlock, "layulk", "Unlock"),
    ],
};
const NAVIGATE: Group = Group {
    name: "Navigate",
    big: &[(Icon::ZoomExtents, "zoom.extents", "Zoom Extents"), (Icon::ZoomWindow, "zoom.window", "Zoom Window"), (Icon::Pan, "pan", "Pan")],
    small: &[(Icon::Orbit, "3dorbit", "Orbit")],
};
const PALETTES: Group = Group {
    name: "Palettes",
    big: &[(Icon::Properties, "ui.toggle.palettes", "Properties"), (Icon::Blocks, "ui.dialog.blocks", "Blocks")],
    small: &[],
};
const UTILITIES: Group = Group {
    name: "Utilities",
    big: &[(Icon::Measure, "dist", "Distance")],
    small: &[(Icon::Area, "area", "Area"), (Icon::List, "list", "List")],
};
const PLOT: Group = Group {
    name: "Plot",
    big: &[(Icon::Plot, "plot", "Plot"), (Icon::Preview, "preview", "Preview"), (Icon::PageSetup, "pagesetup", "Page Setup")],
    small: &[(Icon::Publish, "publish", "Batch Publish")],
};
const EXCHANGE: Group = Group {
    name: "Import and Export",
    big: &[(Icon::Import, "import", "Import"), (Icon::Export, "export", "Export")],
    small: &[(Icon::Attach, "attach", "Attach"), (Icon::Share, "share", "Share")],
};

fn drafting(name: &str) -> Group {
    // The Tool Sets table owns the draw, modify, block, text and dimension commands.
    let (n, big, small) = DRAFTING.iter().find(|(n, _, _)| *n == name).expect("known tool set group");
    Group { name: n, big, small }
}

fn tab_groups(tab: usize) -> Vec<Group> {
    match tab {
        0 => vec![drafting("Draw"), drafting("Modify"), drafting("Text"), drafting("Dimension"), drafting("Block"), LAYERS],
        1 => vec![drafting("Block"), drafting("Hatch"), EXCHANGE],
        2 => vec![drafting("Text"), drafting("Dimension"), drafting("Leader"), drafting("Table")],
        3 => vec![drafting("Parametric")],
        4 => vec![NAVIGATE, PALETTES, UTILITIES],
        _ => vec![PLOT, EXCHANGE],
    }
}

const TABS: &[&str] = &["Home", "Insert", "Annotate", "Parametric", "View", "Layout"];

fn run(app: &mut CadApp, cmd: &str) {
    app.start(cmd);
}

/// The Ribbon panel, drawn under the Quick Access tool bar.
pub fn show(app: &mut CadApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    let id = egui::Id::new("lilicad_ribbon_tab");
    let mut tab: usize = ui.ctx().data_mut(|d| d.get_persisted(id)).unwrap_or(0);
    let mut clicked: Option<&'static str> = None;
    egui::Panel::top("lilicad_ribbon").exact_size(RIBBON_H).frame(egui::Frame::NONE.fill(t.chrome)).show(ui, |ui| {
        let r = ui.max_rect();
        let p = ui.painter().clone();
        // Tab row.
        let mut x = r.left() + 8.0;
        for (i, name) in TABS.iter().enumerate() {
            let label = crate::i18n::t(name).to_string();
            let w = 16.0 + label.chars().count() as f32 * 7.2;
            let tr = Rect::from_min_size(pos2(x, r.top() + 2.0), vec2(w, TAB_H - 2.0));
            let resp = ui.interact(tr, ui.scope_id().with(("rtab", i)), Sense::click());
            if i == tab {
                p.rect_filled(tr, 0.0, t.panel);
                p.line_segment([tr.left_top(), tr.right_top()], Stroke::new(2.0, t.accent));
            } else if resp.hovered() {
                p.rect_filled(tr, 0.0, t.control_hover.gamma_multiply(0.5));
            }
            p.text(tr.center(), Align2::CENTER_CENTER, label, FontId::proportional(13.0), if i == tab { t.text } else { t.text_dim });
            if resp.clicked() {
                tab = i;
            }
            x += w + 2.0;
        }
        // Panel row.
        let body = Rect::from_min_max(pos2(r.left(), r.top() + TAB_H), r.max);
        p.rect_filled(body, 0.0, t.panel);
        p.line_segment([body.left_bottom(), body.right_bottom()], Stroke::new(1.0, t.border));
        let mut x = body.left() + 6.0;
        let all = tab_groups(tab);
        // Fit as many whole groups as the width allows; the rest go to the overflow panel.
        let total: f32 = all.iter().map(group_w).sum();
        let avail = body.width() - 12.0;
        let reserve = if total > avail { OVF_W } else { 0.0 };
        let mut used = 0.0;
        let mut fit = 0;
        for g in &all {
            if used + group_w(g) > avail - reserve {
                break;
            }
            used += group_w(g);
            fit += 1;
        }
        let hidden: Vec<Group> = all.iter().skip(fit).map(|g| Group { name: g.name, big: g.big, small: g.small }).collect();
        for g in all.into_iter().take(fit) {
            let top = body.top() + 4.0;
            let gx0 = x;
            for (icon, cmd, label) in g.big {
                let br = Rect::from_min_size(pos2(x, top), vec2(BIG_W, BODY_H - 24.0));
                let resp = ui.interact(br, ui.scope_id().with(("rbig", *cmd, g.name)), Sense::click());
                if resp.hovered() {
                    p.rect_filled(br, 3.0, t.control_hover.gamma_multiply(0.6));
                }
                icons::paint(&p, Rect::from_center_size(pos2(br.center().x, br.top() + 20.0), vec2(30.0, 30.0)), *icon, false);
                let text = crate::i18n::t(label).to_string();
                p.text(pos2(br.center().x, br.top() + 50.0), Align2::CENTER_TOP, wrap2(&text), FontId::proportional(11.0), t.text);
                if resp.on_hover_text(text).clicked() {
                    clicked = Some(cmd);
                }
                x += BIG_W;
            }
            if !g.small.is_empty() {
                let cols = g.small.len().div_ceil(3);
                for (i, (icon, cmd, label)) in g.small.iter().enumerate() {
                    let (col, row) = (i / 3, i % 3);
                    let sr = Rect::from_min_size(pos2(x + col as f32 * SMALL_W, top + row as f32 * (SMALL_H + 2.0)), vec2(SMALL_W - 4.0, SMALL_H));
                    let resp = ui.interact(sr, ui.scope_id().with(("rsmall", *cmd, g.name)), Sense::click());
                    if resp.hovered() {
                        p.rect_filled(sr, 3.0, t.control_hover.gamma_multiply(0.6));
                    }
                    icons::paint(&p, Rect::from_center_size(pos2(sr.left() + 13.0, sr.center().y), vec2(18.0, 18.0)), *icon, false);
                    p.text(pos2(sr.left() + 28.0, sr.center().y), Align2::LEFT_CENTER, crate::i18n::t(label).to_string(), FontId::proportional(12.0), t.text);
                    if resp.clicked() {
                        clicked = Some(cmd);
                    }
                }
                x += cols as f32 * SMALL_W;
            }
            // Group caption and divider.
            x += 6.0;
            let name = crate::i18n::t(g.name).to_string();
            p.text(pos2((gx0 + x - 6.0) / 2.0, body.bottom() - 4.0), Align2::CENTER_BOTTOM, name, FontId::proportional(11.0), t.text_dim);
            p.line_segment([pos2(x - 3.0, body.top() + 6.0), pos2(x - 3.0, body.bottom() - 6.0)], Stroke::new(1.0, t.border));
        }
        if !hidden.is_empty() {
            let br = Rect::from_min_size(pos2(body.right() - OVF_W - 2.0, body.top() + 4.0), vec2(OVF_W, BODY_H - 24.0));
            let oid = egui::Id::new("lilicad_ribbon_ovf");
            let mut open: bool = ui.ctx().data_mut(|d| d.get_persisted(oid)).unwrap_or(false);
            let resp = ui.interact(br, ui.scope_id().with("rovf"), Sense::click());
            if open || resp.hovered() {
                p.rect_filled(br, 3.0, t.control_hover.gamma_multiply(0.6));
            }
            p.text(br.center(), Align2::CENTER_CENTER, "\u{00BB}", FontId::proportional(22.0), t.text);
            let _ = resp.clone().on_hover_text("More commands");
            if resp.clicked() {
                open = !open;
            }
            if open {
                let ctx = ui.ctx().clone();
                let area = egui::Area::new(egui::Id::new("lilicad_ribbon_ovf_panel"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(pos2((br.right() - 360.0).max(body.left()), body.bottom()))
                    .show(&ctx, |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.set_max_width(360.0);
                            egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                                for g in &hidden {
                                    ui.label(egui::RichText::new(crate::i18n::t(g.name).to_string()).weak());
                                    ui.horizontal_wrapped(|ui| {
                                        for (_, cmd, label) in g.big.iter().chain(g.small.iter()) {
                                            if ui.button(crate::i18n::t(label).to_string()).clicked() {
                                                clicked = Some(cmd);
                                                open = false;
                                            }
                                        }
                                    });
                                    ui.separator();
                                }
                            });
                        });
                    });
                let outside = ctx.input(|i| i.pointer.any_pressed()) && !area.response.contains_pointer() && !resp.hovered();
                if outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                    open = false;
                }
            }
            ui.ctx().data_mut(|d| d.insert_persisted(oid, open));
        }
    });
    ui.ctx().data_mut(|d| d.insert_persisted(id, tab));
    if let Some(c) = clicked {
        run(app, c);
    }
}

/// Break a label over two lines at the first space when it is long, so large buttons stay narrow.
fn wrap2(label: &str) -> String {
    if label.chars().count() > 8 {
        if let Some(i) = label.find(' ') {
            return format!("{}\n{}", &label[..i], &label[i + 1..]);
        }
    }
    label.to_string()
}
