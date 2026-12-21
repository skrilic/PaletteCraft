//! A message over the whole screen: a confirmation before deleting something (with the
//! offer to export the palettes first), or what an import did. Drawn like the "About"
//! dialog: everything under it is covered while it is open.

use super::App;
use crate::ui::{self, BORDER, PANEL, TEXT, Ui};
use macroquad::prelude::*;

/// What the dialog's main button does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Confirm {
    /// "Yes, delete it": delete palette `i`.
    DeletePalette(usize),
    /// "Yes, delete it": delete the artist's own library colour `i`.
    DeleteLibColour(usize),
    /// "Use N paints": use the paints "Fewer paints..." found (`App::fewer`; the text
    /// follows its search: `App::fewer_lines`). Its "Update palette" leaves the others out
    /// of the palette itself (`App::update_fewer_paints`).
    FewerPaints,
}

pub struct Dialog {
    pub title: String,
    /// Paragraphs, wrapped to the dialog's width.
    pub lines: Vec<(String, Color)>,
    /// Delete: Cancel, "Export first..." and "Yes, delete it". Fewer paints: Cancel,
    /// "Update palette" and "Use N paints" (only Cancel while looking, OK when every paint
    /// is needed). `None`: a notice with OK.
    pub confirm: Option<Confirm>,
    /// What "Export first..." did (shown under the text).
    pub note: Option<String>,
}

/// Most names an import message lists; the rest are counted.
const MAX_NAMES: usize = 6;

/// "A, B and C"; past `MAX_NAMES`, "A, B, ... and 3 more".
pub fn name_list(names: &[String]) -> String {
    let quoted: Vec<String> = names.iter().take(MAX_NAMES).map(|n| format!("\"{n}\"")).collect();
    let more = names.len().saturating_sub(MAX_NAMES);
    match (quoted.len(), more) {
        (0, _) => String::new(),
        (1, 0) => quoted[0].clone(),
        (_, 0) => format!("{} and {}", quoted[..quoted.len() - 1].join(", "), quoted[quoted.len() - 1]),
        (_, m) => format!("{} and {m} more", quoted.join(", ")),
    }
}

impl App {
    /// Shows a notice with an OK button.
    pub(super) fn notice(&mut self, title: impl Into<String>, lines: Vec<(String, Color)>) {
        self.dialog = Some(Dialog { title: title.into(), lines, confirm: None, note: None });
    }

    /// Asks before deleting; `title` names what, `lines` say what deleting means.
    pub(super) fn ask_delete(&mut self, title: String, lines: Vec<(String, Color)>, confirm: Confirm) {
        self.dialog = Some(Dialog { title, lines, confirm: Some(confirm), note: None });
    }

