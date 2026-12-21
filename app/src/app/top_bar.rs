//! The bars around the screens: the top bar (about, screen tabs, export, Ko-fi, status),
//! the compact layout's pane bar and its status toast.
use super::{App, LEFT_W, PANE_BAR, Screen, TOP_BAR};
use crate::ui::{self, BG, BORDER, MUTED, PANEL, TEXT, Ui, col};
use macroquad::prelude::*;

impl App {
    /// Top bar; returns true if the status message did not fit here and should be shown as a toast.
    pub(super) fn top_bar(&mut self, ui: &mut Ui) -> bool {
        let w = screen_width();
        draw_rectangle(0.0, 0.0, w, TOP_BAR, PANEL);
        draw_line(0.0, TOP_BAR, w, TOP_BAR, 1.0, BORDER);
        // The logo with the app's name and version (compact: the logo alone) opens the
        // "About" dialog, which checks for a newer version.
        let about = Rect::new(8.0, 6.0, if Self::compact() { 40.0 } else { LEFT_W - 16.0 }, TOP_BAR - 12.0);
        ui.mark("about", about);
        let about_hov = ui.hovered(about);
        if about_hov {
            ui::rrect(about, 5.0, ui::PANEL2);
        }
        if ui.clicked(about) {
            self.open_about();
        }
        ui.tooltip("about_tip", about, || vec![("About, and check for a newer version".to_string(), TEXT)]);
        // a tiny palette logo drawn from circles
        for (i, c) in [[200u8, 50, 60], [240, 170, 40], [40, 90, 170]].iter().enumerate() {
            draw_circle(22.0 + i as f32 * 9.0, 26.0 + if i == 1 { -5.0 } else { 2.0 }, 7.0, col(*c));
        }
        let can_export = self.img.is_some() && self.current_palette().is_some();
        if Self::compact() {
            // no title; screens and "PDF" share the width
            let export = Rect::new(w - 72.0, 10.0, 62.0, 32.0);
            let tab_w = ((export.x - 58.0 - 12.0) / 2.0).min(125.0);
            let tab = |i: f32| Rect::new(50.0 + i * (tab_w + 6.0), 10.0, tab_w, 32.0);
            if ui.button_ex("tab_palettes", tab(0.0), "Palettes", self.screen == Screen::Palettes) {
                self.screen = Screen::Palettes;
                self.pane_scroll = 0.0;
            }
            if ui.button_ex("tab_painting", tab(1.0), "Painting", self.screen == Screen::Painting) {
                self.screen = Screen::Painting;
                self.pane_scroll = 0.0;
            }
            if ui.button_enabled("export_pdf", export, "PDF", can_export) {
                self.export_pdf();
            }
            return false;
        }
        ui.text("PaletteCraft", 50.0, 25.0, 16.0, TEXT);
        let ver_label = if about_hov {
            format!("v{}  ·  About & updates", crate::update::VERSION)
        } else {
            format!("Version {}  ·  About", crate::update::VERSION)
        };
        ui.text_fit(&ver_label, 50.0, 41.0, 12.0, if about_hov { TEXT } else { MUTED }, about.w - 46.0);
        let tabs = Rect::new(LEFT_W + 20.0, 10.0, 260.0, 32.0);
        if ui.button_ex("tab_palettes", Rect::new(tabs.x, tabs.y, 125.0, tabs.h), "1  Palettes", self.screen == Screen::Palettes) {
            self.screen = Screen::Palettes;
        }
        if ui.button_ex("tab_painting", Rect::new(tabs.x + 131.0, tabs.y, 125.0, tabs.h), "2  Painting", self.screen == Screen::Painting) {
            self.screen = Screen::Painting;
        }
        let export = Rect::new(w - 150.0, 10.0, 134.0, 32.0);
        if ui.button_enabled("export_pdf", export, "Export PDF...", can_export) {
            self.export_pdf();
        }
        if !can_export {
            ui.tooltip("export_pdf_tip", export, || {
                vec![("Open a picture and choose a palette to export a PDF brochure".to_string(), TEXT)]
            });
        }
        let support = Rect::new(export.x - 160.0, 10.0, 150.0, 32.0);
        if ui.support_button("support", support, "Support on Ko-fi") {
            self.open_support();
        }
        if get_time() < self.status_until && !self.status.is_empty() {
            let status_x = tabs.x + 276.0;
            let avail = support.x - status_x - 16.0;
            if avail >= 180.0 {
                let sw = ui.measure(&self.status, 15.0);
                ui.text_fit(&self.status, (support.x - sw - 16.0).max(status_x), 32.0, 15.0, ui::ACCENT, avail);
                return false;
            }
            return true;
        }
        false
    }

