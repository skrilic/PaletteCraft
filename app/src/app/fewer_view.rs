//! "Fewer paints..." beside the palette on the Painting screen: finds the fewest paints of
//! the palette whose recipes for the picture's colour levels are as good (`crate::fewer`),
//! shows them in the dialog and makes a palette of them, or leaves the others out of the
//! palette itself.

use super::App;
use super::dialog::{Confirm, Dialog};
use crate::fewer::{FEWER_DE_SLACK, FewerPaints};
use crate::palette::{self, Paint, Palette};
use crate::ui::{ACCENT, MUTED, TEXT};
use macroquad::prelude::Color;

/// Where the paints that are kept go: a palette that already has just them, or a new one.
enum Target {
    Existing(usize),
    New(String),
}

impl App {
    /// "Fewer paints...": starts looking (the dialog shows how far it got).
    pub(super) fn start_fewer(&mut self) {
        let (Some(c), Some(m)) = (&self.colours, &self.mixer) else {
            self.say("Open a picture first: Fewer paints looks for the paints its colour levels need");
            return;
        };
        if m.candidates.len() < 2 {
            self.say("This palette has too few paints to leave any out");
            return;
        }
        let f = FewerPaints::new(m.clone(), c.lab.clone(), c.share.clone(), self.max_paints as usize, self.allow_lighten, &self.recipes);
        self.fewer = Some(f);
        let title = "Fewer paints for this picture".to_string();
        self.dialog = Some(Dialog { title, lines: Vec::new(), confirm: Some(Confirm::FewerPaints), note: None });
    }

    /// The palette's paints that are kept, once the search is done and some can go.
    fn fewer_paints(&self) -> Option<Vec<Paint>> {
        let f = self.fewer.as_ref().filter(|f| f.done && !f.left_out().is_empty())?;
        let p = self.current_palette().filter(|p| p.paints.len() == f.keep.len())?;
        Some(p.paints.iter().zip(&f.keep).filter(|(_, k)| **k).map(|(q, _)| q.clone()).collect())
    }

    /// A palette of this paint type with just `paints`, or the name of a new one:
    /// "<palette> for <picture>".
    fn fewer_target(&self, paints: &[Paint]) -> Target {
        let medium = self.medium;
        if let Some(i) = self.store.palettes.iter().position(|p| p.medium == medium && p.paints == paints) {
            return Target::Existing(i);
        }
        let palette = self.current_palette().map(|p| p.name.as_str()).unwrap_or("Palette");
        let picture = self.img.as_ref().map(|i| i.name.as_str()).unwrap_or("this picture");
        let picture = std::path::Path::new(picture).file_stem().and_then(|s| s.to_str()).unwrap_or(picture);
        let name = format!("{palette} for {picture}");
        Target::New(palette::free_name(&name, |n| self.store.palettes.iter().any(|p| p.name == n)))
    }

    /// The dialog's text: how far the search got, or what it found.
    pub(super) fn fewer_lines(&self) -> Vec<(String, Color)> {
        let (Some(f), Some(p)) = (&self.fewer, self.current_palette()) else { return Vec::new() };
        let levels = f.base.len();
        if !f.done {
            return vec![
                (format!("Looking for the fewest paints of \"{}\" that mix the {levels} colour levels of this picture as well as all of them.", p.name), TEXT),
                (f.progress(), MUTED),
            ];
        }
        let Some(paints) = self.fewer_paints() else {
            return vec![(
                format!("Every paint of \"{}\" is needed: without any one of them, a colour level of this picture would match less well.", p.name),
                TEXT,
            )];
        };
        let names = |idx: Vec<usize>| idx.into_iter().map(|i| f.names()[i].clone()).collect::<Vec<_>>().join(", ");
        let kept: Vec<usize> = (0..f.keep.len()).filter(|&i| f.keep[i]).collect();
        let mut lines = vec![
            (format!("{} of the {} paints mix the {levels} colour levels of this picture as well as all of them:", paints.len(), f.keep.len()), TEXT),
            (format!("{}.", names(kept)), ACCENT),
            (format!("Not needed: {}.", names(f.left_out())), MUTED),
        ];
        lines.push(match f.largest_change() {
            Some((i, from, to)) => (
                format!(
                    "No colour level gets a worse match rating or a dE more than {FEWER_DE_SLACK:.0} higher. Most changed: level {}, from dE {from:.1} to {to:.1}.",
                    i + 1
                ),
                MUTED,
            ),
            None => ("The recipes stay as they are.".to_string(), MUTED),
        });
        let n = paints.len();
        lines.push(match self.fewer_target(&paints) {
            Target::Existing(i) => (
                format!("Use {n} paints: the palette \"{}\", which has just these paints, is used for this picture; \"{}\" stays as it is.", self.store.palettes[i].name, p.name),
                MUTED,
            ),
            Target::New(name) => (format!("Use {n} paints: a new palette \"{name}\" with these paints is used for this picture; \"{}\" stays as it is.", p.name), MUTED),
        });
        lines.push((format!("Update palette: the paints not needed are removed from \"{}\" itself, for every picture that uses it.", p.name), MUTED));
        lines
    }

    /// Label of the dialog's button that uses the paints found (`None` while looking, or
    /// when every paint is needed).
    pub(super) fn fewer_use_label(&self) -> Option<String> {
        self.fewer_paints().map(|p| format!("Use {} paints", p.len()))
    }

    /// "Use N paints": the palette with just the paints found is used for this picture.
    pub(super) fn use_fewer_paints(&mut self) {
        let Some(paints) = self.fewer_paints() else { return };
        self.fewer = None;
        let n = paints.len();
        let i = match self.fewer_target(&paints) {
            Target::Existing(i) => i,
            Target::New(name) => {
                self.store.palettes.push(Palette { name, medium: self.medium, paints });
                self.palettes_changed();
                self.store.palettes.len() - 1
            }
        };
        self.palette_idx = Some(i);
        self.edit_palette = Some(i);
        self.select_paint(None);
        self.mix_dirty = true;
        self.say(format!("This picture now uses \"{}\", {n} paints", self.store.palettes[i].name));
    }

    /// "Update palette": the paints not needed leave the palette itself (for every picture
    /// that uses it), which stays the one used for this picture.
    pub(super) fn update_fewer_paints(&mut self) {
        let (Some(paints), Some(i)) = (self.fewer_paints(), self.palette_idx) else { return };
        self.fewer = None;
        let n = paints.len();
        let gone = self.store.palettes[i].paints.len() - n;
        self.store.palettes[i].paints = paints;
        self.palettes_changed();
        self.edit_palette = Some(i);
        self.select_paint(None);
        let gone = if gone == 1 { "1 paint".to_string() } else { format!("{gone} paints") };
        self.say(format!("Removed {gone} not needed from \"{}\", which now has {n}", self.store.palettes[i].name));
    }
}
