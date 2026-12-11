//! Paint palettes the artist builds, the pigment library and saving to disk.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Medium {
    Watercolor,
    Acrylic,
    Oil,
}

impl Medium {
    pub const ALL: [Medium; 3] = [Medium::Watercolor, Medium::Acrylic, Medium::Oil];

    pub fn label(self) -> &'static str {
        match self {
            Medium::Watercolor => "Watercolor",
            Medium::Acrylic => "Acrylic",
            Medium::Oil => "Oil",
        }
    }

    /// Watercolor lightens with water over white paper; acrylic and oil with white paint.
    pub fn uses_water(self) -> bool {
        self == Medium::Watercolor
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Transparency {
    Transparent,
    HalfTransparent,
    Opaque,
}

impl Transparency {
    pub const ALL: [Transparency; 3] =
        [Transparency::Transparent, Transparency::HalfTransparent, Transparency::Opaque];

    pub fn label(self) -> &'static str {
        match self {
            Transparency::Transparent => "Transparent",
            Transparency::HalfTransparent => "Half-transparent",
            Transparency::Opaque => "Opaque",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Transparency::Transparent => "T",
            Transparency::HalfTransparent => "HT",
            Transparency::Opaque => "O",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Paint {
    pub name: String,
    pub pigment: String,
    pub transparency: Transparency,
    /// Masstone colour (sRGB) of the paint at full strength.
    pub color: [u8; 3],
    /// Tinting strength: how strongly the paint pulls a mixture (1 = average).
    #[serde(default = "one")]
    pub strength: f32,
    /// Brand of the library colour it was added from ("General" for the general library,
    /// empty for a paint typed in). With name, pigment and transparency it says which library
    /// colour the paint is: see `Paint::is_colour`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub brand: String,
}

fn one() -> f32 {
    1.0
}

impl Paint {
    pub fn is_white(&self) -> bool {
        let p = self.pigment.to_uppercase();
        p.starts_with("PW") && !p.contains('+')
    }

    pub fn title(&self) -> String {
        if self.pigment.trim().is_empty() {
            self.name.clone()
        } else {
            format!("{} {}", self.name, self.pigment)
        }
    }

    /// Whether this paint is library colour `c`: the same name, pigment, transparency and
    /// brand (names, codes and brands compare without case and surrounding spaces).
    pub fn is_colour(&self, c: &LibColour) -> bool {
        same_text(&self.name, &c.name)
            && same_text(&self.pigment, &c.pigment)
            && self.transparency == c.transparency
            && same_brand(&self.brand, &c.brand)
    }
}

/// Names and pigment codes compare without case and surrounding spaces.
fn same_text(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Palette {
    pub name: String,
    pub medium: Medium,
    pub paints: Vec<Paint>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Store {
    pub version: u32,
    pub palettes: Vec<Palette>,
    /// The artist's own colour library (editable), shown with the fixed general `LIBRARY`.
    /// Palettes saved before it existed load with an empty one.
    #[serde(default)]
    pub library: Vec<LibColour>,
}

/// Brand shown for the fixed general library.
pub const GENERAL_BRAND: &str = "General";
/// Brand given to a new colour when nothing else suggests one.
pub const DEFAULT_BRAND: &str = "My colours";
/// Group name for colours without a brand.
pub const NO_BRAND: &str = "No brand";

/// A colour in the artist's own library: like a palette paint, plus its brand (or the
/// name of the artist's own library) and the kinds of paint it is made for.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LibColour {
    pub name: String,
    /// Pigment code(s), e.g. "PR206" or "PB29+PV19".
    pub pigment: String,
    pub transparency: Transparency,
    /// Masstone colour (sRGB).
    pub color: [u8; 3],
    #[serde(default = "one")]
    pub strength: f32,
    /// Brand or library name, e.g. "My colours".
    #[serde(default)]
    pub brand: String,
    /// Watercolor, acrylic and/or oil (at least one).
    #[serde(default = "all_media")]
    pub uses: Vec<Medium>,
}

fn all_media() -> Vec<Medium> {
    Medium::ALL.to_vec()
}

impl LibColour {
    pub fn to_paint(&self) -> Paint {
        Paint {
            name: self.name.clone(),
            pigment: self.pigment.clone(),
            transparency: self.transparency,
            color: self.color,
            strength: self.strength,
            brand: self.brand.clone(),
        }
    }

    pub fn from_paint(p: &Paint, brand: &str, uses: Vec<Medium>) -> Self {
        LibColour {
            name: p.name.clone(),
            pigment: p.pigment.clone(),
            transparency: p.transparency,
            color: p.color,
            strength: p.strength,
            brand: brand.to_string(),
            uses,
        }
    }

    /// A colour of the fixed general library, as a library colour for every kind of paint.
    pub fn general(lp: &LibraryPigment) -> Self {
        LibColour {
            name: lp.name.to_string(),
            pigment: lp.code.to_string(),
            transparency: lp.transparency,
            color: lp.color,
            strength: lp.strength,
            brand: GENERAL_BRAND.to_string(),
            uses: all_media(),
        }
    }

    /// Brand as shown and grouped: trimmed, "No brand" when empty.
    pub fn brand_label(&self) -> &str {
        let b = self.brand.trim();
        if b.is_empty() { NO_BRAND } else { b }
    }

    pub fn has_use(&self, m: Medium) -> bool {
        self.uses.contains(&m)
    }

    /// Group name when grouped by use: "Watercolor", "Acrylic + Oil", or "Any paint" for all three.
    pub fn uses_label(&self) -> String {
        let uses: Vec<&str> = Medium::ALL.iter().filter(|m| self.has_use(**m)).map(|m| m.label()).collect();
        match uses.len() {
            0 => "No use set".to_string(),
            3 => "Any paint".to_string(),
            _ => uses.join(" + "),
        }
    }

    /// Order of the use groups: single kinds first (watercolor, acrylic, oil), then pairs, then any.
    pub fn uses_order(&self) -> (usize, usize) {
        let first = Medium::ALL.iter().position(|m| self.has_use(*m)).unwrap_or(3);
        let n = Medium::ALL.iter().filter(|m| self.has_use(**m)).count();
        (if n == 0 { 4 } else { n }, first)
    }
}

/// Brands compare without case and surrounding spaces.
pub fn same_brand(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// A few colours of the artist's own library, for screenshots (`--my-colours`).
pub fn sample_library() -> Vec<LibColour> {
    let mk = |name: &str, code: &str, t: Transparency, color: [u8; 3], brand: &str, uses: &[Medium]| LibColour {
        name: name.into(),
        pigment: code.into(),
        transparency: t,
        color,
        strength: 1.0,
        brand: brand.into(),
        uses: uses.to_vec(),
    };
    vec![
        mk("Opera Rose", "PR122+BV10", Transparency::Transparent, [226, 70, 140], "My colours", &[Medium::Watercolor]),
        mk("Green Gold", "PY129", Transparency::Transparent, [160, 150, 40], "My colours", &[Medium::Watercolor, Medium::Acrylic]),
        mk("Shadow Violet", "PB29+PR101", Transparency::HalfTransparent, [92, 80, 118], "Studio Line", &[Medium::Watercolor]),
        mk("Warm Grey", "PW6+PBk11+PBr7", Transparency::Opaque, [150, 142, 130], "Studio Line", &[Medium::Acrylic, Medium::Oil]),
    ]
}

pub struct LibraryPigment {
    pub name: &'static str,
    pub code: &'static str,
    pub color: [u8; 3],
    pub transparency: Transparency,
    pub strength: f32,
}

use Transparency::{HalfTransparent as HT, Opaque as OP, Transparent as TR};

const fn lp(name: &'static str, code: &'static str, color: [u8; 3], transparency: Transparency, strength: f32) -> LibraryPigment {
    LibraryPigment { name, code, color, transparency, strength }
}

/// Common artist pigments with approximate masstone colours (estimated, not measured).
pub const LIBRARY: &[LibraryPigment] = &[
    lp("Hansa Yellow Light", "PY3", [246, 226, 70], TR, 1.0),
    lp("Lemon Yellow", "PY175", [240, 228, 78], TR, 0.9),
    lp("Cadmium Yellow Light", "PY35", [250, 214, 38], OP, 1.0),
    lp("Cadmium Yellow Medium", "PY35", [247, 190, 30], OP, 1.0),
    lp("Yellow Deep", "PY35", [242, 162, 24], OP, 1.0),
    lp("New Gamboge", "PY153", [232, 160, 30], HT, 1.0),
    lp("Indian Yellow", "PY139", [228, 148, 28], HT, 1.0),
    lp("Quinacridone Gold", "PO49", [190, 120, 32], TR, 1.0),
    lp("Yellow Ochre", "PY43", [200, 152, 70], OP, 0.8),
    lp("Naples Yellow", "PW6+PY35", [232, 206, 140], OP, 0.6),
    lp("Raw Sienna", "PBr7", [182, 120, 58], HT, 0.8),
    lp("Burnt Sienna", "PBr7", [142, 72, 42], TR, 1.0),
    lp("Burnt Umber", "PBr7", [90, 58, 38], HT, 1.0),
    lp("Raw Umber", "PBr7", [104, 84, 60], HT, 0.9),
    lp("Venetian Red", "PR101", [150, 58, 42], OP, 1.0),
    lp("Cadmium Orange", "PO20", [236, 104, 30], OP, 1.0),
    lp("Pyrrole Orange", "PO73", [240, 90, 33], HT, 1.2),
    lp("Cadmium Red Light", "PR108", [226, 64, 42], OP, 1.0),
    lp("Cadmium Red Medium", "PR108", [198, 44, 40], OP, 1.0),
    lp("Pyrrole Scarlet", "PR255", [218, 58, 44], HT, 1.2),
    lp("Pyrrole Red", "PR254", [204, 43, 42], HT, 1.3),
    lp("Quinacridone Rose", "PV19", [196, 48, 94], TR, 1.1),
    lp("Quinacridone Magenta", "PR122", [160, 40, 90], TR, 1.2),
    lp("Crimson", "PR206", [140, 32, 52], TR, 1.2),
    lp("Alizarin Crimson", "PR83", [138, 28, 48], TR, 1.3),
    lp("Perylene Maroon", "PR179", [108, 30, 36], TR, 1.3),
    lp("Dioxazine Violet", "PV23", [60, 32, 76], TR, 2.0),
    lp("Ultramarine Blue", "PB29", [42, 60, 156], TR, 1.0),
    lp("Cobalt Blue", "PB28", [46, 92, 170], HT, 0.7),
    lp("Cerulean Blue", "PB36", [48, 128, 176], OP, 0.7),
    lp("Phthalo Blue", "PB15:3", [14, 63, 122], TR, 2.5),
    lp("Prussian Blue", "PB27", [27, 46, 74], TR, 2.0),
    lp("Indanthrone Blue", "PB60", [31, 38, 80], TR, 1.6),
    lp("Cobalt Teal", "PG50", [59, 167, 154], HT, 0.7),
    lp("Phthalo Green", "PG7", [11, 90, 74], TR, 2.5),
    lp("Viridian", "PG18", [30, 110, 90], TR, 0.8),
    lp("Chromium Oxide Green", "PG17", [90, 122, 74], OP, 0.8),
    lp("Sap Green", "PG7+PY150", [74, 106, 42], HT, 1.0),
    lp("Payne's Grey", "PBk6+PB29", [58, 65, 80], HT, 1.2),
    lp("Neutral Tint", "PBk6+PV19+PB15", [52, 54, 58], TR, 1.4),
    lp("Ivory Black", "PBk9", [38, 36, 34], HT, 1.2),
    lp("Mars Black", "PBk11", [30, 30, 30], OP, 1.5),
    lp("Titanium White", "PW6", [246, 246, 242], OP, 1.0),
    lp("Zinc White", "PW4", [242, 242, 238], HT, 0.5),
    lp("Chinese White", "PW4", [242, 242, 238], OP, 0.5),
];

pub fn lib_paint(name: &str) -> Paint {
    let p = LIBRARY.iter().find(|p| p.name == name).expect("library pigment");
    Paint {
        name: p.name.to_string(),
        pigment: p.code.to_string(),
        transparency: p.transparency,
        color: p.color,
        strength: p.strength,
        brand: GENERAL_BRAND.to_string(),
    }
}

/// A paint typed in by the artist (no brand), with the colour of library pigment `base`.
fn custom(name: &str, code: &str, transparency: Transparency, base: &str) -> Paint {
    let mut p = lib_paint(base);
    p.name = name.to_string();
    p.pigment = code.to_string();
    p.transparency = transparency;
    p.brand = String::new();
    p
}

/// Starter palettes, following the artist's own example for "Watercolor 1".
pub fn default_store() -> Store {
    let wc1 = Palette {
        name: "Watercolor 1".into(),
        medium: Medium::Watercolor,
        paints: vec![
            custom("Crimson", "PR206", TR, "Crimson"),
            custom("Cobalt Blue", "PB28", HT, "Cobalt Blue"),
            custom("Yellow Deep", "PY35", OP, "Yellow Deep"),
            lib_paint("Lemon Yellow"),
            lib_paint("Ultramarine Blue"),
            lib_paint("Burnt Sienna"),
            lib_paint("Phthalo Green"),
        ],
    };
    let wc2 = Palette {
        name: "Watercolor 2".into(),
        medium: Medium::Watercolor,
        paints: vec![
            lib_paint("Hansa Yellow Light"),
            lib_paint("Quinacridone Rose"),
            lib_paint("Phthalo Blue"),
            lib_paint("Raw Sienna"),
            lib_paint("Burnt Umber"),
        ],
    };
    let ac1 = Palette {
        name: "Acrylic 1".into(),
        medium: Medium::Acrylic,
        paints: vec![
            lib_paint("Titanium White"),
            lib_paint("Cadmium Yellow Medium"),
            lib_paint("Cadmium Red Medium"),
            lib_paint("Quinacridone Magenta"),
            lib_paint("Ultramarine Blue"),
            lib_paint("Phthalo Blue"),
            lib_paint("Yellow Ochre"),
            lib_paint("Burnt Umber"),
            lib_paint("Mars Black"),
        ],
    };
    let ac2 = Palette {
        name: "Acrylic 2".into(),
        medium: Medium::Acrylic,
        paints: vec![
            lib_paint("Titanium White"),
            lib_paint("Hansa Yellow Light"),
            lib_paint("Pyrrole Red"),
            lib_paint("Phthalo Blue"),
            lib_paint("Phthalo Green"),
        ],
    };
    let oil1 = Palette {
        name: "Oil 1".into(),
        medium: Medium::Oil,
        paints: vec![
            lib_paint("Titanium White"),
            lib_paint("Cadmium Yellow Light"),
            lib_paint("Yellow Ochre"),
            lib_paint("Cadmium Red Light"),
            lib_paint("Alizarin Crimson"),
            lib_paint("Ultramarine Blue"),
            lib_paint("Burnt Sienna"),
            lib_paint("Ivory Black"),
        ],
    };
    let mut store = Store { version: 1, palettes: vec![wc1, wc2, ac1, ac2, oil1], library: Vec::new() };
    store.fill_paint_brands(&[]);
    store
}

/// Name of the saved palettes (see `storage`).
const STORE_FILE: &str = "palettes.json";

/// Loads saved palettes; the bool is true when nothing was saved yet (first start).
pub fn load_store() -> (Store, bool) {
    match crate::storage::read(STORE_FILE).and_then(|text| serde_json::from_str::<Store>(&text).ok()) {
        Some(mut store) => {
            store.fill_paint_brands(&[]);
            (store, false)
        }
        None => (default_store(), true),
    }
}

pub fn save_store(store: &Store) -> Result<(), String> {
    let text = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    crate::storage::write(STORE_FILE, &text)
}

/// Suggested name of an exported palettes file.
pub const EXPORT_FILE_NAME: &str = "PaletteCraft palettes.json";
/// Written into an exported file, so it says what it is.
const EXPORT_APP: &str = "PaletteCraft";

/// "Export palettes...": all palettes and the artist's own library colours, to take to
/// another device. "Import palettes..." also reads a `palettes.json` from the settings
/// folder, which has the same fields (without `app`).
#[derive(Serialize, Deserialize)]
struct PaletteFile {
    #[serde(default)]
    app: String,
    version: u32,
    palettes: Vec<Palette>,
    #[serde(default)]
    library: Vec<LibColour>,
}

/// What an import added: names of the palettes and library colours (as added).
#[derive(Debug, PartialEq, Default)]
pub struct Imported {
    pub palettes: Vec<String>,
    pub colours: Vec<String>,
    /// Palettes and colours left out because the same ones are already there.
    pub same: usize,
}

/// Whether `have` is `name`, or `name` renamed by an earlier import ("name (2)").
fn same_name(have: &str, name: &str) -> bool {
    have == name
        || have
            .strip_prefix(name)
            .and_then(|r| r.strip_prefix(" ("))
            .and_then(|r| r.strip_suffix(')'))
            .is_some_and(|n| n.parse::<u32>().is_ok())
}

/// `name`, or with " (2)", " (3)", ... after it, whichever `taken` does not refuse first.
pub fn free_name(name: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(name) {
        return name.to_string();
    }
    (2..).map(|n| format!("{name} ({n})")).find(|n| !taken(n)).unwrap()
}

impl Store {
    /// Paints in the palettes that are library colour `c` (see `Paint::is_colour`), as
    /// (palette, paint) indexes.
    pub fn paints_of(&self, c: &LibColour) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for (pi, p) in self.palettes.iter().enumerate() {
            for (i, x) in p.paints.iter().enumerate() {
                if x.is_colour(c) {
                    out.push((pi, i));
                }
            }
        }
        out
    }

    /// Takes library colour `c` out of every palette; returns the names of the palettes it was in.
    pub fn remove_from_palettes(&mut self, c: &LibColour) -> Vec<String> {
        let mut names = Vec::new();
        for p in &mut self.palettes {
            let n = p.paints.len();
            p.paints.retain(|x| !x.is_colour(c));
            if p.paints.len() < n {
                names.push(p.name.clone());
            }
        }
        names
    }

    /// Paints saved before paints had a brand get the brand of the library colour they are
    /// a copy of (the same name, pigment, transparency, colour and strength), when the
    /// general library, the own library and `more` agree on one.
    pub fn fill_paint_brands(&mut self, more: &[LibColour]) {
        let general: Vec<LibColour> = LIBRARY.iter().map(LibColour::general).collect();
        let lib: Vec<&LibColour> = self.library.iter().chain(more).chain(&general).collect();
        for p in self.palettes.iter_mut().flat_map(|p| p.paints.iter_mut()) {
            if !p.brand.trim().is_empty() {
                continue;
            }
            let mut brands = lib.iter().filter(|c| {
                same_text(&c.name, &p.name)
                    && same_text(&c.pigment, &p.pigment)
                    && c.transparency == p.transparency
                    && c.color == p.color
                    && c.strength == p.strength
            });
            if let Some(first) = brands.next() {
                if brands.all(|c| same_brand(&c.brand, &first.brand)) {
                    p.brand = first.brand.clone();
                }
            }
        }
    }

    /// The palettes and own library colours as an export file.
    pub fn export_json(&self) -> String {
        let file = PaletteFile { app: EXPORT_APP.into(), version: self.version, palettes: self.palettes.clone(), library: self.library.clone() };
        serde_json::to_string_pretty(&file).unwrap_or_default()
    }

    /// Adds the palettes and library colours of an exported file (nothing is replaced). One
    /// the same as one already here is left out; one whose name is taken gets " (2)" etc.
    pub fn import_json(&mut self, text: &str) -> Result<Imported, String> {
        let file: PaletteFile = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|_| "it is not a PaletteCraft palettes file".to_string())?;
        let mut done = Imported::default();
        // paints of files saved before paints had a brand get the brand of their colour
        let mut incoming = Store { version: file.version, palettes: file.palettes, library: Vec::new() };
        incoming.fill_paint_brands(&[&file.library[..], &self.library[..]].concat());
        for mut p in incoming.palettes {
            p.name = p.name.trim().to_string();
            let same = |q: &Palette| same_name(&q.name, &p.name) && q.medium == p.medium && q.paints == p.paints;
            if self.palettes.iter().any(same) {
                done.same += 1;
                continue;
            }
            p.name = free_name(&p.name, |n| self.palettes.iter().any(|q| q.name == n));
            done.palettes.push(p.name.clone());
            self.palettes.push(p);
        }
        for mut c in file.library {
            if c.uses.is_empty() {
                c.uses = all_media();
            }
            c.name = c.name.trim().to_string();
            let same = |q: &LibColour| same_name(&q.name, &c.name) && LibColour { name: c.name.clone(), ..q.clone() } == c;
            if self.library.iter().any(same) {
                done.same += 1;
                continue;
            }
            let brand = c.brand.clone();
            c.name = free_name(&c.name, |n| self.library.iter().any(|q| q.name == n && q.brand == brand));
            done.colours.push(c.name.clone());
            self.library.push(c);
        }
        Ok(done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Exporting and importing into the same store adds nothing; into another, everything.
    #[test]
    fn export_import_round_trip() {
        let mut s = default_store();
        s.library.push(LibColour {
            name: "Opera Rose".into(),
            pigment: "PR122+BV10".into(),
            transparency: Transparency::Transparent,
            color: [226, 70, 140],
            strength: 1.0,
            brand: "My colours".into(),
            uses: vec![Medium::Watercolor],
        });
        let text = s.export_json();
        let before = s.palettes.len();
        assert_eq!(s.import_json(&text), Ok(Imported { palettes: vec![], colours: vec![], same: before + 1 }));
        assert_eq!(s.palettes.len(), before);

        let mut other = Store { version: 1, palettes: Vec::new(), library: Vec::new() };
        let done = other.import_json(&text).unwrap();
        assert_eq!((done.palettes.len(), done.colours.len()), (before, 1));
        assert_eq!(other.palettes, s.palettes);
        assert_eq!(other.library, s.library);
    }

    /// A changed palette or colour with a name already taken comes in renamed, not replacing.
    #[test]
    fn import_renames_on_clash() {
        let mut s = default_store();
        let mut changed = s.clone();
        changed.palettes[0].paints.pop();
        let name = s.palettes[0].name.clone();
        let done = s.import_json(&changed.export_json()).unwrap();
        assert_eq!(done.palettes, vec![format!("{name} (2)")]);
        assert_eq!(s.palettes.last().unwrap().name, format!("{name} (2)"));
        assert!(s.import_json(&changed.export_json()).unwrap().palettes.is_empty());
        assert!(s.import_json("{\"pictures\": []}").is_err());
        assert!(s.import_json("not json").is_err());
    }

    /// A palettes.json from the settings folder (no "app" field) can be imported too.
    #[test]
    fn import_reads_settings_file() {
        let old = r#"{"version":1,"palettes":[{"name":"W","medium":"Watercolor","paints":[]}]}"#;
        let mut s = default_store();
        assert_eq!(s.import_json(old).unwrap().palettes, vec!["W".to_string()]);
    }

    /// palettes.json saved before the colour library existed still loads, with an empty library.
    #[test]
    fn old_palettes_file_loads_without_library() {
        let old = r#"{"version":1,"palettes":[{"name":"W","medium":"Watercolor","paints":[
            {"name":"Crimson","pigment":"PR206","transparency":"Transparent","color":[140,32,52]}]}]}"#;
        let s: Store = serde_json::from_str(old).unwrap();
        assert_eq!(s.palettes[0].paints[0].name, "Crimson");
        assert!(s.library.is_empty());
    }

    /// The artist's own colours survive saving and loading; a colour saved without brand or
    /// uses gets no brand and every kind of paint.
    #[test]
    fn library_round_trips() {
        let mut s = default_store();
        s.library = sample_library();
        let text = serde_json::to_string_pretty(&s).unwrap();
        let back: Store = serde_json::from_str(&text).unwrap();
        assert_eq!(back.library, s.library);
        let bare = r#"{"name":"X","pigment":"PY3","transparency":"Opaque","color":[1,2,3]}"#;
        let c: LibColour = serde_json::from_str(bare).unwrap();
        assert_eq!(c.brand_label(), NO_BRAND);
        assert_eq!(c.uses, Medium::ALL.to_vec());
        assert_eq!(c.uses_label(), "Any paint");
    }

    #[test]
    fn brands_and_uses_group_sensibly() {
        assert!(same_brand(" My Colours ", "my colours"));
        let lib = sample_library();
        assert_eq!(lib[1].uses_label(), "Watercolor + Acrylic");
        assert!(lib[0].uses_order() < lib[1].uses_order());
        assert!(lib[1].uses_order() < LibColour::general(&LIBRARY[0]).uses_order());
    }

    /// A palette paint is a library colour when name, pigment, transparency and brand agree
    /// (without case and surrounding spaces); deleting the colour takes it out of palettes.
    #[test]
    fn paints_know_their_library_colour() {
        let mut s = default_store();
        let c = LibColour { brand: "My colours".into(), ..LibColour::general(&LIBRARY[0]) };
        let mut copy = c.to_paint();
        copy.name = format!(" {} ", copy.name.to_uppercase());
        copy.color = [1, 2, 3];
        assert!(copy.is_colour(&c));
        assert!(!c.to_paint().is_colour(&LibColour::general(&LIBRARY[0])));
        s.palettes[0].paints.push(copy);
        s.palettes[2].paints.push(c.to_paint());
        assert_eq!(s.paints_of(&c), vec![(0, s.palettes[0].paints.len() - 1), (2, s.palettes[2].paints.len() - 1)]);
        let names = s.remove_from_palettes(&c);
        assert_eq!(names, vec![s.palettes[0].name.clone(), s.palettes[2].name.clone()]);
        assert!(s.paints_of(&c).is_empty());
    }

    /// Paints saved without a brand get the brand of the library colour they are an exact
    /// copy of; typed-in paints and ambiguous ones stay without.
    #[test]
    fn old_paints_get_their_brand() {
        let s = default_store();
        assert_eq!(s.palettes[0].paints[3].brand, GENERAL_BRAND);
        let old = r#"{"version":1,"palettes":[{"name":"W","medium":"Watercolor","paints":[
            {"name":"Lemon Yellow","pigment":"PY3","transparency":"Transparent","color":[0,0,0]},
            {"name":"Opera Rose","pigment":"PR122","transparency":"Transparent","color":[226,70,140]},
            {"name":"Twin","pigment":"PB29","transparency":"Transparent","color":[1,1,1]}]}],
            "library":[
            {"name":"Opera Rose","pigment":"PR122","transparency":"Transparent","color":[226,70,140],"brand":"Mine"},
            {"name":"Twin","pigment":"PB29","transparency":"Transparent","color":[1,1,1],"brand":"A"},
            {"name":"Twin","pigment":"PB29","transparency":"Transparent","color":[1,1,1],"brand":"B"}]}"#;
        let mut s: Store = serde_json::from_str(old).unwrap();
        s.fill_paint_brands(&[]);
        let brands: Vec<&str> = s.palettes[0].paints.iter().map(|p| p.brand.as_str()).collect();
        assert_eq!(brands, ["", "Mine", ""]);
        // a paint without brand is written without the field
        assert!(!serde_json::to_string(&s.palettes[0].paints[0]).unwrap().contains("brand"));
    }
}