    /// "Support on Ko-fi": opens the author's Ko-fi page in the browser.
    pub(super) fn open_support(&mut self) {
        match crate::links::open_url(crate::links::KOFI_URL) {
            Ok(()) => self.say("Thank you! Ko-fi opens in your browser"),
            Err(e) => self.say(format!("Could not open the browser: {e}. The page is {}", crate::links::KOFI_URL)),
        }
    }

    /// Compact layout: the panes of the current screen, one shown at a time.
    pub(super) fn pane_bar(&mut self, ui: &mut Ui) {
        let w = screen_width();
        draw_rectangle(0.0, TOP_BAR, w, PANE_BAR, PANEL);
        draw_line(0.0, TOP_BAR + PANE_BAR, w, TOP_BAR + PANE_BAR, 1.0, BORDER);
        let (labels, current) = match self.screen {
            Screen::Painting => (["Picture", "Adjust", "Recipes"], &mut self.pane_painting),
            Screen::Palettes => (["Palettes", "Paints", "Edit & library"], &mut self.pane_palettes),
        };
        if let Some(i) = ui.segmented("pane", Rect::new(8.0, TOP_BAR + 6.0, w - 13.0, PANE_BAR - 12.0), &labels, *current) {
            *current = i;
            self.pane_scroll = 0.0;
        }
    }

    /// Compact layout: the status message, at the bottom (no room for it in the top bar).
    pub(super) fn toast(&self, ui: &Ui) {
        if get_time() >= self.status_until || self.status.is_empty() {
            return;
        }
        let (w, h) = (screen_width(), screen_height());
        let max_tw = w - 16.0;
        // a message too long for one line breaks at a word into two (the second is cut short
        // if it still does not fit)
        let lines = toast_lines(ui, &self.status, max_tw - 24.0);
        let tw = lines.iter().map(|l| ui.measure(l, 15.0) + 24.0).fold(0.0, f32::max).min(max_tw);
        let th = 16.0 + 18.0 * lines.len() as f32;
        let r = Rect::new((w - tw) / 2.0, h - 20.0 - th, tw, th);
        draw_rectangle(r.x + 2.0, r.y + 3.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.35));
        crate::ui::rrect(r, 8.0, BG);
        crate::ui::rrect_lines(r, 8.0, ui::ACCENT);
        for (k, l) in lines.iter().enumerate() {
            ui.text_fit(l, r.x + 12.0, r.y + 22.0 + 18.0 * k as f32, 15.0, TEXT, r.w - 24.0);
        }
    }
}

/// `s` as one line if it fits in `w`, else broken at the last space that lets the first
/// line fit.
fn toast_lines(ui: &Ui, s: &str, w: f32) -> Vec<String> {
    if ui.measure(s, 15.0) <= w {
        return vec![s.to_string()];
    }
    let split = s
        .match_indices(' ')
        .map(|(i, _)| i)
        .take_while(|&i| ui.measure(&s[..i], 15.0) <= w)
        .last();
    match split {
        Some(i) => vec![s[..i].to_string(), s[i + 1..].to_string()],
        None => vec![s.to_string()],
    }
}
