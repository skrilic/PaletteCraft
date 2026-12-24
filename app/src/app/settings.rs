//! Recently opened pictures and the settings kept for each of them (`recent.json`).
use super::App;
use crate::{adjust, imgproc};
use crate::recent::{self, PictureSettings};
use crate::ui::{Pick, Ui};
use macroquad::prelude::*;

impl App {
    /// Puts the picture just opened at the top of the recent list (under `key`) and restores
    /// the settings it had last time.
    pub(super) fn add_to_recent(&mut self, key: &std::path::Path, name: &str) {
        self.picture_path = self.recent.add(key);
        let saved = self.picture_path.as_deref().and_then(|k| self.recent.settings(k)).cloned();
        match saved {
            Some(s) => {
                self.apply_settings(&s);
                self.say(format!("Opened {name} with its settings from last time"));
            }
            None => self.say(format!("Opened {name}")),
        }
        self.save_recent();
    }

    /// Menu of recently opened pictures (each with a × that removes it), then "Clear recent
    /// list"; with how many of the items can be removed.
    pub(super) fn recent_menu_items(&self) -> (Vec<String>, usize) {
        if self.recent.pictures.is_empty() {
            return (vec!["No pictures opened yet".into()], 0);
        }
        let mut items: Vec<String> = self.recent.shown().iter().map(|p| recent::menu_label(&p.path)).collect();
        let removable = items.len();
        items.push("Clear recent list".into());
        (items, removable)
    }

    pub(super) fn recent_menu_pick(&mut self, ui: &mut Ui, pick: Pick) {
        let i = match pick {
            Pick::Item(i) => i,
            Pick::Remove(i) => return self.remove_recent(ui, i),
        };
        let shown = self.recent.shown().len();
        if let Some(path) = self.recent.shown().get(i).map(|p| p.path.clone()) {
            // the web app's copy arrives a few frames later, like a chosen picture
            #[cfg(target_arch = "wasm32")]
            {
                let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                crate::web::load_picture(&path.to_string_lossy(), &name);
            }
            #[cfg(not(target_arch = "wasm32"))]
            if path.is_file() {
                self.open_path(&path);
            } else {
                self.say(format!("{} is not there any more (moved, deleted or on a drive that is not connected)", path.display()));
            }
        } else if i == shown && i > 0 {
            self.recent.clear();
            self.save_recent();
            #[cfg(target_arch = "wasm32")]
            crate::web::keep_pictures(&[]);
            self.say("Recent list and saved picture settings cleared");
        }
    }

    /// Removes one picture (and its settings) from the recent list; the menu stays open.
    pub(super) fn remove_recent(&mut self, ui: &mut Ui, i: usize) {
        let Some(key) = self.recent.remove(i) else { return };
        // the open picture is no longer in the list, so its settings are no longer kept
        if self.picture_path.as_deref() == Some(key.as_path()) {
            self.picture_path = None;
        }
        self.save_recent();
        #[cfg(target_arch = "wasm32")]
        crate::web::keep_pictures(&self.recent.shown_keys());
        let (items, removable) = self.recent_menu_items();
        ui.set_popup_items("open_recent", items, removable);
        let name = key.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        self.say(format!("Removed {name} from the recent list"));
    }

    /// Settings of the open picture, as kept in the recent list.
    pub fn picture_settings(&self) -> Option<PictureSettings> {
        self.img.as_ref()?;
        Some(self.current_settings())
    }

    /// The painting screen's settings, with the open picture's crop and clicked spot if a
    /// picture is open.
    pub(super) fn current_settings(&self) -> PictureSettings {
        PictureSettings {
            crop: self.img.as_ref().and_then(|img| img.crop).map(|(x, y, w, h)| [x, y, w, h]),
            view: self.view,
            value_levels: self.value_levels,
            colour_levels: self.colour_levels,
            contour_detail: self.contour_detail,
            contours_on_top: self.contours_on_top,
            overlay: self.overlay,
            medium: self.medium,
            palette: self.current_palette().map(|p| p.name.clone()).unwrap_or_default(),
            max_paints: self.max_paints,
            allow_lighten: self.allow_lighten,
            mix_model: self.mix_model,
            method: self.method,
            adjust: self.adjust,
            adjust_detail: self.adjust_detail,
            picked: self.picked.as_ref().map(|p| [p.pos.x, p.pos.y]),
        }
    }

    /// Stores the settings as the last used ones and, with a picture open, as that
    /// picture's, in the recent list (and saves it) if they changed.
    pub(super) fn remember_settings(&mut self) {
        let s = self.current_settings();
        let last = Some(s.clone().without_picture());
        let mut changed = false;
        if self.recent.last != last {
            self.recent.last = last;
            changed = true;
        }
        if let (Some(key), true) = (self.picture_path.clone(), self.img.is_some()) {
            changed |= self.recent.set_settings(&key, s);
        }
        if changed {
            self.save_recent();
        }
    }

    /// Restores a picture's settings right after it was opened. Values out of range are
    /// clamped, and a crop that no longer fits the picture (file changed) is dropped.
    pub(super) fn apply_settings(&mut self, s: &PictureSettings) {
        // the adjustment follows the medium set below (`update_derived`)
        self.adjust = s.adjust;
        let (lo, hi) = (adjust::DETAIL_MIN, adjust::DETAIL_MAX);
        self.adjust_detail = if (lo..=hi).contains(&s.adjust_detail) { s.adjust_detail } else { adjust::preset(s.medium).detail };
        let want = self.adjust.then_some((s.medium, self.adjust_detail));
        if let (Some(img), Some([x, y, w, h])) = (&mut self.img, s.crop) {
            let (ow, oh) = img.original.dimensions();
            if w >= 8 && h >= 8 && x.saturating_add(w) <= ow && y.saturating_add(h) <= oh {
                img.crop = Some((x, y, w, h));
                img.recrop(want);
            }
        }
        self.view = s.view;
        self.value_levels = s.value_levels.clamp(2, 10);
        self.colour_levels = s.colour_levels.clamp(2, 24);
        self.contour_detail = s.contour_detail.clamp(imgproc::CONTOUR_DETAIL_MIN, imgproc::CONTOUR_DETAIL_MAX);
        self.contours_on_top = s.contours_on_top;
        self.overlay = s.overlay;
        self.overlay.cells = self.overlay.cells.clamp(2, 20);
        self.overlay.colour = self.overlay.colour.min(crate::grid::LINE_COLOURS.len() - 1);
        self.overlay.opacity = self.overlay.opacity.clamp(0.15, 1.0);
        self.max_paints = s.max_paints.clamp(1, 3);
        self.allow_lighten = s.allow_lighten;
        self.mix_model = s.mix_model;
        self.method = s.method;
        self.palette_idx = self.store.palettes.iter().position(|p| p.medium == s.medium && p.name == s.palette);
        self.select_medium(s.medium);
        self.image_changed();
        if let Some([x, y]) = s.picked {
            self.pick_at(vec2(x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)));
        }
    }

    pub(super) fn save_recent(&mut self) {
        if self.persist {
            if let Err(e) = recent::save(&self.recent) {
                self.say(format!("Could not save the recent pictures list: {e}"));
            }
        }
    }
}
