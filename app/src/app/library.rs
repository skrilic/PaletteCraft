//! Palettes and the colour library: choosing and making palettes, the library list with
//! its filters and groups, and which paint or library colour the editor shows.
use super::{App, Screen};
use crate::colour::to_hex;
use crate::palette::{self, LibColour, Medium, Palette};

/// How the colour library is grouped.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LibGroup {
    Brand,
    Use,
    /// One list, no groups.
    List,
}

impl LibGroup {
    pub const ALL: [LibGroup; 3] = [LibGroup::Brand, LibGroup::Use, LibGroup::List];

    pub fn label(self) -> &'static str {
        match self {
            LibGroup::Brand => "Brand",
            LibGroup::Use => "Use",
            LibGroup::List => "None",
        }
    }
}

/// A row of the colour library list.
pub enum LibRow {
    /// Group name and how many colours follow.
    Header(String, usize),
    /// A colour: `custom` is its index in the artist's library, `None` for a general colour.
    Colour { custom: Option<usize>, colour: LibColour },
}

impl App {
    pub fn select_medium(&mut self, m: Medium) {
        self.medium = m;
        let keep = self.palette_idx.filter(|&i| self.store.palettes.get(i).is_some_and(|p| p.medium == m));
        self.palette_idx = keep.or_else(|| self.store.palettes.iter().position(|p| p.medium == m));
        self.mix_dirty = true;
    }

    pub(super) fn palettes_changed(&mut self) {
        self.dirty = true;
        self.mix_dirty = true;
        self.lib_copies = None;
    }

    /// Library colour `li` changed from `before` to `after`: the palette paints that are it
    /// change the same way. They are found when the editing starts (or the palettes changed)
    /// and then followed, so a paint does not join just because typing passes its name.
    pub(super) fn update_palette_copies(&mut self, li: usize, before: &LibColour, after: &LibColour) {
        let still = |links: &[(usize, usize)]| {
            links.iter().all(|&(p, i)| self.store.palettes.get(p).and_then(|q| q.paints.get(i)).is_some_and(|x| x.is_colour(before)))
        };
        let known = matches!(&self.lib_copies, Some((l, links)) if *l == li && still(links));
        if !known {
            self.lib_copies = Some((li, self.store.paints_of(before)));
        }
        let Some((_, links)) = &self.lib_copies else { return };
        if links.is_empty() {
            return;
        }
        for &(p, i) in links {
            self.store.palettes[p].paints[i] = after.to_paint();
        }
        self.dirty = true;
        self.mix_dirty = true;
    }

    pub fn current_palette(&self) -> Option<&Palette> {
        self.palette_idx.and_then(|i| self.store.palettes.get(i))
    }

    /// "Use for painting" (or Enter in the palette list): palette `pi` on the Painting screen.
    pub(super) fn use_palette(&mut self, pi: usize) {
        self.medium = self.store.palettes[pi].medium;
        self.palette_idx = Some(pi);
        self.mix_dirty = true;
        self.screen = Screen::Painting;
    }

    pub(super) fn new_palette(&mut self, medium: Medium) {
        let n = self.store.palettes.iter().filter(|p| p.medium == medium).count() + 1;
        self.store.palettes.push(Palette { name: format!("{} {}", medium.label(), n), medium, paints: Vec::new() });
        let i = self.store.palettes.len() - 1;
        self.edit_palette = Some(i);
        self.edit_paint = None;
        self.palettes_changed();
        self.say(format!("New palette \"{}\": add paints from the library", self.store.palettes[i].name));
    }

