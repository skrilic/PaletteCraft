//! Data derived from the picture and the palette: value and colour levels, contours, the
//! displayed texture, the mixer and the recipes (searched a few per frame).
use super::{App, Picked, RECIPE_BUDGET_MS, View};
use crate::colour::srgb8_to_lab;
use crate::imgproc;
use crate::km::Mixer;
use macroquad::prelude::*;

impl App {
    /// The mixer recipes are searched with: current palette, mixing model and method.
    pub fn recipe_mixer(&self) -> Option<Mixer> {
        self.current_palette().map(|p| Mixer::new(p, self.mix_model).with_method(self.method))
    }

    /// Bring derived data (levels, texture, mixer, recipes) up to date.
    pub fn update_derived(&mut self) {
        if self.mix_dirty {
            self.mix_dirty = false;
            self.mixer = self.recipe_mixer();
            self.recipes.clear();
            if let (Some(p), Some(m)) = (&mut self.picked, &self.mixer) {
                p.recipe = m.find(srgb8_to_lab(p.srgb), self.max_paints as usize, self.allow_lighten);
            }
        }
        // "Adjust for <medium>": switched, another medium or, once the slider is let go,
        // another detail step
        let want = self.wanted_adjust();
        let have = self.img.as_ref().map(|i| i.adjusted);
        let sliding = self.pointer_held && matches!((have, want), (Some(Some((hm, _))), Some((wm, _))) if hm == wm);
        if have.is_some_and(|h| h != want) && !sliding {
            self.readjust();
            // the clicked spot stays; its colour and recipe come from the adjusted picture
            if let Some(pos) = self.picked.as_ref().map(|p| p.pos) {
                self.pick_sample(pos);
            }
        }
        let Some(img) = &self.img else { return };
        if self.values.is_none() {
            self.values = Some(imgproc::value_levels(&img.analysis, self.value_levels as usize));
            self.tex_dirty = true;
        }
        if self.colours.is_none() {
            self.colours = Some(imgproc::colour_levels(&img.work, &img.analysis, self.colour_levels as usize));
            self.recipes.clear();
            self.tex_dirty = true;
        }
        let want_contours = self.view == View::Contours || self.contours_on_top;
        if want_contours && self.contours.is_none() {
            let (w, h) = img.work.dimensions();
            self.contours = Some(imgproc::contours(&img.analysis, w, h, self.contour_detail));
            self.tex_dirty = true;
        }
        // the Palette mixes view follows the recipes: each one as it is found, all of them
        // when the palette or the way of mixing changes
        let mixes = if self.view == View::Mixes { self.mix_colours() } else { Vec::new() };
        if mixes != self.shown_mixes {
            self.tex_dirty = true;
        }
        if self.tex_dirty {
            self.tex_dirty = false;
            self.display_rgba = match self.view {
                View::Original => imgproc::rgba(&img.work),
                View::Greyscale => imgproc::greyscale(&img.analysis),
                View::Values => {
                    let v = self.values.as_ref().unwrap();
                    let greys: Vec<[u8; 3]> = v
                        .lightness
                        .iter()
                        .map(|&l| {
                            let g = crate::colour::grey_for_lightness(l);
                            [g, g, g]
                        })
                        .collect();
                    imgproc::render_levels(&v.index, &greys, None)
                }
                View::Colours => {
                    let c = self.colours.as_ref().unwrap();
                    imgproc::render_levels(&c.index, &c.srgb, self.highlight)
                }
                View::Mixes => imgproc::render_levels(&self.colours.as_ref().unwrap().index, &mixes, self.highlight),
                View::Contours => imgproc::render_contours(self.contours.as_deref().unwrap_or(&[])),
            };
            self.shown_mixes = mixes;
            if self.contours_on_top && self.view != View::Contours {
                if let Some(e) = &self.contours {
                    imgproc::overlay_contours(&mut self.display_rgba, e);
                }
            }
            let (w, h) = img.work.dimensions();
            match &self.texture {
                Some(t) if t.width() as u32 == w && t.height() as u32 == h => t.update_from_bytes(w, h, &self.display_rgba),
                _ => {
                    let t = Texture2D::from_rgba8(w as u16, h as u16, &self.display_rgba);
                    t.set_filter(FilterMode::Linear);
                    self.texture = Some(t);
                }
            }
        }
        // Recipes, a few per frame.
        if let (Some(c), Some(m)) = (&self.colours, &self.mixer) {
            if self.recipes.len() != c.lab.len() {
                self.recipes = vec![None; c.lab.len()];
            }
            let start = macroquad::miniquad::date::now();
            for i in 0..c.lab.len() {
                if self.recipes[i].is_none() {
                    self.recipes[i] = m.find(c.lab[i], self.max_paints as usize, self.allow_lighten);
                    if (macroquad::miniquad::date::now() - start) * 1000.0 > RECIPE_BUDGET_MS {
                        break;
                    }
                }
            }
        }
        // "Fewer paints...", a little per frame too
        if let Some(f) = self.fewer.as_mut().filter(|f| !f.done) {
            f.step(RECIPE_BUDGET_MS);
        }
    }

    /// Pick the colour at a spot of the picture (0..1 coordinates) and find its recipe.
    pub fn pick_at(&mut self, n: Vec2) {
        self.update_derived();
        self.pick_sample(n);
    }

    /// The clicked spot's colour and recipe from the picture as it is now.
    fn pick_sample(&mut self, n: Vec2) {
        let Some(img) = &self.img else { return };
        let (iw, ih) = img.work.dimensions();
        let px = ((n.x * iw as f32) as u32).min(iw - 1);
        let py = ((n.y * ih as f32) as u32).min(ih - 1);
        let srgb = imgproc::sample_avg(&img.work, px, py, 2);
        let recipe = self.mixer.as_ref().and_then(|m| m.find(srgb8_to_lab(srgb), self.max_paints as usize, self.allow_lighten));
        self.picked = Some(Picked { pos: n, srgb, recipe });
    }

    /// Colour of each colour level as the palette mixes it (its recipe's colour); a level
    /// whose recipe is not found yet, or that has none, keeps its own colour.
    pub fn mix_colours(&self) -> Vec<[u8; 3]> {
        let Some(c) = &self.colours else { return Vec::new() };
        (0..c.srgb.len()).map(|i| self.recipes.get(i).and_then(|r| r.as_ref()).map_or(c.srgb[i], |r| r.srgb)).collect()
    }

    pub fn recipes_done(&self) -> bool {
        self.colours.as_ref().is_some_and(|c| self.recipes.len() == c.lab.len() && self.recipes.iter().all(|r| r.is_some()))
    }
}
