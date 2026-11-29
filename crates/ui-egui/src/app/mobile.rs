//! Touch-first Android shell. The engine, playback clock, panel drawing and undoable commands
//! remain shared with the desktop. No docking or desktop menu geometry is used on Android.

use egui::{Align2, Color32, Rect, Sense, pos2, vec2};

use crate::dock::PanelKind;
use crate::state::{Mode, Tool};
use crate::{FilmcraftApp, Tokens, panels};

const TOUCH: f32 = 48.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Edit,
    Media,
    Timeline,
    Inspector,
    Export,
}

const PAGES: [(Page, &str); 5] =
    [(Page::Edit, "Edit"), (Page::Media, "Media"), (Page::Timeline, "Tracks"), (Page::Inspector, "Clip"), (Page::Export, "Export")];

fn button(ui: &mut egui::Ui, id: &str, rect: Rect, label: &str, selected: bool, t: Tokens) -> bool {
    let resp = ui.interact(rect, egui::Id::unique(("android", id)), Sense::click());
    let fill = if selected {
        t.accent
    } else if resp.hovered() || resp.is_pointer_button_down_on() {
        t.pressed
    } else {
        t.header_bg
    };
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.rect_filled(rect.shrink(2.0), 7.0, fill);
    painter.text(rect.center(), Align2::CENTER_CENTER, label, Tokens::ui(13.0), if selected { Color32::WHITE } else { t.text });
    resp.clicked()
}

fn horizontal_cells(rect: Rect, count: usize) -> impl Iterator<Item = Rect> {
    let w = rect.width() / count as f32;
    (0..count).map(move |i| Rect::from_min_size(pos2(rect.min.x + i as f32 * w, rect.min.y), vec2(w, rect.height())))
}

/// Use reported egui content bounds, plus conservative fallback insets for Android edge-to-edge
/// surfaces whose host has not supplied system-bar insets yet.
fn safe_area(full: Rect, reported: Rect) -> Rect {
    let landscape = full.width() > full.height();
    let inset = if landscape { 32.0 } else { 8.0 };
    let min = pos2(full.min.x + inset, full.min.y + 26.0);
    let max = pos2(full.max.x - inset, full.max.y - 24.0);
    Rect::from_min_max(min, max).intersect(reported)
}

fn editor_regions(body: Rect) -> (Rect, Rect) {
    if body.width() >= 500.0 && body.height() < 430.0 {
        let x = body.min.x + body.width() * 0.43;
        (Rect::from_min_max(body.min, pos2(x - 3.0, body.max.y)), Rect::from_min_max(pos2(x + 3.0, body.min.y), body.max))
    } else {
        let y = body.min.y + body.height() * 0.43;
        (Rect::from_min_max(body.min, pos2(body.max.x, y - 3.0)), Rect::from_min_max(pos2(body.min.x, y + 3.0), body.max))
    }
}

fn panel(app: &mut FilmcraftApp, ui: &mut egui::Ui, kind: PanelKind, rect: Rect) {
    if rect.width() < 24.0 || rect.height() < 24.0 {
        return;
    }
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("android-panel", kind)).max_rect(rect));
    child.set_clip_rect(ui.clip_rect().intersect(rect));
    if child.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| rect.contains(p))) {
        app.ui.focused = kind;
    }
    panels::show(app, &mut child, kind, rect);
}

fn command(app: &mut FilmcraftApp, ctx: &egui::Context, id: &str) {
    if let Err(e) = crate::menus::invoke(app, ctx, id, serde_json::json!({})) {
        app.ui.status = e;
    }
}

fn timeline(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect, expanded: bool) {
    let t = app.tokens;
    let ctx = ui.ctx().clone();
    let toolbar = Rect::from_min_size(rect.min, vec2(rect.width(), TOUCH));
    let tools = [(Tool::Selection, "Select"), (Tool::Razor, "Cut"), (Tool::Hand, "Pan")];
    let cells: Vec<_> = horizontal_cells(toolbar, 4).collect();
    for ((tool, name), r) in tools.into_iter().zip(cells.iter().copied()) {
        if button(ui, name, r, name, app.ui.tool == tool, t) {
            app.ui.tool = tool;
        }
    }
    if button(ui, "fit", cells[3], "Fit", false, t) {
        app.ui.timeline.fit_pending = true;
    }
    let mut top = toolbar.max.y;
    if expanded && rect.height() >= 210.0 {
        let row = Rect::from_min_size(pos2(rect.min.x, top), vec2(rect.width(), TOUCH));
        let actions = [("Undo", "edit.undo"), ("Redo", "edit.redo"), ("Zoom -", "view.zoomOut"), ("Zoom +", "view.zoomIn")];
        for ((label, id), r) in actions.into_iter().zip(horizontal_cells(row, actions.len())) {
            if button(ui, id, r, label, false, t) {
                app.ui.focused = PanelKind::Timeline;
                command(app, &ctx, id);
            }
        }
        top = row.max.y;
    }
    let content = Rect::from_min_max(pos2(rect.min.x, top), rect.max);
    if content.height() < 104.0 || content.width() < 130.0 {
        ui.painter().text(content.center(), Align2::CENTER_CENTER, "Open Tracks for more space", Tokens::ui(12.0), t.text_dim);
        return;
    }
    app.ui.timeline.header_w = 76.0;
    app.ui.timeline.video_track_h = app.ui.timeline.video_track_h.max(44.0);
    app.ui.timeline.audio_track_h = app.ui.timeline.audio_track_h.max(44.0);
    panel(app, ui, PanelKind::Timeline, content);
}