    /// The colour library as listed: the artist's own colours and the general ones that pass
    /// the search and the use and brand filters (the colour being edited always does),
    /// with a header before each group.
    pub fn library_rows(&self) -> Vec<LibRow> {
        let q = self.lib_search.trim().to_lowercase();
        let mut items: Vec<(Option<usize>, LibColour)> = self
            .store
            .library
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, c)| (Some(i), c))
            .chain(palette::LIBRARY.iter().map(|lp| (None, LibColour::general(lp))))
            .collect();
        items.retain(|(ci, c)| {
            (ci.is_some() && *ci == self.lib_edit)
                || ((q.is_empty()
                    || c.name.to_lowercase().contains(&q)
                    || c.pigment.to_lowercase().contains(&q)
                    || c.brand.to_lowercase().contains(&q))
                    && self.lib_use.is_none_or(|m| c.has_use(m))
                    && self.lib_brand.as_ref().is_none_or(|b| palette::same_brand(b, c.brand_label())))
        });
        let colour_row = |(custom, colour): (Option<usize>, LibColour)| LibRow::Colour { custom, colour };
        let mut groups: Vec<(String, Vec<(Option<usize>, LibColour)>)> = Vec::new();
        match self.lib_group {
            LibGroup::List => return items.into_iter().map(colour_row).collect(),
            LibGroup::Brand => {
                for it in items {
                    match groups.iter_mut().find(|(k, _)| palette::same_brand(k, it.1.brand_label())) {
                        Some(g) => g.1.push(it),
                        None => groups.push((it.1.brand_label().to_string(), vec![it])),
                    }
                }
                // the artist's own brands first (A to Z), the general library last
                groups.sort_by_key(|(k, _)| (palette::same_brand(k, palette::GENERAL_BRAND), k.to_lowercase()));
            }
            LibGroup::Use => {
                let mut keyed: Vec<((usize, usize), String, Vec<_>)> = Vec::new();
                for it in items {
                    let label = it.1.uses_label();
                    match keyed.iter_mut().find(|(_, k, _)| *k == label) {
                        Some(g) => g.2.push(it),
                        None => keyed.push((it.1.uses_order(), label, vec![it])),
                    }
                }
                keyed.sort_by_key(|(order, _, _)| *order);
                groups = keyed.into_iter().map(|(_, k, v)| (k, v)).collect();
            }
        }
        let mut rows = Vec::new();
        for (name, members) in groups {
            rows.push(LibRow::Header(name, members.len()));
            rows.extend(members.into_iter().map(colour_row));
        }
        rows
    }

    /// Brands in the library for the brand filter and picker: the artist's own (A to Z), then "General".
    pub fn library_brands(&self) -> Vec<String> {
        let mut brands: Vec<String> = Vec::new();
        for c in &self.store.library {
            let b = c.brand_label();
            if !brands.iter().any(|k| palette::same_brand(k, b)) && !palette::same_brand(b, palette::GENERAL_BRAND) {
                brands.push(b.to_string());
            }
        }
        brands.sort_by_key(|b| b.to_lowercase());
        brands.push(palette::GENERAL_BRAND.to_string());
        brands
    }

    /// Opens colour `i` of the artist's library in the editor (or closes the editor).
    pub fn select_lib_colour(&mut self, i: Option<usize>) {
        self.lib_edit = i.filter(|&i| i < self.store.library.len());
        self.lib_copies = None;
        // leaving a new colour for anything else keeps it
        if self.lib_unsaved != self.lib_edit {
            self.lib_unsaved = None;
        }
        if let Some(i) = self.lib_edit {
            self.edit_paint = None;
            self.hex_edit = to_hex(self.store.library[i].color);
            self.lib_last_brand = self.store.library[i].brand.trim().to_string();
            self.lib_reveal = true;
        } else if let Some(p) = self.edit_paint {
            self.select_paint(Some(p));
        }
    }

    /// Adds a colour to the artist's library and opens it in the editor.
    pub fn add_lib_colour(&mut self, c: LibColour) {
        self.store.library.push(c);
        self.dirty = true;
        self.select_lib_colour(Some(self.store.library.len() - 1));
        self.lib_unsaved = self.lib_edit;
    }

    /// Brand for a new colour: the brand filter, else the brand edited last, else "My colours".
    pub(super) fn new_colour_brand(&self) -> String {
        match &self.lib_brand {
            Some(b) if !palette::same_brand(b, palette::GENERAL_BRAND) && !palette::same_brand(b, palette::NO_BRAND) => b.clone(),
            _ if !self.lib_last_brand.is_empty() => self.lib_last_brand.clone(),
            _ => palette::DEFAULT_BRAND.to_string(),
        }
    }

    /// Kinds of paint for a new colour: the use filter, else the edited palette's, else all.
    pub(super) fn new_colour_uses(&self) -> Vec<Medium> {
        if let Some(m) = self.lib_use {
            return vec![m];
        }
        match self.edit_palette.and_then(|p| self.store.palettes.get(p)) {
            Some(p) => vec![p.medium],
            None => Medium::ALL.to_vec(),
        }
    }

    pub fn select_paint(&mut self, i: Option<usize>) {
        if i.is_some() {
            self.lib_edit = None;
            self.lib_unsaved = None;
        }
        self.edit_paint = i;
        if let (Some(p), Some(i)) = (self.edit_palette, i) {
            if let Some(paint) = self.store.palettes.get(p).and_then(|pal| pal.paints.get(i)) {
                self.hex_edit = to_hex(paint.color);
            }
        }
    }
}
