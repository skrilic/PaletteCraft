//! The open picture: opening it (file, dialog, dropped or chosen bytes), closing it and
//! cropping it.
use super::{App, LoadedImage};
use crate::palette::Medium;
use crate::{adjust, imgproc};
use image::RgbImage;
use macroquad::prelude::*;

impl LoadedImage {
    pub fn new(name: String, original: RgbImage, adjust: Option<(Medium, i32)>) -> Self {
        let plain = imgproc::fit_working(&original);
        let (work, analysis) = Self::adjusted_copy(&plain, adjust);
        LoadedImage { name, original, crop: None, plain, work, analysis, adjusted: adjust }
    }

    /// A new working copy after the crop changed, adjusted for `adjust`.
    pub fn recrop(&mut self, adjust: Option<(Medium, i32)>) {
        self.plain = match self.crop {
            Some(r) => imgproc::fit_working(&imgproc::crop(&self.original, r)),
            None => imgproc::fit_working(&self.original),
        };
        (self.work, self.analysis) = Self::adjusted_copy(&self.plain, adjust);
        self.adjusted = adjust;
    }

    /// The working copy adjusted for `a` (or as it is) and its analysis, unless it already is.
    pub fn set_adjust(&mut self, a: Option<(Medium, i32)>) {
        if self.adjusted != a {
            (self.work, self.analysis) = Self::adjusted_copy(&self.plain, a);
            self.adjusted = a;
        }
    }

    fn adjusted_copy(plain: &RgbImage, a: Option<(Medium, i32)>) -> (RgbImage, imgproc::Analysis) {
        let work = match a {
            Some((m, d)) => adjust::apply(plain, m, d),
            None => plain.clone(),
        };
        let analysis = imgproc::analyse(&work);
        (work, analysis)
    }
}

impl App {
    pub fn set_image(&mut self, name: String, img: RgbImage) {
        // keep the settings of the picture being closed
        self.remember_settings();
        self.picture_path = None;
        self.img = Some(LoadedImage::new(name, img, self.wanted_adjust()));
        self.cropping = false;
        self.crop_tex = None;
        self.orig_tex = None;
        self.image_changed();
    }

    /// Closes the open picture (its settings stay in the recent list), back to "No picture yet".
    pub fn close_image(&mut self) {
        let Some(img) = &self.img else { return };
        let name = img.name.clone();
        self.remember_settings();
        self.picture_path = None;
        self.img = None;
        self.cropping = false;
        self.crop_sel = None;
        self.crop_drag = None;
        self.crop_tex = None;
        self.texture = None;
        self.orig_tex = None;
        self.display_rgba.clear();
        self.image_changed();
        self.say(format!("Closed \"{name}\""));
    }

    /// Medium and detail step the picture is to be adjusted for, if "Adjust for ..." is on.
    pub fn wanted_adjust(&self) -> Option<(Medium, i32)> {
        self.adjust.then_some((self.medium, self.adjust_detail))
    }

    /// "Adjust for <medium>" switched on or off (on: the medium's own detail step).
    pub fn toggle_adjust(&mut self) {
        self.adjust = !self.adjust;
        if self.adjust {
            self.adjust_detail = adjust::preset(self.medium).detail;
        }
    }

    /// The picture adjusted again after the medium, the detail step or the switch changed
    /// (`update_derived`). Unlike a new picture or crop, zoom, view and clicked spot stay.
    pub(super) fn readjust(&mut self) {
        let want = self.wanted_adjust();
        let Some(img) = &mut self.img else { return };
        img.set_adjust(want);
        self.values = None;
        self.colours = None;
        self.contours = None;
        self.tex_dirty = true;
        self.highlight = None;
        self.recipes.clear();
        self.recipe_cursor = None;
    }

    pub(super) fn image_changed(&mut self) {
        self.values = None;
        self.colours = None;
        self.contours = None;
        self.tex_dirty = true;
        self.highlight = None;
        self.picked = None;
        self.recipes.clear();
        self.recipe_scroll = 0;
        self.recipe_cursor = None;
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
    }

