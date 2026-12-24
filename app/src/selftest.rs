//! `--self-test`: drives the app with scripted mouse and keyboard input, the way a person would,
//! and checks from the app's own state that each part of the core loop works.

use crate::app::dialog::Confirm;
use crate::app::{App, LEFT_W, LibRow, PANEL_RAIL, RIGHT_W, Screen, View, ZOOM_STEP, ZOOM_WHEEL};
use crate::grid::Overlay;
use crate::km::{Lighten, MixModel};
use crate::palette::{Medium, Transparency};
use crate::recent::PictureSettings;
use crate::ui::{Edit, EditKey, Input, Nav, Ui};
use macroquad::prelude::*;
use std::collections::{HashSet, VecDeque};

type CheckFn = Box<dyn FnMut(&App, &Ui, &mut Vec<StepResult>)>;
type UntilFn = Box<dyn Fn(&App) -> bool>;

enum Action {
    Wait(u32),
    WaitUntil(UntilFn, u32),
    Click(&'static str),
    ClickAt(&'static str, Vec2),
    /// Move the mouse over a control without pressing.
    Hover(&'static str),
    /// Move the mouse over a point of a control (0..1 coordinates) without pressing.
    HoverAt(&'static str, Vec2),
    /// Press on a control and keep the button down for `n` frames; the next action lets go.
    Hold(&'static str, u32),
    /// Mouse wheel notches (positive: away from the user) over a point of a control.
    Wheel(&'static str, Vec2, f32),
    /// Tab (bool: with Shift).
    Tab(bool),
    /// Number key 1 (0) or 2 (1), with the character it types into a focused text field.
    ScreenKey(usize, Option<char>),
    Drag(&'static str, Vec2, Vec2, u32),
    SliderTo(&'static str, f32),
    Type(&'static str),
    Backspace(u32),
    /// An editing key in the focused text field (bool: with Shift).
    Key(EditKey, bool),
    /// Clipboard text pasted into the focused text field.
    Paste(&'static str),
    /// A key for lists and menus (arrows, Page Up / Down, Home / End, Delete), with the
    /// edit the same key makes in a focused text field.
    Press(Nav),
    Enter,
    Escape,
    /// `n` clicks in a row at a point of a control (0..1 coordinates): 2 = a double click.
    Clicks(&'static str, Vec2, u32),
    /// A right click at a point of a control (0..1 coordinates).
    RightClickAt(&'static str, Vec2),
    Check(CheckFn),
}

/// What a `Nav` key does in a focused text field (as `ui::KeyEvents` sends both).
fn nav_edit(k: Nav) -> Option<Edit> {
    match k {
        Nav::Up | Nav::Home => Some(Edit::Key(EditKey::Home, false)),
        Nav::Down | Nav::End => Some(Edit::Key(EditKey::End, false)),
        Nav::Delete => Some(Edit::Key(EditKey::Delete, false)),
        Nav::PageUp | Nav::PageDown => None,
    }
}

/// Name of the colour on row `row` of the colour library list.
fn lib_name(app: &App, row: Option<usize>) -> String {
    match row.and_then(|c| app.library_rows().into_iter().nth(c)) {
        Some(LibRow::Colour { colour, .. }) => colour.name,
        Some(LibRow::Header(h, _)) => format!("header {h}"),
        None => "-".into(),
    }
}

/// Rows the colour library list shows at a time (its rect over the row height).
fn lib_visible(ui: &Ui) -> usize {
    ui.rects.get("lib_rows").map_or(0, |r| (r.h / 28.0).round() as usize)
}

/// File name of the picture `main` writes to the temp folder and puts in the recent list.
pub const RECENT_PICTURE: &str = "palettecraft-selftest.png";

pub struct StepResult {
    pub step: String,
    pub passed: bool,
    pub detail: String,
}

pub struct SelfTest {
    queue: VecDeque<Action>,
    mouse: Vec2,
    /// Frames still to emit for the action being executed.
    pending: VecDeque<Input>,
    pub results: Vec<StepResult>,
    pub frames: u32,
}

fn res(r: &mut Vec<StepResult>, step: &str, passed: bool, detail: String) {
    r.push(StepResult { step: step.into(), passed, detail });
}

fn centre(ui: &Ui, id: &str) -> Option<Vec2> {
    ui.rects.get(id).map(|r| r.center())
}

impl SelfTest {
    pub fn new() -> Self {
        use Action::*;
        let mut q: VecDeque<Action> = VecDeque::new();
        let start_dims = std::rc::Rc::new(std::cell::Cell::new((0u32, 0u32)));
        q.push_back(Wait(6));

        // Value study: greyscale with the chosen number of levels.
        q.push_back(Click("view_values"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let total: f32 = app.values.as_ref().map(|v| v.share.iter().sum()).unwrap_or(0.0);
            res(r, "value_shares", (total - 1.0).abs() < 0.01, format!("value box percentages add up to {:.1}% of the picture", total * 100.0));
            let greys: HashSet<u8> = app.display_rgba.chunks(4).map(|p| p[0]).collect();
            let grey_only = app.display_rgba.chunks(4).all(|p| p[0] == p[1] && p[1] == p[2]);
            let ok = app.view == View::Values && grey_only && greys.len() == app.value_levels as usize;
            res(r, "values", ok, format!("value view shows {} grey levels (asked for {})", greys.len(), app.value_levels));
        })));

        // Move: drag a crop frame on the picture and apply it.
        let d0 = start_dims.clone();
        q.push_back(Check(Box::new(move |app, _ui, _r| {
            if let Some(img) = &app.img {
                d0.set(img.work.dimensions());
            }
        })));
        q.push_back(Click("crop_start"));
        q.push_back(Wait(2));
        // The crop frame starts at 10%..90%; pull its bottom-right handle in to 70%.
        q.push_back(Drag("canvas_image", vec2(0.9, 0.9), vec2(0.7, 0.7), 14));
        q.push_back(Wait(1));
        q.push_back(Click("crop_apply"));
        q.push_back(Wait(3));
        let d1 = start_dims.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let (w0, h0) = d1.get();
            let Some(img) = &app.img else {
                res(r, "move", false, "no picture loaded".into());
                return;
            };
            let (w1, h1) = img.work.dimensions();
            let crop = img.crop.unwrap_or((0, 0, 0, 0));
            let fx = crop.2 as f32 / img.original.width() as f32;
            let fy = crop.3 as f32 / img.original.height() as f32;
            let ok = img.crop.is_some() && (fx - 0.6).abs() < 0.05 && (fy - 0.6).abs() < 0.05 && !app.cropping;
            res(
                r,
                "move",
                ok,
                format!("dragged a crop frame over the picture: {w0}x{h0} became {w1}x{h1} ({:.0}% x {:.0}% of the original)", fx * 100.0, fy * 100.0),
            );
        })));

        // Act: colour levels and Kubelka-Munk recipes for each of them.
        q.push_back(SliderTo("colour_levels", (10.0 - 2.0) / (24.0 - 2.0)));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let n = app.colours.as_ref().map(|c| c.lab.len()).unwrap_or(0);
            let des: Vec<f32> = app.recipes.iter().flatten().map(|rc| rc.de).collect();
            let mean = des.iter().sum::<f32>() / des.len().max(1) as f32;
            let ok = app.view == View::Colours && n == 10 && des.len() == n && mean < 15.0;
            res(r, "act", ok, format!("{n} colour levels, {} Kubelka-Munk recipes from the palette, mean colour difference dE {:.1}", des.len(), mean));
            // Physical sanity: in the starter watercolor palette blue + yellow mixes to a green.
            if let Some(m) = &app.mixer {
                let blue = app.current_palette().and_then(|p| p.paints.iter().position(|x| x.name == "Cobalt Blue"));
                let yellow = app.current_palette().and_then(|p| p.paints.iter().position(|x| x.name == "Lemon Yellow"));
                if let (Some(b), Some(y)) = (blue, yellow) {
                    let mix = m.mix_srgb(&[(b, 1), (y, 1)], Lighten::None);
                    let h = crate::colour::hue_deg(crate::colour::srgb8_to_lab(mix));
                    res(r, "mixing", (100.0..200.0).contains(&h), format!("Cobalt Blue + Lemon Yellow mix to {:?}, hue {:.0} degrees (green)", mix, h));
                }
            }
        })));

        // Palette mixes: the colour levels in the colours their recipes mix from the palette.
        q.push_back(Click("view_mixes"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let mut shown: Vec<[u8; 3]> = app.display_rgba.chunks(4).map(|p| [p[0], p[1], p[2]]).collect();
            shown.sort();
            shown.dedup();
            let mut mixes: Vec<[u8; 3]> = app.recipes.iter().flatten().map(|rc| rc.srgb).collect();
            mixes.sort();
            mixes.dedup();
            let mut levels = app.colours.as_ref().map(|c| c.srgb.clone()).unwrap_or_default();
            levels.sort();
            let ok = app.view == View::Mixes && !mixes.is_empty() && shown == mixes && mixes != levels && ui.hud.contains("level_strip");
            res(r, "view_mixes", ok, format!("Palette mixes shows the picture in the {} colours the recipes mix ({} colours on screen)", mixes.len(), shown.len()));
        })));
        q.push_back(Click("view_colours"));
        q.push_back(Wait(1));

        // Mixing model: recipes are spectral by default; switch to RGB and back.
        q.push_back(Check(Box::new(|app, _ui, r| {
            let model = app.mixer.as_ref().map(|m| m.model);
            res(r, "spectral_default", model == Some(MixModel::Spectral), format!("recipes are worked out with {:?} Kubelka-Munk", model));
        })));
        q.push_back(Hover("mix_model_tip"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|_app, ui, r| {
            let tip = ui.tooltip_text().unwrap_or_default();
            let ok = tip.contains("Spectral:") && tip.contains("31 wavelengths") && tip.contains("RGB:");
            res(r, "mix_model_tooltip", ok, format!("hovering the mixing model explains it: \"{}\"", tip.lines().nth(1).unwrap_or("no tooltip")));
        })));
        q.push_back(Click("mix_model_1"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.mix_model == MixModel::Rgb && app.mixer.as_ref().is_some_and(|m| m.model == MixModel::Rgb) && app.recipes_done();
            let mean = app.recipes.iter().flatten().map(|rc| rc.de).sum::<f32>() / app.recipes.len().max(1) as f32;
            res(r, "mix_model_rgb", ok, format!("RGB model chosen: {} recipes worked out again, mean dE {:.1}", app.recipes.len(), mean));
        })));
        q.push_back(Click("mix_model_0"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let mean = app.recipes.iter().flatten().map(|rc| rc.de).sum::<f32>() / app.recipes.len().max(1) as f32;
            // Spectral mixing neutralises complementaries: Crimson + Phthalo Green is a grey.
            let mut detail = format!("spectral model chosen again: {} recipes, mean dE {:.1}", app.recipes.len(), mean);
            let mut ok = app.mixer.as_ref().is_some_and(|m| m.model == MixModel::Spectral) && app.recipes_done();
            if let (Some(m), Some(p)) = (&app.mixer, app.current_palette()) {
                let a = p.paints.iter().position(|x| x.name == "Crimson");
                let b = p.paints.iter().position(|x| x.name == "Phthalo Green");
                if let (Some(a), Some(b)) = (a, b) {
                    let mix = m.mix_srgb(&[(a, 1), (b, 1)], Lighten::None);
                    let lab = crate::colour::srgb8_to_lab(mix);
                    let chroma = (lab[1] * lab[1] + lab[2] * lab[2]).sqrt();
                    ok &= chroma < 6.0;
                    detail += &format!("; Crimson + Phthalo Green mix to {mix:?}, a near-neutral grey (chroma {chroma:.1})");
                }
            }
            res(r, "mix_model_spectral", ok, detail);
        })));

        // Glazing: recipes become layers (a first wash, then transparent glazes); then back to mixing.
        q.push_back(Hover("method_tip"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|_app, ui, r| {
            let tip = ui.tooltip_text().unwrap_or_default();
            let ok = ui.hud.contains("method") && tip.contains("Mix:") && tip.contains("Glaze:") && tip.contains("first wash");
            res(r, "method_tooltip", ok, format!("the Mix / Glaze switch is drawn and explains itself: \"{}\"", tip.lines().nth(2).unwrap_or("no tooltip")));
        })));
        q.push_back(Click("method_1"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let (Some(m), Some(p)) = (&app.mixer, app.current_palette()) else {
                res(r, "glaze", false, "no palette or mixer".into());
                return;
            };
            let recipes: Vec<_> = app.recipes.iter().flatten().collect();
            let glazed: Vec<_> = recipes.iter().filter(|rc| !rc.glazes.is_empty()).collect();
            let all_transparent = glazed.iter().all(|rc| rc.glazes.iter().all(|&(g, _)| p.paints[g].transparency != Transparency::Opaque));
            let within = recipes.iter().all(|rc| rc.parts.len() + rc.glazes.len() <= app.max_paints as usize);
            let consistent = recipes.iter().all(|rc| m.stages(rc).last() == Some(&rc.srgb));
            let example = glazed.first().map(|rc| format!("{} ({})", m.describe_parts(rc), m.describe_lighten(rc))).unwrap_or_default();
            let mean = recipes.iter().map(|rc| rc.de).sum::<f32>() / recipes.len().max(1) as f32;
            let ok = app.method == crate::km::Method::Glaze
                && m.method == crate::km::Method::Glaze
                && app.recipes_done()
                && !glazed.is_empty()
                && all_transparent
                && within
                && consistent
                && example.contains(", then ");
            res(
                r,
                "glaze",
                ok,
                format!(
                    "Glaze chosen: {} recipes, {} with glazes (only transparent or half-transparent paints, at most {} paints, colour = its layers), mean dE {mean:.1}; e.g. {example}",
                    recipes.len(),
                    glazed.len(),
                    app.max_paints
                ),
            );
        })));
        q.push_back(Click("method_0"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.method == crate::km::Method::Mix && app.recipes_done() && app.recipes.iter().flatten().all(|rc| rc.glazes.is_empty());
            res(r, "glaze_off", ok, "Mix chosen again: every recipe is a mixture, no glazes".into());
        })));

        // Pick a spot on the original picture.
        q.push_back(Click("view_original"));
        q.push_back(Wait(2));
        q.push_back(ClickAt("canvas_image", vec2(0.5, 0.45)));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.picked.as_ref().is_some_and(|p| p.recipe.is_some());
            let detail = match &app.picked {
                Some(p) => format!(
                    "clicked spot {:?} got a recipe: {}",
                    p.srgb,
                    p.recipe.as_ref().zip(app.mixer.as_ref()).map(|(rc, m)| m.describe_parts(rc)).unwrap_or_default()
                ),
                None => "no spot picked".into(),
            };
            res(r, "pick", ok, detail);
        })));
        // Hovering the match label ("good (dE 4.2)") explains what the words and dE mean.
        q.push_back(Hover("picked_match"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let tip = ui.tooltip_text().unwrap_or_default();
            let label = app.picked.as_ref().and_then(|p| p.recipe.as_ref()).map(|rc| crate::km::match_label(rc.de)).unwrap_or("-");
            let ok = ui.hud.contains("picked_match")
                && tip.contains(&format!("Colour match: {label}"))
                && ["excellent", "good", "close", "rough", "delta E"].iter().all(|w| tip.contains(w));
            let first = tip.lines().next().unwrap_or("no tooltip");
            res(r, "match_tooltip", ok, format!("hovering the clicked spot's match label shows the dE explanation: \"{first}\""));
        })));

        // Overlays.
        q.push_back(Click("overlay_fib"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.overlay.kind == Overlay::Fibonacci && app.overlay_segments > 20;
            res(r, "overlay_fibonacci", ok, format!("Fibonacci spiral drawn with {} line segments", app.overlay_segments));
        })));
        q.push_back(Click("overlay_golden"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.overlay.kind == Overlay::Golden && app.overlay_segments == 4;
            res(r, "overlay_golden", ok, format!("golden ratio grid drawn with {} lines at 38.2% and 61.8%", app.overlay_segments));
        })));
        q.push_back(Click("overlay_grid"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.overlay.kind == Overlay::Grid && app.overlay_segments >= 4;
            res(r, "overlay_grid", ok, format!("grid drawn with {} lines", app.overlay_segments));
        })));
        q.push_back(Click("overlay_thirds"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let need = ["value_scale", "value_scale_caption", "value_levels_label", "colour_levels_label", "palette", "picked", "recipes", "overlay"];
            let missing: Vec<&str> = need.iter().copied().filter(|n| !ui.hud.contains(*n)).collect();
            let ok = missing.is_empty() && app.overlay.kind == Overlay::Thirds;
            let detail = if ok {
                "value scale, level counts, palette, clicked-spot recipe, recipe list and rule-of-thirds overlay are drawn".into()
            } else {
                format!("missing on screen: {}", missing.join(", "))
            };
            res(r, "hud", ok, detail);
        })));

        // Contours: line drawing of the picture, then the same lines over the original.
        q.push_back(Click("view_contours"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let share = app.contours.as_ref().map(|e| e.iter().filter(|&&b| b).count() as f32 / e.len().max(1) as f32).unwrap_or(0.0);
            let tones: HashSet<[u8; 3]> = app.display_rgba.chunks(4).map(|p| [p[0], p[1], p[2]]).collect();
            let ok = app.view == View::Contours && (0.005..0.3).contains(&share) && tones.len() == 2 && ui.hud.contains("contour_detail_label");
            res(r, "contours", ok, format!("contour view draws lines on paper: {:.1}% of the pixels are lines (detail {})", share * 100.0, app.contour_detail));
        })));
        q.push_back(Click("contours_on_top"));
        q.push_back(Click("view_original"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let Some((img, edge)) = app.img.as_ref().zip(app.contours.as_ref()) else {
                res(r, "contours_on_top", false, "no contour map".into());
                return;
            };
            let changed = img
                .work
                .pixels()
                .zip(app.display_rgba.chunks(4))
                .zip(edge)
                .filter(|((p, d), e)| **e && p.0 != [d[0], d[1], d[2]])
                .count();
            let ok = app.contours_on_top && app.view == View::Original && changed > 0;
            res(r, "contours_on_top", ok, format!("contour lines drawn over the original picture ({changed} pixels)"));
        })));

        // Export the reference brochure (saved to a temporary file in test mode).
        q.push_back(Check(Box::new(|app, _ui, _r| {
            if let Some(p) = &app.export_path_override {
                let _ = std::fs::remove_file(p);
            }
        })));
        q.push_back(Click("export_pdf"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let Some(path) = &app.export_path_override else {
                res(r, "export_pdf", false, "no export path".into());
                return;
            };
            let bytes = std::fs::read(path).unwrap_or_default();
            let text = String::from_utf8_lossy(&bytes);
            let pages = text.matches("/Type /Page ").count();
            let images = text.matches("/Subtype /Image").count();
            let legend = ["(Match rating \\(dE\\))", "(excellent)", "(good)", "(close)", "(rough)"].iter().all(|s| text.contains(s));
            let ok = bytes.starts_with(b"%PDF-") && text.trim_end().ends_with("%%EOF") && pages >= 4 && images == 5 && legend && text.contains("(MIX - PALETTE MIXES)");
            res(
                r,
                "export_pdf",
                ok,
                format!(
                    "Export PDF wrote a {} KB brochure with {pages} pages and {images} pictures (original, values, contours, colour levels, palette mixes){}",
                    bytes.len() / 1024,
                    if legend { ", ending with the match rating legend" } else { ", but the match rating legend is missing" }
                ),
            );
        })));
        // The brochure in glazing mode lists the layered recipes; then back to mixing.
        q.push_back(Click("method_1"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));
        q.push_back(Check(Box::new(|app, _ui, _r| {
            if let Some(p) = &app.export_path_override {
                let _ = std::fs::remove_file(p);
            }
        })));
        q.push_back(Click("export_pdf"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let bytes = app.export_path_override.as_ref().and_then(|p| std::fs::read(p).ok()).unwrap_or_default();
            let text = String::from_utf8_lossy(&bytes);
            let wanted = ["(Glazing recipes)", "(Method)", "(glazing: transparent layers over a first layer)", "(Layers)", ", then "];
            let missing: Vec<&str> = wanted.iter().copied().filter(|s| !text.contains(s)).collect();
            let ok = bytes.starts_with(b"%PDF-") && missing.is_empty();
            let detail = if missing.is_empty() {
                format!("Export PDF in Glaze mode: {} KB brochure with a \"Glazing recipes\" page and the method in its settings", bytes.len() / 1024)
            } else {
                format!("Export PDF in Glaze mode is missing {missing:?}")
            };
            res(r, "export_pdf_glaze", ok, detail);
        })));
        q.push_back(Click("method_0"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));

        // Palettes: create an acrylic palette and type in a paint.
        let count = std::rc::Rc::new(std::cell::Cell::new(0usize));
        q.push_back(Click("tab_palettes"));
        q.push_back(Wait(2));
        let c0 = count.clone();
        q.push_back(Check(Box::new(move |app, _ui, _r| c0.set(app.store.palettes.len()))));
        q.push_back(Click("new_palette_1"));
        q.push_back(Wait(2));
        q.push_back(Click("lib_row_0"));
        q.push_back(Wait(2));
        q.push_back(Click("add_paint"));
        q.push_back(Wait(2));
        q.push_back(Click("paint_name"));
        q.push_back(Backspace(9));
        q.push_back(Type("Crimson"));
        q.push_back(Click("paint_code"));
        q.push_back(Backspace(1));
        q.push_back(Type("PR206"));
        q.push_back(Click("paint_transparency_0"));
        q.push_back(Wait(2));
        let c1 = count.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let new = app.store.palettes.last();
            let ok = app.screen == Screen::Palettes
                && app.store.palettes.len() == c1.get() + 1
                && new.is_some_and(|p| {
                    p.medium == Medium::Acrylic
                        && p.paints.len() == 2
                        && p.paints[1].name == "Crimson"
                        && p.paints[1].pigment == "PR206"
                        && p.paints[1].transparency == Transparency::Transparent
                });
            let detail = match new {
                Some(p) => format!(
                    "created \"{}\" ({}) with paints: {}",
                    p.name,
                    p.medium.label(),
                    p.paints.iter().map(|x| format!("{} {} {}", x.name, x.pigment, x.transparency.label())).collect::<Vec<_>>().join("; ")
                ),
                None => "no palette".into(),
            };
            res(r, "palette", ok, detail);
        })));

        // Colour library: save the paint to the artist's own library, edit it, add another,
        // filter by brand and use, group, add one to the palette, delete one.
        q.push_back(Click("save_to_library"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let c = app.store.library.first();
            let ok = app.store.library.len() == 1
                && app.lib_edit == Some(0)
                && ui.hud.contains("lib_colour_editor")
                && app.lib_unsaved == Some(0)
                && c.is_some_and(|c| c.name == "Crimson" && c.pigment == "PR206" && c.brand == crate::palette::DEFAULT_BRAND && c.uses == vec![Medium::Acrylic]);
            let detail = c.map(|c| format!("\"Save to my colour library\" kept {} {} (brand \"{}\", for {}) and opened it in the editor", c.name, c.pigment, c.brand, c.uses_label())).unwrap_or("nothing saved".into());
            res(r, "library_save", ok, detail);
        })));
        q.push_back(Click("libc_name"));
        q.push_back(Backspace(7));
        q.push_back(Type("Opera Rose"));
        q.push_back(Click("libc_code"));
        q.push_back(Backspace(5));
        q.push_back(Type("PR122"));
        q.push_back(Click("libc_brand"));
        q.push_back(Backspace(10));
        q.push_back(Type("Test Brand"));
        q.push_back(Click("libc_use_0"));
        q.push_back(Click("libc_transparency_1"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let c = &app.store.library[0];
            let in_palette = app.store.palettes.last().and_then(|p| p.paints.get(1));
            let followed = in_palette.is_some_and(|x| x.is_colour(c) && x.name == "Opera Rose" && x.brand == "Test Brand");
            let ok = c.name == "Opera Rose"
                && c.pigment == "PR122"
                && c.brand == "Test Brand"
                && c.uses == vec![Medium::Watercolor, Medium::Acrylic]
                && c.transparency == Transparency::HalfTransparent
                && followed;
            res(
                r,
                "library_edit",
                ok,
                format!(
                    "edited to {} {} by \"{}\", {}, for {}; the palette's paint it was saved from changed with it ({} by \"{}\")",
                    c.name,
                    c.pigment,
                    c.brand,
                    c.transparency.label(),
                    c.uses_label(),
                    in_palette.map(|x| x.title()).unwrap_or_default(),
                    in_palette.map(|x| x.brand.as_str()).unwrap_or_default()
                ),
            );
        })));
        q.push_back(Click("lib_new"));
        q.push_back(Wait(2));
        q.push_back(Click("libc_save"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let c = app.store.library.get(1);
            let ok = app.store.library.len() == 2
                && app.lib_edit.is_none()
                && app.lib_unsaved.is_none()
                && c.is_some_and(|c| c.brand == "Test Brand" && c.uses == vec![Medium::Acrylic]);
            let detail = c.map(|c| format!("\"+ New colour\" added \"{}\" (brand \"{}\" from the last edit, for {}); Save kept it and closed the editor", c.name, c.brand, c.uses_label())).unwrap_or("no new colour".into());
            res(r, "library_new", ok, detail);
        })));
        // "+ New colour" can be cancelled: Cancel and Save replace Delete and Done until saved
        q.push_back(Click("lib_new"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.store.library.len() == 3
                && app.lib_unsaved == Some(2)
                && ui.rects.contains_key("libc_cancel")
                && ui.rects.contains_key("libc_save")
                && !ui.rects.contains_key("libc_delete");
            res(r, "library_new_offers_cancel", ok, "a colour just added shows Cancel and Save instead of Delete and Done".into());
        })));
        q.push_back(Click("libc_cancel"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.store.library.len() == 2 && app.lib_edit.is_none() && app.lib_unsaved.is_none();
            res(r, "library_cancel", ok, format!("Cancel took the new colour out again ({} colours in your library)", app.store.library.len()));
        })));
        q.push_back(Click("lib_brand"));
        q.push_back(Wait(1));
        q.push_back(Click("lib_brand#1"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let rows = app.library_rows();
            let colours: Vec<_> = rows.iter().filter_map(|x| if let crate::app::LibRow::Colour { custom, colour } = x { Some((custom, colour)) } else { None }).collect();
            let ok = app.lib_brand.as_deref() == Some("Test Brand") && colours.len() == 2 && colours.iter().all(|(c, _)| c.is_some());
            let names: Vec<&str> = colours.iter().map(|(_, c)| c.name.as_str()).collect();
            res(r, "library_brand_filter", ok, format!("brand filter \"Test Brand\" lists {} colours: {}", colours.len(), names.join(", ")));
        })));
        q.push_back(Click("lib_brand"));
        q.push_back(Wait(1));
        q.push_back(Click("lib_brand#0"));
        q.push_back(Click("lib_use_3"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let rows = app.library_rows();
            let colours: Vec<_> = rows.iter().filter_map(|x| if let crate::app::LibRow::Colour { custom, colour } = x { Some((custom, colour)) } else { None }).collect();
            let ok = app.lib_brand.is_none()
                && app.lib_use == Some(Medium::Oil)
                && colours.iter().all(|(_, c)| c.has_use(Medium::Oil))
                && colours.iter().all(|(c, _)| c.is_none())
                && colours.len() == crate::palette::LIBRARY.len();
            res(r, "library_use_filter", ok, format!("use filter Oil lists {} colours, all for oil (your two watercolor/acrylic colours are hidden)", colours.len()));
        })));
        q.push_back(Click("lib_use_0"));
        q.push_back(Click("lib_group_1"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let headers: Vec<String> = app.library_rows().iter().filter_map(|x| if let crate::app::LibRow::Header(h, n) = x { Some(format!("{h} ({n})")) } else { None }).collect();
            let want = [format!("Acrylic (1)"), format!("Watercolor + Acrylic (1)"), format!("Any paint ({})", crate::palette::LIBRARY.len())];
            let ok = app.lib_group == crate::app::LibGroup::Use && headers == want;
            res(r, "library_group", ok, format!("grouped by use: {}", headers.join(", ")));
        })));
        q.push_back(Click("lib_group_0"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let headers: Vec<String> = app.library_rows().iter().filter_map(|x| if let crate::app::LibRow::Header(h, _) = x { Some(h.clone()) } else { None }).collect();
            // only the artist's own colours have an Edit button; general ones are fixed
            let ok = headers == ["Test Brand", "General"] && ui.rects.contains_key("lib_edit_0") && ui.rects.contains_key("lib_edit_1") && !ui.rects.contains_key("lib_edit_2") && ui.rects.contains_key("lib_row_2");
            res(r, "library_fixed_general", ok, format!("grouped by brand: {}; Edit only on your own colours, not on the general ones", headers.join(", ")));
        })));
        // Opera Rose is in the palette already (it was saved from it): not added twice
        q.push_back(Click("lib_edit_0"));
        q.push_back(Wait(2));
        q.push_back(Click("libc_add"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let p = app.store.palettes.last();
            let n = p.map_or(0, |p| p.paints.iter().filter(|x| x.name == "Opera Rose").count());
            let ok = app.lib_edit == Some(0) && n == 1 && p.is_some_and(|p| p.paints.len() == 2);
            res(r, "library_no_duplicate", ok, format!("Edit opened Opera Rose; \"Add to palette\" did not add it again (in the palette {n} time(s))"));
        })));
        // the other colour of the library is added; then editing Opera Rose's colour changes
        // the palette's copy too
        q.push_back(Click("lib_edit_1"));
        q.push_back(Wait(2));
        q.push_back(Click("libc_add"));
        q.push_back(Wait(2));
        q.push_back(Click("libc_add"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let p = app.store.palettes.last();
            let last = p.and_then(|p| p.paints.last());
            let ok = p.is_some_and(|p| p.paints.len() == 3) && last.is_some_and(|x| x.name == "New colour" && x.brand == "Test Brand");
            res(r, "library_to_palette", ok, format!("\"Add to palette\" added {} (a second click did not add it again)", last.map(|x| x.title()).unwrap_or_default()));
        })));
        q.push_back(Click("lib_edit_0"));
        q.push_back(Wait(2));
        q.push_back(SliderTo("libc_rgb_0", 0.0));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let c = &app.store.library[0];
            let copy = app.store.palettes.last().and_then(|p| p.paints.iter().find(|x| x.is_colour(c)));
            let ok = c.color[0] == 0 && copy.is_some_and(|x| x.color == c.color);
            res(r, "library_edit_updates_palettes", ok, format!("red of Opera Rose set to {}; the palette's copy has {:?}", c.color[0], copy.map(|x| x.color)));
        })));
        q.push_back(Click("libc_delete"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.dialog.as_ref().is_some_and(|d| d.confirm == Some(Confirm::DeleteLibColour(0)) && d.lines.iter().any(|(l, _)| l.contains("taken out of the palette")))
                && ui.rects.contains_key("dialog_confirm")
                && app.store.library.len() == 2;
            res(r, "library_delete_asks", ok, "Delete on a library colour asks first (Cancel / Export first... / Yes, delete it); nothing deleted yet".into());
        })));
        q.push_back(Click("dialog_confirm"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let p = app.store.palettes.last();
            let gone = p.is_some_and(|p| p.paints.len() == 2 && !p.paints.iter().any(|x| x.name == "Opera Rose"));
            let ok = app.store.library.len() == 1 && app.store.library[0].name == "New colour" && app.lib_edit.is_none() && gone;
            res(r, "library_delete", ok, format!("Delete, then \"Yes, delete it\" removed Opera Rose from the library ({} left) and from the palette ({} paints left)", app.store.library.len(), p.map_or(0, |p| p.paints.len())));
        })));
        // text fields: cursor keys, selection, cut and paste
        q.push_back(Click("lib_search"));
        q.push_back(Type("rose"));
        q.push_back(Key(EditKey::Left, false));
        q.push_back(Key(EditKey::Left, false));
        q.push_back(Type("X"));
        q.push_back(Key(EditKey::Home, false));
        q.push_back(Key(EditKey::Delete, false));
        q.push_back(Key(EditKey::WordRight, true));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.lib_search == "oXse";
            res(r, "text_cursor", ok, format!("typed \"rose\", Left twice, \"X\", Home, Delete: \"{}\"", app.lib_search));
        })));
        q.push_back(Key(EditKey::Cut, false));
        q.push_back(Paste("Opera\nRose"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.lib_search == "Opera Rose" && ui.copied.as_deref() == Some("oXse");
            res(r, "text_cut_paste", ok, format!("Shift+word right and Cut took the text out, Paste of two lines gave \"{}\"", app.lib_search));
        })));
        q.push_back(Key(EditKey::SelectAll, false));
        q.push_back(Key(EditKey::Backspace, false));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.lib_search.is_empty();
            res(r, "text_select_all", ok, "Select all and Backspace emptied the search field".into());
        })));

        // Mouse in text fields: a double click selects a word, a triple click all of the text;
        // the right button opens a menu with Cut, Copy, Paste and Select all.
        q.push_back(Type("Burnt Sienna"));
        q.push_back(Clicks("lib_search", vec2(0.1, 0.5), 2));
        q.push_back(Type("X"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.lib_search == "X Sienna";
            res(r, "text_double_click", ok, format!("in \"Burnt Sienna\" a double click on the first word selected it, typing X replaced it: \"{}\"", app.lib_search));
        })));
        q.push_back(Clicks("lib_search", vec2(0.1, 0.5), 3));
        q.push_back(Type("Lemon Yellow"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.lib_search == "Lemon Yellow";
            res(r, "text_triple_click", ok, format!("a triple click selected all of the text, typing replaced it: \"{}\"", app.lib_search));
        })));
        // wait out the double click time, so the next click is a single one
        q.push_back(Wait(40));
        q.push_back(Clicks("lib_search", vec2(0.1, 0.5), 2));
        q.push_back(RightClickAt("lib_search", vec2(0.1, 0.5)));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|_app, ui, r| {
            let items = (0..4).all(|i| ui.rects.contains_key(&format!("lib_search_menu#{i}")));
            let ok = items && ui.focus.as_deref() == Some("lib_search");
            res(r, "text_menu_opens", ok, "a right click on the selected word opened the field's menu (Cut, Copy, Paste, Select all)".into());
        })));
        q.push_back(Click("lib_search_menu#0"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.lib_search == " Yellow" && ui.copied.as_deref() == Some("Lemon") && ui.focus.as_deref() == Some("lib_search");
            res(r, "text_menu_cut", ok, format!("Cut in the menu took \"{}\" out: \"{}\"", ui.copied.as_deref().unwrap_or(""), app.lib_search));
        })));
        q.push_back(RightClickAt("lib_search", vec2(0.95, 0.5)));
        q.push_back(Wait(1));
        q.push_back(Click("lib_search_menu#2"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.lib_search == " YellowLemon";
            res(r, "text_menu_paste", ok, format!("a right click after the text and Paste put it at the end: \"{}\"", app.lib_search));
        })));
        // the menu with the keyboard: Down passes over Cut and Copy (greyed out, nothing is
        // selected) to Paste, Down again to Select all, Enter
        q.push_back(RightClickAt("lib_search", vec2(0.95, 0.5)));
        q.push_back(Wait(1));
        q.push_back(Press(Nav::Down));
        q.push_back(Press(Nav::Down));
        q.push_back(Enter);
        q.push_back(Wait(1));
        q.push_back(Key(EditKey::Backspace, false));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.lib_search.is_empty() && ui.focus.as_deref() == Some("lib_search") && !ui.rects.contains_key("lib_search_menu#0");
            res(r, "text_menu_keys", ok, "in the menu, Down twice passed the greyed-out Cut and Copy to Select all, Enter chose it, Backspace emptied the field".into());
        })));

        // Keyboard in the colour library: Down in the search field goes on to the first
        // colour, Down moves on, Enter adds the colour to the palette.
        let paints = std::rc::Rc::new(std::cell::Cell::new(0usize));
        let p0 = paints.clone();
        q.push_back(Check(Box::new(move |app, _ui, _r| p0.set(app.store.palettes.last().map_or(0, |p| p.paints.len())))));
        q.push_back(Type("cobalt"));
        q.push_back(Wait(1));
        q.push_back(Press(Nav::Down));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let name = lib_name(app, app.lib_cursor);
            let ok = ui.focus.is_none() && ui.list_focus.as_deref() == Some("lib_rows") && name == "Cobalt Blue";
            res(r, "keys_search_to_list", ok, format!("typed \"cobalt\" in the search field and pressed Down: the cursor went on to {name} in the list"));
        })));
        q.push_back(Press(Nav::Down));
        q.push_back(Enter);
        q.push_back(Wait(2));
        let p1 = paints.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let p = app.store.palettes.last();
            let last = p.and_then(|p| p.paints.last()).map(|x| x.name.clone()).unwrap_or_default();
            let ok = lib_name(app, app.lib_cursor) == "Cobalt Teal" && last == "Cobalt Teal" && p.is_some_and(|p| p.paints.len() == p1.get() + 1);
            res(r, "keys_library_enter", ok, format!("Down moved the cursor to the next colour, Enter added it to the palette: {last}"));
        })));
        q.push_back(Click("lib_search"));
        q.push_back(Key(EditKey::SelectAll, false));
        q.push_back(Key(EditKey::Backspace, false));
        q.push_back(Escape);
        q.push_back(Wait(1));
        // Menus with the keyboard: the brand filter opens on its current choice; Down and
        // Enter pick the next brand, Escape closes it without a change, Home picks the first.
        q.push_back(Click("lib_brand"));
        q.push_back(Wait(1));
        q.push_back(Press(Nav::Down));
        q.push_back(Enter);
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.lib_brand.as_deref() == Some("Test Brand") && !ui.rects.contains_key("lib_brand#0") && ui.focus.is_none();
            res(r, "keys_menu_pick", ok, format!("brand menu: Down and Enter picked \"{}\" and closed the menu", app.lib_brand.as_deref().unwrap_or("All brands")));
        })));
        q.push_back(Click("lib_brand"));
        q.push_back(Wait(1));
        q.push_back(Press(Nav::Up));
        q.push_back(Wait(1));
        q.push_back(Escape);
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.lib_brand.as_deref() == Some("Test Brand") && !ui.rects.contains_key("lib_brand#0");
            res(r, "keys_menu_escape", ok, "brand menu: Up, then Escape closed the menu and kept the brand".into());
        })));
        q.push_back(Click("lib_brand"));
        q.push_back(Wait(1));
        q.push_back(Press(Nav::Home));
        q.push_back(Enter);
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            res(r, "keys_menu_home", app.lib_brand.is_none(), "brand menu: Home and Enter picked \"All brands\" again".into());
        })));
        // The library's scroll bar: drag its thumb to the bottom, press the bar above it
        // to go back a page.
        q.push_back(Drag("lib_scrollbar", vec2(0.5, 0.01), vec2(0.5, 1.0), 20));
        q.push_back(Wait(1));
        let p2 = paints.clone();
        q.push_back(Check(Box::new(move |app, ui, r| {
            let (n, visible) = (app.library_rows().len(), lib_visible(ui));
            let added = app.store.palettes.last().map_or(0, |p| p.paints.len()) - p2.get();
            let ok = visible > 0 && app.lib_scroll == n - visible && n > visible && added == 1;
            res(r, "library_scrollbar_drag", ok, format!("dragged the library's scroll bar to the bottom: rows {} to {} of {n} shown", app.lib_scroll + 1, app.lib_scroll + visible));
        })));
        q.push_back(ClickAt("lib_scrollbar", vec2(0.5, 0.02)));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let (n, visible) = (app.library_rows().len(), lib_visible(ui));
            let ok = visible > 0 && app.lib_scroll == (n - visible).saturating_sub(visible);
            res(r, "library_scrollbar_page", ok, format!("a press on the bar above the thumb went back a page of {visible} rows (first row shown: {})", app.lib_scroll + 1));
        })));
        // End, Home and Page Down move the library's cursor, and the list follows it.
        q.push_back(Press(Nav::End));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let (n, visible) = (app.library_rows().len(), lib_visible(ui));
            let ok = app.lib_cursor == Some(n - 1) && app.lib_scroll == n - visible;
            res(r, "keys_library_end", ok, format!("End: the cursor went to the last colour, {}", lib_name(app, app.lib_cursor)));
        })));
        q.push_back(Press(Nav::Home));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.lib_cursor == Some(1) && app.lib_scroll == 0;
            res(r, "keys_library_home", ok, format!("Home: the cursor went to the first colour, {}, with its group's header in view", lib_name(app, app.lib_cursor)));
        })));
        q.push_back(Press(Nav::PageDown));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let visible = lib_visible(ui);
            let c = app.lib_cursor.unwrap_or(0);
            let ok = c > 1 && c <= 1 + visible && app.lib_scroll <= c && c < app.lib_scroll + visible && !lib_name(app, Some(c)).starts_with("header");
            res(r, "keys_library_page", ok, format!("Page Down: the cursor went a page on, to row {} ({}), which is in view", c + 1, lib_name(app, Some(c))));
        })));
        // Paint list: Down and Up select the next and the previous paint.
        q.push_back(Click("paint_row_0"));
        q.push_back(Wait(1));
        q.push_back(Press(Nav::Down));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.edit_paint == Some(1) && ui.list_focus.as_deref() == Some("paint_rows");
            res(r, "keys_paint_list", ok, format!("clicked the first paint, Down selected paint {}", app.edit_paint.map_or(0, |i| i + 1)));
        })));
        q.push_back(Press(Nav::Up));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, _ui, r| {
            res(r, "keys_paint_list_up", app.edit_paint == Some(0), "Up selected the first paint again".into());
        })));
        // Palette list: Down selects the next palette in the order shown, Enter uses the
        // selected one for painting.
        q.push_back(Click("palette_row_0"));
        q.push_back(Wait(1));
        q.push_back(Press(Nav::Down));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let order: Vec<usize> = Medium::ALL.iter().flat_map(|&m| (0..app.store.palettes.len()).filter(move |&i| app.store.palettes[i].medium == m)).collect();
            let ok = order.len() > 1 && app.edit_palette == Some(order[1]) && ui.list_focus.as_deref() == Some("palette_rows");
            let name = app.edit_palette.map(|i| app.store.palettes[i].name.clone()).unwrap_or_default();
            res(r, "keys_palette_list", ok, format!("clicked the first palette, Down selected the next one shown: {name}"));
        })));
        q.push_back(Press(Nav::Up));
        q.push_back(Wait(1));
        q.push_back(Enter);
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.screen == Screen::Painting && app.edit_palette == Some(0) && app.palette_idx == Some(0);
            let name = app.current_palette().map(|p| p.name.clone()).unwrap_or_default();
            res(r, "keys_palette_enter", ok, format!("Up selected the first palette again and Enter used it for painting: {name} on the Painting screen"));
        })));

        // Switch the painting to acrylic paints.
        q.push_back(Click("tab_painting"));
        q.push_back(Wait(2));
        q.push_back(Click("medium_1"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let pal = app.current_palette();
            let uses_white = app.recipes.iter().flatten().any(|rc| matches!(rc.lighten, Lighten::White(_)));
            let ok = app.medium == Medium::Acrylic && pal.is_some_and(|p| p.medium == Medium::Acrylic) && app.recipes_done();
            res(
                r,
                "medium",
                ok,
                format!(
                    "switched to acrylic: palette \"{}\", recipes recomputed{}",
                    pal.map(|p| p.name.as_str()).unwrap_or("-"),
                    if uses_white { ", lighter colours use white paint" } else { "" }
                ),
            );
        })));
        // Glazing with acrylic: an opaque first layer (one paint with white, or the white
        // ground), glazes of transparent paints only; then back to mixing.
        q.push_back(Click("method_1"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));
        q.push_back(Check(Box::new(|app, ui, r| {
            let (Some(m), Some(p)) = (&app.mixer, app.current_palette()) else {
                res(r, "glaze_acrylic", false, "no palette or mixer".into());
                return;
            };
            let recipes: Vec<_> = app.recipes.iter().flatten().collect();
            let glazed: Vec<_> = recipes.iter().filter(|rc| !rc.glazes.is_empty()).collect();
            let transparent_only = glazed.iter().all(|rc| rc.glazes.iter().all(|&(g, _)| p.paints[g].transparency != Transparency::Opaque && !p.paints[g].is_white()));
            let first_layers_ok = recipes.iter().all(|rc| rc.parts.len() <= 1 && rc.parts.iter().all(|&(i, _)| !p.paints[i].is_white()));
            let consistent = recipes.iter().all(|rc| m.stages(rc).last() == Some(&rc.srgb));
            let example = glazed.first().map(|rc| format!("{} ({})", m.describe_parts(rc), m.describe_lighten(rc))).unwrap_or_default();
            let ok = app.medium == Medium::Acrylic
                && m.medium == Medium::Acrylic
                && app.recipes_done()
                && (!m.can_glaze() || !glazed.is_empty())
                && transparent_only
                && first_layers_ok
                && consistent
                && ui.hud.contains("method");
            res(
                r,
                "glaze_acrylic",
                ok,
                format!(
                    "acrylic palette \"{}\" glazed: {} of {} recipes use glazes of transparent paints over an opaque first layer; e.g. {example}",
                    p.name,
                    glazed.len(),
                    recipes.len()
                ),
            );
        })));
        q.push_back(Click("method_0"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));

        // Keyboard in the recipe list: Down highlights the next colour level, End the last
        // one (the list scrolls to it), Enter turns the highlight off; then the list's scroll
        // bar is dragged back to the top (not a click on a row).
        q.push_back(Click("recipe_row_0"));
        q.push_back(Wait(1));
        q.push_back(Press(Nav::Down));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.highlight == Some(1) && app.view == View::Colours && ui.list_focus.as_deref() == Some("recipe_list");
            res(r, "keys_recipes", ok, format!("clicked the first recipe, Down highlighted colour level {}", app.highlight.map_or(0, |i| i + 1)));
        })));
        q.push_back(Press(Nav::End));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let n = app.colours.as_ref().map_or(0, |c| c.lab.len());
            let ok = n > 1 && app.highlight == Some(n - 1) && app.recipe_scroll > 0 && ui.rects.contains_key(&format!("recipe_row_{}", n - 1));
            res(r, "keys_recipes_end", ok, format!("End highlighted the last of {n} colour levels and the list scrolled to it (first row shown: {})", app.recipe_scroll + 1));
        })));
        q.push_back(Enter);
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let n = app.colours.as_ref().map_or(0, |c| c.lab.len());
            let ok = app.highlight.is_none() && app.recipe_cursor == Some(n - 1);
            res(r, "keys_recipes_enter", ok, "Enter turned the highlight off (the cursor stays on the row)".into());
        })));
        q.push_back(Drag("recipe_scrollbar", vec2(0.5, 0.99), vec2(0.5, 0.0), 20));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.recipe_scroll == 0 && app.highlight.is_none() && ui.rects.contains_key("recipe_scrollbar");
            res(r, "recipes_scrollbar_drag", ok, format!("dragged the recipe list's scroll bar to the top: first row shown {}, no row clicked", app.recipe_scroll + 1));
        })));

        // Recently opened: the arrow beside "Open picture..." lists the picture main put there.
        q.push_back(Click("open_recent"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|_app, ui, r| {
            let ok = ui.rects.contains_key("open_recent#0") && ui.rects.contains_key("open_recent#1") && !ui.rects.contains_key("open_recent#2");
            res(r, "recent_menu", ok, "the recent menu lists one picture and \"Clear recent list\"".into());
        })));
        q.push_back(Click("open_recent#0"));
        q.push_back(Wait(3));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let name = app.img.as_ref().map(|i| i.name.as_str()).unwrap_or("-");
            let first = app.recent.pictures.first().and_then(|p| p.path.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let ok = name == RECENT_PICTURE && app.recent.pictures.len() == 1 && first == RECENT_PICTURE && !app.persist;
            res(r, "open_recent", ok, format!("picked \"{first}\" from the recent menu and it opened as \"{name}\" (list kept in memory only)"));
        })));

        // Settings per picture: change them here, switch to the sample picture, then reopen.
        q.push_back(Click("view_values"));
        q.push_back(SliderTo("value_levels", (3.0 - 2.0) / (10.0 - 2.0)));
        q.push_back(Click("overlay_grid"));
        q.push_back(Click("crop_start"));
        q.push_back(Wait(2));
        q.push_back(Drag("canvas_image", vec2(0.9, 0.9), vec2(0.6, 0.7), 14));
        q.push_back(Wait(1));
        q.push_back(Click("crop_apply"));
        q.push_back(Wait(3));
        q.push_back(ClickAt("canvas_image", vec2(0.4, 0.5)));
        q.push_back(Wait(2));
        let kept: std::rc::Rc<std::cell::RefCell<Option<PictureSettings>>> = Default::default();
        let k0 = kept.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let now = app.picture_settings();
            let stored = app.picture_path.as_deref().and_then(|k| app.recent.settings(k)).cloned();
            let ok = now.is_some() && now == stored;
            res(r, "settings_kept", ok, "after each change the picture's settings are kept in the recent list".into());
            *k0.borrow_mut() = now;
        })));
        q.push_back(Click("sample_image"));
        q.push_back(Wait(2));
        q.push_back(Click("view_colours"));
        q.push_back(SliderTo("value_levels", 1.0));
        q.push_back(Click("overlay_none"));
        q.push_back(Wait(2));
        q.push_back(Click("open_recent"));
        q.push_back(Wait(2));
        q.push_back(Click("open_recent#0"));
        q.push_back(Wait(3));
        let k1 = kept.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let want = k1.borrow().clone();
            let got = app.picture_settings();
            let crop = app.img.as_ref().and_then(|i| i.crop);
            let ok = want.is_some()
                && got == want
                && app.view == View::Values
                && app.value_levels == 3
                && app.overlay.kind == Overlay::Grid
                && crop.is_some()
                && app.picked.as_ref().is_some_and(|p| p.recipe.is_some());
            res(
                r,
                "settings_restored",
                ok,
                format!(
                    "reopened the picture with its own settings: {} view, {} value levels, {:?} overlay, crop {:?}, clicked spot {}",
                    app.view.label(),
                    app.value_levels,
                    app.overlay.kind,
                    crop,
                    if app.picked.is_some() { "restored" } else { "missing" }
                ),
            );
        })));

        // The × beside a picture in the recent menu removes it; the menu stays open.
        q.push_back(Click("open_recent"));
        q.push_back(Wait(2));
        q.push_back(Click("open_recent#0:remove"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.recent.pictures.is_empty()
                && app.picture_path.is_none()
                && ui.rects.contains_key("open_recent#0")
                && !ui.rects.contains_key("open_recent#0:remove")
                && !ui.rects.contains_key("open_recent#1");
            res(r, "recent_remove", ok, "the × removed the picture from the recent list and the menu stayed open, now empty".into());
        })));
        q.push_back(Click("view_original"));
        q.push_back(Wait(2));

        // Close the picture: back to "No picture yet", nothing derived from it is kept.
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.img.is_some() && ui.rects.contains_key("close_image");
            res(r, "close_button", ok, "an open picture shows a Close button beside its name".into());
        })));
        q.push_back(Click("close_image"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.img.is_none()
                && app.values.is_none()
                && app.colours.is_none()
                && app.picked.is_none()
                && app.recipes.is_empty()
                && !app.cropping
                && !ui.rects.contains_key("close_image")
                && ui.rects.contains_key("open_image");
            res(r, "close_picture", ok, "Close closed the picture: no picture, levels, recipes or clicked spot left; Open picture... is still there".into());
        })));

        // Export all palettes, delete one (asked first; Cancel keeps it), import the file:
        // the palette comes back; importing it again adds nothing.
        q.push_back(Click("tab_palettes"));
        q.push_back(Wait(2));
        q.push_back(Click("palette_row_1"));
        q.push_back(Wait(2));
        q.push_back(Click("export_palettes"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let text = app.palette_file_override.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
            let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
            let n = v["palettes"].as_array().map(|a| a.len()).unwrap_or(0);
            let ok = v["app"] == "PaletteCraft" && n == app.store.palettes.len() && n > 1;
            res(r, "palettes_export", ok, format!("Export... wrote all {n} palettes and {} own colours", v["library"].as_array().map(|a| a.len()).unwrap_or(0)));
        })));
        q.push_back(Click("delete_palette"));
        q.push_back(Wait(2));
        q.push_back(Click("dialog_cancel"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let n: usize = std::fs::read_to_string(app.palette_file_override.as_ref().unwrap()).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()).and_then(|v| v["palettes"].as_array().map(|a| a.len())).unwrap_or(0);
            let ok = app.dialog.is_none() && app.store.palettes.len() == n;
            res(r, "palette_delete_cancel", ok, "Delete asks first; Cancel closes the dialog and keeps the palette".into());
        })));
        q.push_back(Click("delete_palette"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.dialog.as_ref().is_some_and(|d| d.confirm == Some(Confirm::DeletePalette(1)) && d.title.contains("Watercolor 2"))
                && ui.rects.contains_key("dialog_export");
            res(r, "palette_delete_asks", ok, format!("the dialog asks: {}", app.dialog.as_ref().map(|d| d.title.as_str()).unwrap_or("(none)")));
        })));
        q.push_back(Click("dialog_confirm"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.dialog.is_none() && !app.store.palettes.iter().any(|p| p.name == "Watercolor 2");
            res(r, "palette_delete", ok, format!("\"Yes, delete it\" deleted Watercolor 2 ({} palettes left)", app.store.palettes.len()));
        })));
        q.push_back(Click("import_palettes"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let back = app.edit_palette.and_then(|i| app.store.palettes.get(i)).is_some_and(|p| p.name == "Watercolor 2");
            let shown = app.dialog.as_ref().is_some_and(|d| d.confirm.is_none() && d.lines.first().is_some_and(|l| l.0.contains("Added 1 palette: \"Watercolor 2\"")));
            res(r, "palettes_import", back && shown, format!("Import... brought Watercolor 2 back, selected it and said: {}", app.dialog.as_ref().and_then(|d| d.lines.first()).map(|l| l.0.as_str()).unwrap_or("(nothing)")));
        })));
        q.push_back(Click("dialog_ok"));
        q.push_back(Wait(2));
        q.push_back(Click("import_palettes"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.dialog.as_ref().is_some_and(|d| d.title == "Nothing new to import");
            res(r, "palettes_import_again", ok, "importing the same file again adds nothing and says so".into());
        })));
        q.push_back(Click("dialog_ok"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            res(r, "dialog_ok", app.dialog.is_none(), "OK closes the dialog".into());
        })));

        // Fewer paints: the fewest paints of the palette that mix the colour levels as well.
        q.push_back(Click("tab_painting"));
        q.push_back(Wait(2));
        q.push_back(Click("sample_image"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));
        q.push_back(Click("fewer_paints"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.fewer.is_some() && app.dialog.as_ref().is_some_and(|d| d.confirm == Some(Confirm::FewerPaints)) && ui.rects.contains_key("dialog_cancel");
            let said = app.dialog.as_ref().and_then(|d| d.lines.first()).map(|l| l.0.clone()).unwrap_or_default();
            res(r, "fewer_paints_open", ok, format!("Fewer paints... opens its dialog: {said}"));
        })));
        q.push_back(Escape);
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            res(r, "fewer_paints_cancel", app.dialog.is_none() && app.fewer.is_none(), "Escape (Cancel) closes it and stops looking".into());
        })));
        q.push_back(Click("fewer_paints"));
        q.push_back(Wait(1));
        q.push_back(WaitUntil(Box::new(|app| app.fewer.as_ref().is_some_and(|f| f.done)), 1800));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let Some(f) = &app.fewer else { return res(r, "fewer_paints_found", false, "the search is gone".into()) };
            let out: Vec<&str> = f.left_out().into_iter().map(|i| f.names()[i].as_str()).collect();
            let as_good = f.base.iter().zip(&f.recipes).all(|(b, rc)| b.as_ref().is_some_and(|b| crate::fewer::as_good(b, rc)));
            let unused = f.recipes.iter().all(|rc| f.left_out().into_iter().all(|i| !rc.uses(i)));
            let text = app.dialog.as_ref().map(|d| d.lines.iter().map(|l| l.0.as_str()).collect::<Vec<_>>().join(" ")).unwrap_or_default();
            let ok = !out.is_empty() && as_good && unused && text.contains("Not needed") && ui.rects.contains_key("dialog_confirm");
            let kept = f.keep.iter().filter(|k| **k).count();
            res(r, "fewer_paints_found", ok, format!("{kept} of {} paints mix the {} colour levels as well; not needed: {}", f.keep.len(), f.base.len(), out.join(", ")));
        })));
        q.push_back(Click("dialog_confirm"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));
        // the whole palette and the paints kept, for "Update palette" below
        let fewer = std::rc::Rc::new(std::cell::RefCell::new(None::<(crate::palette::Palette, Vec<crate::palette::Paint>)>));
        let f0 = fewer.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let Some(p) = app.current_palette() else { return res(r, "fewer_paints_use", false, "no palette".into()) };
            let from = p.name.split(" for ").next().unwrap_or_default();
            let whole = app.store.palettes.iter().find(|q| q.name == from && q.medium == p.medium);
            *f0.borrow_mut() = whole.map(|w| (w.clone(), p.paints.clone()));
            let mut ok = app.dialog.is_none() && app.fewer.is_none() && p.name == format!("{from} for Sample landscape");
            ok &= whole.is_some_and(|w| w.paints.len() > p.paints.len() && p.paints.iter().all(|x| w.paints.contains(x)));
            // acrylic and oil keep their white (it only lightens)
            ok &= p.medium.uses_water() || whole.is_some_and(|w| w.paints.iter().any(|x| x.is_white()) == p.paints.iter().any(|x| x.is_white()));
            // the new palette's recipes are as good as the whole palette's
            if let (Some(w), Some(c)) = (whole, &app.colours) {
                let m = crate::km::Mixer::new(w, app.mix_model).with_method(app.method);
                for (i, lab) in c.lab.iter().enumerate() {
                    let base = m.find(*lab, app.max_paints as usize, app.allow_lighten);
                    ok &= base.zip(app.recipes[i].as_ref()).is_some_and(|(b, rc)| crate::fewer::as_good(&b, rc));
                }
            }
            res(r, "fewer_paints_use", ok, format!("\"Use {} paints\" made \"{}\" and uses it; its recipes are as good as with \"{from}\"", p.paints.len(), p.name));
        })));
        // "Update palette": back to the whole palette, look again, and leave the paints not
        // needed out of it instead of making a new one.
        q.push_back(Click("palette_select"));
        q.push_back(Wait(2));
        q.push_back(Click("palette_select#0"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));
        let f1 = fewer.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let whole = f1.borrow().as_ref().map(|(w, _)| w.name.clone()).unwrap_or_default();
            let name = app.current_palette().map(|p| p.name.clone()).unwrap_or_default();
            res(r, "fewer_update_whole", name == whole, format!("the picture uses \"{name}\" again (wanted \"{whole}\")"));
        })));
        q.push_back(Click("fewer_paints"));
        q.push_back(Wait(1));
        q.push_back(WaitUntil(Box::new(|app| app.fewer.as_ref().is_some_and(|f| f.done)), 1800));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let text = app.dialog.as_ref().map(|d| d.lines.iter().map(|l| l.0.as_str()).collect::<Vec<_>>().join(" ")).unwrap_or_default();
            let ok = ["dialog_cancel", "dialog_update", "dialog_confirm"].iter().all(|id| ui.rects.contains_key(*id)) && text.contains("Update palette:");
            res(r, "fewer_update_offered", ok, "the dialog offers Cancel, Update palette and Use N paints, and says what Update palette does".into());
        })));
        let palettes = std::rc::Rc::new(std::cell::Cell::new(0));
        let n0 = palettes.clone();
        q.push_back(Check(Box::new(move |app, _ui, _r| n0.set(app.store.palettes.len()))));
        q.push_back(Click("dialog_update"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));
        let f2 = fewer.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let Some((whole, kept)) = f2.borrow().clone() else { return res(r, "fewer_update", false, "nothing from Use N paints".into()) };
            let Some(p) = app.current_palette() else { return res(r, "fewer_update", false, "no palette".into()) };
            let mut ok = app.dialog.is_none() && app.fewer.is_none() && p.name == whole.name && p.paints == kept;
            ok &= app.store.palettes.len() == palettes.get() && app.edit_palette == app.palette_idx;
            // the recipes are as good as with the whole palette
            if let Some(c) = &app.colours {
                let m = crate::km::Mixer::new(&whole, app.mix_model).with_method(app.method);
                for (i, lab) in c.lab.iter().enumerate() {
                    let base = m.find(*lab, app.max_paints as usize, app.allow_lighten);
                    ok &= base.zip(app.recipes[i].as_ref()).is_some_and(|(b, rc)| crate::fewer::as_good(&b, rc));
                }
            }
            res(r, "fewer_update", ok, format!("\"Update palette\" left {} of {} paints in \"{}\", made no new palette, and its recipes are as good", p.paints.len(), whole.paints.len(), p.name));
        })));

        // ---------- Painting screen: crop bar, zoom and pan, the original, tap pop-ups ----------

        // A fresh sample picture: no crop, no clicked spot, no highlighted colour level.
        q.push_back(Click("sample_image"));
        q.push_back(Wait(2));
        q.push_back(WaitUntil(Box::new(|app| app.recipes_done()), 900));
        // Crop: the bar floating on the picture has Full, Apply crop and Cancel.
        q.push_back(Click("crop_start"));
        q.push_back(Wait(2));
        q.push_back(Click("canvas_crop_full"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let bar = ["canvas_crop_full", "canvas_crop_apply", "canvas_crop_cancel"].iter().all(|id| ui.rects.contains_key(*id));
            let full = app.crop_sel.is_some_and(|s| s.w > 0.99 || s.h > 0.99);
            res(r, "crop_bar_full", app.cropping && bar && full, format!("the crop bar on the picture is there; Full framed {:?}", app.crop_sel));
        })));
        q.push_back(Click("canvas_crop_cancel"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = !app.cropping && app.img.as_ref().is_some_and(|i| i.crop.is_none());
            res(r, "crop_bar_cancel", ok, "Cancel on the crop bar left crop mode without cropping".into());
        })));

        // A clicked spot to keep an eye on: zooming, panning and the original must not move it.
        q.push_back(Click("view_values"));
        q.push_back(Wait(2));
        q.push_back(Click("canvas"));
        q.push_back(Wait(2));
        let spot = std::rc::Rc::new(std::cell::Cell::new(None::<Vec2>));
        let s0 = spot.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            s0.set(app.picked.as_ref().map(|p| p.pos));
            res(r, "zoom_start", app.picked.is_some() && app.zoom == 1.0, format!("clicked spot at {:?}, the whole picture in view", app.picked.as_ref().map(|p| p.pos)));
        })));

        // The wheel zooms about the pointer: the point of the picture under it stays put.
        let under = std::rc::Rc::new(std::cell::Cell::new(Vec2::ZERO));
        let u0 = under.clone();
        let at = vec2(0.6, 0.4);
        q.push_back(Check(Box::new(move |app, ui, _r| {
            if let Some(c) = ui.rects.get("canvas") {
                let p = c.point() + c.size() * at;
                u0.set((p - app.canvas_rect.point()) / app.canvas_rect.size());
            }
        })));
        q.push_back(Wheel("canvas", at, 1.0));
        q.push_back(Wait(1));
        let u1 = under.clone();
        q.push_back(Check(Box::new(move |app, ui, r| {
            let Some(c) = ui.rects.get("canvas") else { return res(r, "zoom_wheel", false, "no canvas".into()) };
            let p = c.point() + c.size() * at;
            let (ir, was) = (app.canvas_rect, u1.get());
            let now = (p - ir.point()) / ir.size();
            // along an axis where the zoomed picture is larger than the canvas, the point under
            // the pointer stays put; where it still fits, the picture stays centred
            let x_ok = if ir.w > c.w - 16.0 { (now.x - was.x).abs() < 0.005 } else { (ir.center().x - c.center().x).abs() < 1.0 };
            let y_ok = if ir.h > c.h - 16.0 { (now.y - was.y).abs() < 0.005 } else { (ir.center().y - c.center().y).abs() < 1.0 };
            let ok = (app.zoom - ZOOM_WHEEL).abs() < 1e-3 && x_ok && y_ok;
            res(r, "zoom_wheel", ok, format!("one wheel notch zoomed to {:.0}% about the pointer: the point under it was at {was:.3?}, now {now:.3?} (picture {:.0} x {:.0} px in a {:.0} x {:.0} canvas)", app.zoom * 100.0, ir.w, ir.h, c.w, c.h));
        })));
        q.push_back(Click("zoom_in"));
        q.push_back(Wait(1));
        let zin = std::rc::Rc::new(std::cell::Cell::new(0.0f32));
        let z0 = zin.clone();
        q.push_back(Check(Box::new(move |app, _ui, _r| z0.set(app.zoom))));
        q.push_back(Click("zoom_out"));
        q.push_back(Wait(1));
        let z1 = zin.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let ok = (z1.get() - ZOOM_WHEEL * ZOOM_STEP).abs() < 1e-3 && (app.zoom - ZOOM_WHEEL).abs() < 1e-3;
            res(r, "zoom_buttons", ok, format!("\"+\" zoomed to {:.0}%, \"-\" back to {:.0}%", z1.get() * 100.0, app.zoom * 100.0));
        })));
        q.push_back(Click("zoom_in"));
        q.push_back(Wait(1));

        // Dragging the zoomed picture moves it and picks nothing.
        q.push_back(Drag("canvas", vec2(0.5, 0.5), vec2(0.35, 0.5), 10));
        q.push_back(Wait(1));
        let s1 = spot.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let ok = app.pan.x > 0.05 && app.picked.as_ref().map(|p| p.pos) == s1.get();
            res(r, "zoom_pan", ok, format!("dragging the zoomed picture moved it by {:.3?} of its size; the clicked spot stayed", app.pan));
        })));
        // A click on the zoomed picture picks the point under the pointer.
        let target = std::rc::Rc::new(std::cell::Cell::new(Vec2::ZERO));
        let t0 = target.clone();
        q.push_back(Check(Box::new(move |app, ui, _r| {
            if let Some(c) = ui.rects.get("canvas") {
                t0.set((c.center() - app.canvas_rect.point()) / app.canvas_rect.size());
            }
        })));
        q.push_back(Click("canvas"));
        q.push_back(Wait(2));
        let t1 = target.clone();
        let s2 = spot.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let pos = app.picked.as_ref().map(|p| p.pos);
            let ok = pos.is_some_and(|p| p.distance(t1.get()) < 0.003);
            s2.set(pos);
            res(r, "zoom_pick", ok, format!("a click on the zoomed picture picked {:.3?}, the point under the pointer ({:.3?})", pos, t1.get()));
        })));
        q.push_back(Click("zoom_reset"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.zoom == 1.0 && app.pan == Vec2::ZERO && ui.disabled.contains("zoom_out");
            res(r, "zoom_reset", ok, "the zoom percentage button showed the whole picture again; \"-\" is greyed out".into());
        })));

        // "Hold: Original" shows the original picture only while it is held.
        q.push_back(Hold("original_peek", 3));
        let s3 = spot.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let ok = app.peek_original && app.view == View::Values && app.picked.as_ref().map(|p| p.pos) == s3.get();
            res(r, "peek_original_held", ok, "holding \"Hold: Original\" shows the original picture over the value study".into());
        })));
        q.push_back(Wait(2));
        let s4 = spot.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let ok = !app.peek_original && app.picked.as_ref().map(|p| p.pos) == s4.get();
            res(r, "peek_original_released", ok, "letting go shows the study again; the clicked spot stayed".into());
        })));

        // "Adjust for acrylic": the picture prepared for painting (values within the medium's
        // range), its detail in steps, following the medium; the clicked spot stays, "Hold:
        // Original" shows the picture as it was, also in the Original view.
        let pal_before = std::rc::Rc::new(std::cell::Cell::new(None));
        let pb0 = pal_before.clone();
        q.push_back(Check(Box::new(move |app, ui, r| {
            pb0.set(app.palette_idx);
            let ok = !app.adjust && !ui.rects.contains_key("adjust_detail") && app.img.as_ref().is_some_and(|i| i.adjusted.is_none());
            res(r, "adjust_off_at_start", ok, "the picture starts as it was taken, without a Detail slider".into());
        })));
        q.push_back(Click("adjust_picture"));
        q.push_back(Wait(2));
        let s5 = spot.clone();
        q.push_back(Check(Box::new(move |app, ui, r| {
            let p = crate::adjust::preset(Medium::Acrylic);
            let img = app.img.as_ref().unwrap();
            let (lo, hi) = (img.analysis.l_min, img.analysis.l_max);
            let ok = app.adjust
                && img.adjusted == Some((Medium::Acrylic, p.detail))
                && img.work != img.plain
                && lo >= p.dark - 1.0
                && hi <= p.light + 1.0
                && ui.rects.contains_key("adjust_detail")
                && app.view == View::Values
                && app.picked.as_ref().map(|q| q.pos) == s5.get();
            res(r, "adjust_on", ok, format!("\"Adjust for acrylic\" fitted the values into L* {lo:.1}..{hi:.1} (acrylic: {:.0}..{:.0}), detail {}; the view and clicked spot stayed", p.dark, p.light, p.detail));
        })));
        q.push_back(SliderTo("adjust_detail", 0.0));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.adjust_detail == crate::adjust::DETAIL_MIN && app.img.as_ref().is_some_and(|i| i.adjusted == Some((Medium::Acrylic, crate::adjust::DETAIL_MIN)));
            res(r, "adjust_detail", ok, format!("the Detail slider went to step {} (broad shapes) and the picture followed", app.adjust_detail));
        })));
        q.push_back(Click("medium_2"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let p = crate::adjust::preset(Medium::Oil);
            let img = app.img.as_ref().unwrap();
            let ok = img.adjusted == Some((Medium::Oil, crate::adjust::DETAIL_MIN)) && img.analysis.l_min >= p.dark - 1.0;
            res(r, "adjust_medium", ok, format!("switching to oil adjusted the picture for oil (darkest L* {:.1}), keeping the detail step", img.analysis.l_min));
        })));
        q.push_back(Click("medium_1"));
        q.push_back(Click("view_original"));
        q.push_back(Wait(2));
        q.push_back(Hold("original_peek", 3));
        let pb1 = pal_before.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let ok = app.peek_original && app.view == View::Original && app.medium == Medium::Acrylic && app.palette_idx == pb1.get();
            res(r, "adjust_peek", ok, "in the Original view of an adjusted picture, \"Hold: Original\" shows it as it was".into());
        })));
        q.push_back(Wait(2));
        q.push_back(Click("adjust_picture"));
        q.push_back(Click("view_values"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let img = app.img.as_ref().unwrap();
            let ok = !app.adjust && img.adjusted.is_none() && img.work == img.plain && !ui.rects.contains_key("adjust_detail");
            res(r, "adjust_off", ok, "a second click gave back the picture as it was".into());
        })));

        // Side panels fold into rails and open again; the picture takes the room.
        q.push_back(Check(Box::new(|app, ui, r| {
            let c = ui.rects.get("canvas").copied().unwrap_or_default();
            let ok = app.left_shown() && app.right_shown() && (c.w - (screen_width() - LEFT_W - RIGHT_W)).abs() < 0.5;
            res(r, "panels_open_wide", ok, format!("at {:.0} px wide both side panels start open; the picture area is {:.0} px wide", screen_width(), c.w));
        })));
        q.push_back(Click("left_panel_fold"));
        q.push_back(Wait(1));
        q.push_back(Click("right_panel_fold"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let c = ui.rects.get("canvas").copied().unwrap_or_default();
            let ok = !app.left_shown()
                && !app.right_shown()
                && ui.rects.contains_key("left_panel_open")
                && ui.rects.contains_key("right_panel_open")
                && !ui.rects.contains_key("open_image")
                && (c.x - PANEL_RAIL).abs() < 0.5
                && (c.w - (screen_width() - 2.0 * PANEL_RAIL)).abs() < 0.5;
            res(r, "panels_fold", ok, format!("both side panels folded into rails; the picture area is {:.0} px wide from x = {:.0}", c.w, c.x));
        })));
        q.push_back(Click("left_panel_open"));
        q.push_back(Wait(1));
        q.push_back(Click("right_panel_open"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let c = ui.rects.get("canvas").copied().unwrap_or_default();
            let ok = app.left_shown() && app.right_shown() && ui.rects.contains_key("open_image") && (c.x - LEFT_W).abs() < 0.5;
            res(r, "panels_unfold", ok, "a tap on each rail opened its panel again".into());
        })));

        // Tap pop-ups: a tap on a match label keeps its explanation open, a press elsewhere
        // closes it; a tap on the label in a recipe row does not select the row.
        q.push_back(Click("recipe_match_0"));
        q.push_back(Hover("canvas"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let tip = ui.tooltip_text().unwrap_or_default();
            let ok = tip.contains("Colour match:") && app.highlight.is_none() && app.view == View::Values;
            res(r, "tap_tip_pinned", ok, format!("a tap on a recipe's match label kept its explanation open (\"{}\") and did not select the row", tip.lines().next().unwrap_or("no pop-up")));
        })));
        q.push_back(ClickAt("method_tip", vec2(0.1, 0.5)));
        q.push_back(Hover("canvas"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|_app, ui, r| {
            let tip = ui.tooltip_text().unwrap_or_default();
            res(r, "tap_tip_closed", !tip.contains("Colour match:"), "a press elsewhere closed it".into());
        })));
        q.push_back(Click("method_info"));
        q.push_back(Hover("canvas"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|_app, ui, r| {
            let tip = ui.tooltip_text().unwrap_or_default();
            res(r, "info_button", tip.contains("How each colour is reached"), format!("a tap on (i) beside Method explains it: \"{}\"", tip.lines().next().unwrap_or("no pop-up")));
        })));
        q.push_back(Click("method_info"));
        q.push_back(Hover("canvas"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|_app, ui, r| {
            let tip = ui.tooltip_text().unwrap_or_default();
            res(r, "info_button_again", !tip.contains("How each colour is reached"), "a second tap on (i) closed it".into());
        })));

        // Colour levels view on the desktop: a click on the picture shows that level's recipe
        // where the clicked spot was.
        q.push_back(Click("view_colours"));
        q.push_back(Wait(2));
        q.push_back(ClickAt("canvas_image", vec2(0.5, 0.25)));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.highlight.is_some_and(|i| ui.rects.contains_key(&format!("level_match_{i}"))) && !ui.rects.contains_key("picked_match");
            res(r, "colour_level_card", ok, format!("in the Colour levels view a click selected level {} and the panel shows its recipe instead of the clicked spot", app.highlight.map_or(0, |i| i + 1)));
        })));

        // ---------- keys 1 and 2, the palette strip, disabled buttons, Tab, HSL ----------

        // A paint in the palette strip opens it on the Palettes screen.
        q.push_back(Click("strip_paint_1"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let ok = app.screen == Screen::Palettes && app.edit_paint == Some(1) && app.edit_palette == app.palette_idx;
            res(r, "strip_paint_edit", ok, "a click on the second paint beside the palette opened it in the paint editor".into());
        })));
        q.push_back(ScreenKey(1, None));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| res(r, "key_2", app.screen == Screen::Painting, "key 2 went to the Painting screen".into()))));
        q.push_back(ScreenKey(0, None));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| res(r, "key_1", app.screen == Screen::Palettes, "key 1 went to the Palettes screen".into()))));
        // In a text field the number is typed, the screen stays.
        let name0 = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
        let n0 = name0.clone();
        q.push_back(Check(Box::new(move |app, _ui, _r| {
            *n0.borrow_mut() = app.edit_palette.zip(app.edit_paint).map(|(p, i)| app.store.palettes[p].paints[i].name.clone()).unwrap_or_default();
        })));
        q.push_back(Click("paint_name"));
        q.push_back(Wait(1));
        q.push_back(Key(EditKey::End, false));
        q.push_back(ScreenKey(1, Some('2')));
        q.push_back(Wait(1));
        let n1 = name0.clone();
        q.push_back(Check(Box::new(move |app, _ui, r| {
            let name = app.edit_palette.zip(app.edit_paint).map(|(p, i)| app.store.palettes[p].paints[i].name.clone()).unwrap_or_default();
            let ok = app.screen == Screen::Palettes && name == format!("{}2", n1.borrow());
            res(r, "key_in_field", ok, format!("in a text field 2 is typed (\"{name}\"), the screen stays"));
        })));
        q.push_back(Backspace(1));
        q.push_back(Escape);
        q.push_back(Wait(1));

        // Up and Down are greyed out at the ends of the list and do nothing there.
        let order = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let names = |app: &App| app.edit_palette.map(|p| app.store.palettes[p].paints.iter().map(|x| x.name.clone()).collect::<Vec<_>>()).unwrap_or_default();
        let o0 = order.clone();
        q.push_back(Check(Box::new(move |app, _ui, _r| *o0.borrow_mut() = names(app))));
        q.push_back(Click("paint_up"));
        q.push_back(Wait(2));
        q.push_back(Click("paint_up"));
        q.push_back(Wait(2));
        let o1 = order.clone();
        q.push_back(Check(Box::new(move |app, ui, r| {
            let before = o1.borrow();
            let now = names(app);
            let moved = before.len() > 1 && now[0] == before[1] && now[1] == before[0] && now[2..] == before[2..];
            let ok = moved && app.edit_paint == Some(0) && ui.disabled.contains("paint_up") && !ui.disabled.contains("paint_down");
            res(r, "paint_up_disabled", ok, format!("Up moved the second paint to the top, then was greyed out and did nothing: {}", now.join(", ")));
        })));

        // Tab goes on to the next text field and selects its text; Shift+Tab goes back.
        q.push_back(Click("paint_name"));
        q.push_back(Wait(1));
        q.push_back(Tab(false));
        q.push_back(Wait(1));
        q.push_back(Type("PX9"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let code = app.edit_palette.zip(app.edit_paint).map(|(p, i)| app.store.palettes[p].paints[i].pigment.clone()).unwrap_or_default();
            let ok = ui.focus.as_deref() == Some("paint_code") && code == "PX9";
            res(r, "tab_next_field", ok, format!("Tab went from Name to Pigment and selected it; typing replaced it: \"{code}\""));
        })));
        q.push_back(Tab(true));
        q.push_back(Wait(1));
        q.push_back(Type("Tabbed"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let name = app.edit_palette.zip(app.edit_paint).map(|(p, i)| app.store.palettes[p].paints[i].name.clone()).unwrap_or_default();
            let ok = ui.focus.as_deref() == Some("paint_name") && name == "Tabbed";
            res(r, "tab_previous_field", ok, format!("Shift+Tab went back to Name: \"{name}\""));
        })));
        q.push_back(Escape);
        q.push_back(Wait(1));

        // HSL sliders: lightness changes, hue stays.
        let hsl0 = std::rc::Rc::new(std::cell::Cell::new([0.0f32; 3]));
        let paint_hsl = |app: &App| app.edit_palette.zip(app.edit_paint).map(|(p, i)| crate::colour::srgb8_to_hsl(app.store.palettes[p].paints[i].color)).unwrap_or_default();
        let h0 = hsl0.clone();
        q.push_back(Check(Box::new(move |app, _ui, _r| h0.set(paint_hsl(app)))));
        q.push_back(Click("paint_colour_mode_1"));
        q.push_back(Wait(2));
        q.push_back(SliderTo("paint_hsl_2", 0.25));
        q.push_back(Wait(2));
        let h1 = hsl0.clone();
        q.push_back(Check(Box::new(move |app, ui, r| {
            let (was, now) = (h1.get(), paint_hsl(app));
            let hue_kept = was[1] < 10.0 || ((now[0] - was[0] + 540.0) % 360.0 - 180.0).abs() < 4.0;
            let ok = app.hsl_mode && ui.rects.contains_key("paint_hsl_0") && !ui.rects.contains_key("paint_rgb_0") && (now[2] - 25.0).abs() < 1.5 && hue_kept;
            res(r, "hsl_lightness", ok, format!("HSL sliders: lightness {:.0}% -> {:.0}%, hue {:.0} -> {:.0} degrees", was[2], now[2], was[0], now[0]));
        })));
        q.push_back(Click("paint_colour_mode_0"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            res(r, "hsl_back_to_rgb", !app.hsl_mode && ui.rects.contains_key("paint_rgb_0"), "RGB brings the R, G, B sliders back".into());
        })));

        // Mixing chart: pointing at a lighter step names the paint and how it was lightened.
        q.push_back(HoverAt("mixing_tints", vec2(0.95, 0.02)));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let tip = app.chart_tip.clone().unwrap_or_default();
            let ok = tip.contains("white)") || tip.contains("water: ");
            res(r, "mixing_chart_tint", ok, format!("pointing at the lightest step of the first paint: \"{tip}\""));
        })));

        // The palette column scrolls once its palettes no longer fit the window.
        for _ in 0..8 {
            q.push_back(Click("new_palette_2"));
            q.push_back(Wait(1));
        }
        q.push_back(Wheel("palette_row_0", vec2(0.5, 0.5), -3.0));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, ui, r| {
            let bar = ui.rects.contains_key("palette_scrollbar");
            res(r, "palette_column_scroll", bar && app.palette_scroll > 0.0, format!("with {} palettes the palette column has a scroll bar ({bar}) and the wheel scrolled it {:.0} px", app.store.palettes.len(), app.palette_scroll));
        })));
        q.push_back(Wheel("palette_scrollbar", vec2(0.5, 0.5), 30.0));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|app, _ui, r| res(r, "palette_column_scroll_back", app.palette_scroll == 0.0, "and back up to the top".into()))));

        // ---------- no picture: the canvas offers one, Export PDF is greyed out ----------
        q.push_back(Click("tab_painting"));
        q.push_back(Wait(2));
        q.push_back(Click("close_image"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            if let Some(p) = &app.export_path_override {
                let _ = std::fs::remove_file(p);
            }
            let ok = app.img.is_none() && ui.rects.contains_key("empty_open_image") && ui.rects.contains_key("empty_sample_image");
            res(r, "empty_canvas", ok, "with no picture the canvas offers Open picture... and the sample picture".into());
        })));
        q.push_back(Hover("export_pdf"));
        q.push_back(Wait(1));
        q.push_back(Check(Box::new(|_app, ui, r| {
            let tip = ui.tooltip_text().unwrap_or_default();
            let ok = tip.contains("Open a picture") && ui.disabled.contains("export_pdf");
            res(r, "export_pdf_disabled_tip", ok, format!("Export PDF... is greyed out and says why: \"{tip}\""));
        })));
        q.push_back(Click("export_pdf"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, _ui, r| {
            let written = app.export_path_override.as_ref().is_some_and(|p| p.exists());
            res(r, "export_pdf_disabled", !written, "a click on the greyed-out Export PDF... does nothing".into());
        })));
        q.push_back(Click("empty_sample_image"));
        q.push_back(Wait(2));
        q.push_back(Check(Box::new(|app, ui, r| {
            let ok = app.img.as_ref().is_some_and(|i| i.name == "Sample landscape") && !ui.rects.contains_key("empty_open_image");
            res(r, "empty_canvas_sample", ok, "\"Use sample picture\" on the empty canvas opened the sample".into());
        })));
        SelfTest { queue: q, mouse: vec2(5.0, 5.0), pending: VecDeque::new(), results: Vec::new(), frames: 0 }
    }

    fn base(&self) -> Input {
        Input { mouse: self.mouse, ..Default::default() }
    }

    /// Input for the next frame; `None` once the script is finished.
    pub fn input(&mut self, app: &App, ui: &Ui) -> Option<Input> {
        self.frames += 1;
        loop {
            if let Some(i) = self.pending.pop_front() {
                self.mouse = i.mouse;
                return Some(i);
            }
            let action = self.queue.pop_front()?;
            match action {
                Action::Wait(n) => {
                    for _ in 0..n {
                        self.pending.push_back(self.base());
                    }
                }
                Action::WaitUntil(f, max) => {
                    if !f(app) && max > 0 {
                        self.queue.push_front(Action::WaitUntil(f, max - 1));
                        return Some(self.base());
                    }
                }
                Action::Click(id) => match centre(ui, id) {
                    Some(p) => self.click(p),
                    None => self.results.push(StepResult { step: format!("click {id}"), passed: false, detail: "control not on screen".into() }),
                },
                Action::Hover(id) => match centre(ui, id) {
                    Some(p) => self.pending.push_back(Input { mouse: p, ..Default::default() }),
                    None => self.results.push(StepResult { step: format!("hover {id}"), passed: false, detail: "control not on screen".into() }),
                },
                Action::HoverAt(id, n) => {
                    if let Some(r) = ui.rects.get(id) {
                        self.pending.push_back(Input { mouse: r.point() + r.size() * n, ..Default::default() });
                    }
                }
                Action::Hold(id, n) => match centre(ui, id) {
                    Some(p) => {
                        self.pending.push_back(Input { mouse: p, ..Default::default() });
                        self.pending.push_back(Input { mouse: p, down: true, pressed: true, ..Default::default() });
                        for _ in 0..n {
                            self.pending.push_back(Input { mouse: p, down: true, ..Default::default() });
                        }
                    }
                    None => self.results.push(StepResult { step: format!("hold {id}"), passed: false, detail: "control not on screen".into() }),
                },
                Action::Wheel(id, at, notches) => {
                    if let Some(r) = ui.rects.get(id) {
                        self.pending.push_back(Input { mouse: r.point() + r.size() * at, wheel: notches, ..Default::default() });
                    }
                }
                Action::Tab(shift) => self.pending.push_back(Input { mouse: self.mouse, tab: Some(shift), ..Default::default() }),
                Action::ScreenKey(k, c) => {
                    self.pending.push_back(Input { mouse: self.mouse, screen_key: Some(k), edits: c.map(Edit::Char).into_iter().collect(), ..Default::default() });
                }
                Action::ClickAt(id, n) => {
                    if let Some(r) = ui.rects.get(id) {
                        self.click(r.point() + r.size() * n);
                    }
                }
                Action::SliderTo(id, t) => {
                    if let Some(r) = ui.rects.get(id) {
                        let p = vec2(r.x + 8.0 + (r.w - 16.0) * t, r.y + r.h / 2.0);
                        self.click(p);
                    }
                }
                Action::Drag(id, a, b, steps) => {
                    if let Some(r) = ui.rects.get(id) {
                        let pa = r.point() + r.size() * a;
                        let pb = r.point() + r.size() * b;
                        self.pending.push_back(Input { mouse: pa, ..Default::default() });
                        self.pending.push_back(Input { mouse: pa, down: true, pressed: true, ..Default::default() });
                        for k in 1..=steps {
                            let p = pa.lerp(pb, k as f32 / steps as f32);
                            self.pending.push_back(Input { mouse: p, down: true, ..Default::default() });
                        }
                        self.pending.push_back(Input { mouse: pb, ..Default::default() });
                    }
                }
                Action::Type(s) => {
                    self.pending.push_back(Input { mouse: self.mouse, edits: s.chars().map(Edit::Char).collect(), ..Default::default() });
                }
                Action::Backspace(n) => {
                    for _ in 0..n {
                        self.pending.push_back(Input { mouse: self.mouse, edits: vec![Edit::Key(EditKey::Backspace, false)], ..Default::default() });
                    }
                }
                Action::Key(k, shift) => {
                    self.pending.push_back(Input { mouse: self.mouse, edits: vec![Edit::Key(k, shift)], ..Default::default() });
                }
                Action::Paste(s) => {
                    self.pending.push_back(Input { mouse: self.mouse, edits: vec![Edit::Paste(s.to_string())], ..Default::default() });
                }
                Action::Press(k) => {
                    self.pending.push_back(Input { mouse: self.mouse, nav: vec![k], edits: nav_edit(k).into_iter().collect(), ..Default::default() });
                }
                Action::Enter => self.pending.push_back(Input { mouse: self.mouse, enter: true, ..Default::default() }),
                Action::Clicks(id, at, n) => {
                    if let Some(r) = ui.rects.get(id) {
                        for _ in 0..n {
                            self.click(r.point() + r.size() * at);
                        }
                    }
                }
                Action::RightClickAt(id, at) => {
                    if let Some(r) = ui.rects.get(id) {
                        let p = r.point() + r.size() * at;
                        self.pending.push_back(Input { mouse: p, ..Default::default() });
                        self.pending.push_back(Input { mouse: p, right: true, ..Default::default() });
                        self.pending.push_back(Input { mouse: p, ..Default::default() });
                    }
                }
                Action::Escape => self.pending.push_back(Input { mouse: self.mouse, escape: true, ..Default::default() }),
                Action::Check(mut f) => f(app, ui, &mut self.results),
            }
        }
    }

    fn click(&mut self, p: Vec2) {
        self.pending.push_back(Input { mouse: p, ..Default::default() });
        self.pending.push_back(Input { mouse: p, down: true, pressed: true, ..Default::default() });
        self.pending.push_back(Input { mouse: p, ..Default::default() });
    }

    pub fn write(&self, path: &str) {
        let steps: Vec<serde_json::Value> = self
            .results
            .iter()
            .map(|s| serde_json::json!({"step": s.step, "passed": s.passed, "detail": s.detail}))
            .collect();
        let out = serde_json::json!({"version": 1, "steps": steps});
        if let Some(dir) = std::path::Path::new(path).parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, serde_json::to_string_pretty(&out).unwrap());
    }
}