    /// The dialog, over everything else. `was_open`: open before this frame (the click
    /// that opened it is not one outside it).
    pub(super) fn dialog(&mut self, ui: &mut Ui, was_open: bool) {
        if self.dialog.as_ref().is_some_and(|d| d.confirm == Some(Confirm::FewerPaints)) {
            let lines = self.fewer_lines();
            if let Some(d) = &mut self.dialog {
                d.lines = lines;
            }
        }
        let Some(d) = &self.dialog else { return };
        let (sw, sh) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.5));
        let w = (sw - 24.0).min(460.0);
        let tw = w - 40.0;
        let mut text: Vec<(String, Color, f32)> = Vec::new();
        for (k, (s, c)) in d.lines.iter().enumerate() {
            let gap = if k == 0 { 0.0 } else { 8.0 };
            for (n, l) in ui.wrap(s, 15.0, tw).into_iter().enumerate() {
                text.push((l, *c, if n == 0 { gap } else { 0.0 }));
            }
        }
        if let Some(n) = &d.note {
            for (n, l) in ui.wrap(n, 14.0, tw).into_iter().enumerate() {
                text.push((l, ui::ACCENT, if n == 0 { 8.0 } else { 0.0 }));
            }
        }
        let text_h: f32 = text.iter().map(|(_, _, gap)| 20.0 + gap).sum();
        let h = 60.0 + text_h + 14.0 + 34.0 + 20.0;
        let r = Rect::new(((sw - w) / 2.0).round(), ((sh - h) / 2.0).round().max(8.0), w, h);
        ui.mark("dialog", r);
        ui.hud("dialog");
        draw_rectangle(r.x + 3.0, r.y + 4.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.35));
        ui::rrect(r, 8.0, PANEL);
        ui::rrect_lines(r, 8.0, BORDER);
        let x = r.x + 20.0;
        ui.text_fit(&d.title, x, r.y + 36.0, 17.0, TEXT, tw);
        let mut y = r.y + 64.0;
        for (l, c, gap) in &text {
            y += gap;
            ui.text_fit(l, x, y, 15.0, *c, tw);
            y += 20.0;
        }

        let by = r.y + r.h - 54.0;
        let confirm = d.confirm;
        let outside = was_open && ui.clicked(Rect::new(0.0, 0.0, sw, sh)) && !r.contains(ui.input.mouse);
        let use_label = self.fewer_use_label();
        match confirm {
            Some(Confirm::FewerPaints) => {
                // Cancel | Update palette | Use N paints; Cancel (a short word) gets less room
                let cw = ((tw - 16.0) / 3.0).min(90.0);
                let bw = (tw - 16.0 - cw) / 2.0;
                let main = Rect::new(r.x + r.w - 20.0 - bw, by, bw, 34.0);
                let update = Rect::new(main.x - 8.0 - bw, by, bw, 34.0);
                let done = self.fewer.as_ref().is_some_and(|f| f.done);
                let close = |app: &mut App| {
                    app.dialog = None;
                    app.fewer = None;
                };
                // Cancel stays where it is when the search ends and the other two come
                let cancel = Rect::new(update.x - 8.0 - cw, by, cw, 34.0);
                match use_label {
                    Some(label) => {
                        // narrow phones: the text says what "Update" does
                        let update_label = if ui.measure("Update palette", 13.0) <= bw - 8.0 { "Update palette" } else { "Update" };
                        if ui.button("dialog_cancel", cancel, "Cancel") || ui.input.escape || outside {
                            close(self);
                        } else if ui.button("dialog_update", update, update_label) {
                            self.dialog = None;
                            self.update_fewer_paints();
                        } else if ui.button_ex("dialog_confirm", main, &label, true) {
                            self.dialog = None;
                            self.confirmed(Confirm::FewerPaints);
                        }
                    }
                    // every paint is needed
                    None if done => {
                        if ui.button("dialog_ok", main, "OK") || ui.input.escape || ui.input.enter || outside {
                            close(self);
                        }
                    }
                    None => {
                        if ui.button("dialog_cancel", cancel, "Cancel") || ui.input.escape || outside {
                            close(self);
                        }
                    }
                }
            }
            None => {
                let ok = Rect::new(r.x + r.w - 20.0 - 110.0, by, 110.0, 34.0);
                if ui.button("dialog_ok", ok, "OK") || ui.input.escape || ui.input.enter || outside {
                    self.dialog = None;
                }
            }
            Some(action) => {
                // Export first... | Cancel | Yes, delete it
                let bw = ((tw - 16.0) / 3.0).min(140.0);
                let yes = Rect::new(r.x + r.w - 20.0 - bw, by, bw, 34.0);
                let cancel = Rect::new(yes.x - 8.0 - bw, by, bw, 34.0);
                let export = Rect::new(x, by, bw, 34.0);
                if ui.button("dialog_export", export, "Export first...") {
                    self.status.clear();
                    self.export_palettes();
                    let said = (!self.status.is_empty()).then(|| self.status.clone());
                    if let Some(d) = &mut self.dialog {
                        d.note = said;
                    }
                }
                if ui.button("dialog_cancel", cancel, "Cancel") || ui.input.escape || outside {
                    self.dialog = None;
                } else if ui.button_ex("dialog_confirm", yes, "Yes, delete it", true) {
                    self.dialog = None;
                    self.confirmed(action);
                }
            }
        }
    }
}