pub(super) fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, full: Rect) {
    let ctx = ui.ctx().clone();
    let t = app.tokens;
    let safe = safe_area(full, ctx.content_rect());
    if safe.width() < 180.0 || safe.height() < 100.0 {
        return;
    }
    let page_id = egui::Id::unique("android-page");
    let mut page = ctx.data(|d| d.get_temp::<Page>(page_id)).unwrap_or_default();
    let landscape = safe.width() > safe.height() && safe.height() < 430.0;
    let (nav, body) = if landscape {
        let x = safe.min.x + 64.0;
        (Rect::from_min_max(safe.min, pos2(x, safe.max.y)), Rect::from_min_max(pos2(x + 5.0, safe.min.y), safe.max))
    } else {
        let y = safe.max.y - TOUCH;
        (Rect::from_min_max(pos2(safe.min.x, y), safe.max), Rect::from_min_max(safe.min, pos2(safe.max.x, y - 4.0)))
    };
    for (i, (next, name)) in PAGES.into_iter().enumerate() {
        let r = if landscape {
            let h = nav.height() / PAGES.len() as f32;
            Rect::from_min_size(pos2(nav.min.x, nav.min.y + i as f32 * h), vec2(nav.width(), h))
        } else {
            let w = nav.width() / PAGES.len() as f32;
            Rect::from_min_size(pos2(nav.min.x + i as f32 * w, nav.min.y), vec2(w, nav.height()))
        };
        if button(ui, name, r, name, next == page, t) {
            page = next;
            ctx.data_mut(|d| d.insert_temp(page_id, page));
        }
    }
    app.ui.mode = if page == Page::Export { Mode::Export } else { Mode::Edit };
    let mut body = body;
    // Keep command errors visible, without letting the old desktop status bar cover the controls.
    if !app.ui.status.is_empty() {
        let status = Rect::from_min_max(pos2(body.min.x, body.max.y - 22.0), body.max);
        let p = ui.painter().with_clip_rect(status);
        p.rect_filled(status, 3.0, t.header_bg);
        p.text(status.left_center() + vec2(6.0, 0.0), Align2::LEFT_CENTER, &app.ui.status, Tokens::ui(11.0), t.text_dim);
        if ui.interact(status, egui::Id::unique("android-status"), Sense::click()).clicked() {
            app.ui.status.clear();
        }
        body.max.y = status.min.y - 3.0;
    }
    if body.height() < 60.0 {
        return;
    }
    match page {
        Page::Edit => {
            let (preview, tracks) = editor_regions(body);
            panel(app, ui, PanelKind::Program, preview);
            timeline(app, ui, tracks, false);
        }
        Page::Timeline => timeline(app, ui, body, true),
        Page::Media => {
            let id = egui::Id::unique("android-media-source");
            let mut source = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
            let top = Rect::from_min_size(body.min, vec2(body.width(), TOUCH));
            for ((label, value), r) in [("Project", false), ("Source", true)].into_iter().zip(horizontal_cells(top, 2)) {
                if button(ui, label, r, label, source == value, t) {
                    source = value;
                    ctx.data_mut(|d| d.insert_temp(id, source));
                }
            }
            panel(app, ui, if source { PanelKind::Source } else { PanelKind::Project }, Rect::from_min_max(pos2(body.min.x, top.max.y), body.max));
        }
        Page::Inspector => {
            let id = egui::Id::unique("android-inspector");
            let mut kind = ctx.data(|d| d.get_temp::<PanelKind>(id)).unwrap_or(PanelKind::Properties);
            let top = Rect::from_min_size(body.min, vec2(body.width(), TOUCH));
            let options = [("Properties", PanelKind::Properties), ("Effects", PanelKind::Effects), ("Color", PanelKind::LumetriColor)];
            for ((label, value), r) in options.into_iter().zip(horizontal_cells(top, options.len())) {
                if button(ui, label, r, label, kind == value, t) {
                    kind = value;
                    ctx.data_mut(|d| d.insert_temp(id, kind));
                }
            }
            panel(app, ui, kind, Rect::from_min_max(pos2(body.min.x, top.max.y), body.max));
        }
        Page::Export => {
            let mut child = ui.new_child(egui::UiBuilder::new().id_salt("android-export").max_rect(body));
            child.set_clip_rect(ui.clip_rect().intersect(body));
            panels::export_mode::show(app, &mut child, body);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_landscape_and_portrait_regions_do_not_overlap() {
        for (w, h) in [(640.0, 240.0), (360.0, 700.0), (900.0, 520.0)] {
            let full = Rect::from_min_size(egui::Pos2::ZERO, vec2(w, h));
            let (preview, timeline) = editor_regions(full);
            assert!(full.contains_rect(preview) && full.contains_rect(timeline));
            assert!(!preview.intersects(timeline));
            assert!(preview.width() > 0.0 && timeline.height() > 0.0);
        }
    }

    #[test]
    fn safe_area_reserves_system_bar_space() {
        let full = Rect::from_min_size(egui::Pos2::ZERO, vec2(640.0, 320.0));
        let safe = safe_area(full, full);
        assert!(safe.min.y >= 26.0 && safe.max.y <= 296.0);
        assert!(safe.min.x >= 32.0 && safe.max.x <= 608.0);
    }
}