    pub(super) fn apply_crop(&mut self) {
        let Some(sel) = self.crop_sel else { return };
        let want = self.wanted_adjust();
        let Some(img) = &mut self.img else { return };
        let (w, h) = img.original.dimensions();
        let x = (sel.x * w as f32).round().clamp(0.0, w as f32 - 1.0) as u32;
        let y = (sel.y * h as f32).round().clamp(0.0, h as f32 - 1.0) as u32;
        let cw = ((sel.w * w as f32).round() as u32).clamp(1, w - x);
        let ch = ((sel.h * h as f32).round() as u32).clamp(1, h - y);
        if cw < 8 || ch < 8 {
            self.say("The crop frame is too small");
            return;
        }
        img.crop = Some((x, y, cw, ch));
        img.recrop(want);
        self.cropping = false;
        self.orig_tex = None;
        self.image_changed();
        self.say(format!("Cropped to {cw} x {ch} pixels"));
    }

    pub(super) fn reset_crop(&mut self) {
        let want = self.wanted_adjust();
        let Some(img) = &mut self.img else { return };
        img.crop = None;
        img.recrop(want);
        self.cropping = false;
        self.orig_tex = None;
        self.image_changed();
    }

    pub(super) fn start_crop(&mut self) {
        let Some(img) = &self.img else { return };
        let full = imgproc::fit_working(&img.original);
        let t = Texture2D::from_rgba8(full.width() as u16, full.height() as u16, &imgproc::rgba(&full));
        t.set_filter(FilterMode::Linear);
        self.crop_tex = Some(t);
        self.crop_sel = Some(match img.crop {
            Some((x, y, w, h)) => {
                let (ow, oh) = (img.original.width() as f32, img.original.height() as f32);
                Rect::new(x as f32 / ow, y as f32 / oh, w as f32 / ow, h as f32 / oh)
            }
            None => Rect::new(0.1, 0.1, 0.8, 0.8),
        });
        self.cropping = true;
    }

    /// "Open picture": the native file dialog; in the web build the browser's chooser, whose
    /// picture arrives a few frames later (main loop, `web::take_picture`). There a click on
    /// the button itself normally reaches the browser's file input (`Ui::picture_button`).
    pub(super) fn open_dialog(&mut self) {
        #[cfg(target_arch = "wasm32")]
        crate::web::open_picture();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff"])
            .set_title("Open a picture")
            .pick_file()
        {
            self.open_path(&path);
        }
    }

    pub fn open_path(&mut self, path: &std::path::Path) {
        match imgproc::load_path(path) {
            Ok(img) => {
                let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                self.set_image(name.clone(), img);
                self.add_to_recent(path, &name);
            }
            Err(e) => self.say(format!("Could not open that picture: {e}")),
        }
    }

    /// Opens a picture given as file contents (dropped in, or chosen in the web build).
    /// The web app also adds it to the recent list and keeps a copy of it for that.
    pub fn open_bytes(&mut self, name: &str, bytes: &[u8]) {
        let name = if name.is_empty() { "Picture".to_string() } else { name.to_string() };
        #[cfg(target_arch = "wasm32")]
        if bytes.is_empty() {
            // a picture from the recent list whose copy the browser no longer has
            self.say(format!("{name} is no longer kept in this browser; open it with Open picture..."));
            return;
        }
        match imgproc::load_bytes(bytes) {
            Ok(img) => {
                self.set_image(name.clone(), img);
                #[cfg(not(target_arch = "wasm32"))]
                self.say(format!("Opened {name}"));
                #[cfg(target_arch = "wasm32")]
                {
                    let key = crate::recent::browser_key(&name, bytes);
                    self.add_to_recent(&key, &name);
                    crate::web::store_picture(&key.to_string_lossy(), bytes);
                    crate::web::keep_pictures(&self.recent.shown_keys());
                }
            }
            Err(e) => self.say(format!("Could not open that picture: {e}")),
        }
    }
}
