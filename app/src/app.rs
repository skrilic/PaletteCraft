//! The two screens: Palettes (build paint palettes) and Painting (study the picture, get recipes).

pub mod dialog;
mod derived;
mod export;
mod fewer_view;
mod library;
mod painting_view;
mod palettes_view;
mod picture;
mod recipe_text;
mod settings;
mod top_bar;
mod update_view;

pub use library::{LibGroup, LibRow};

use crate::colour::to_hex;
use crate::grid::{Overlay, OverlaySettings};
use crate::imgproc::{self, Analysis, ColourLevels, ValueLevels};
use crate::km::{Method, MixModel, Mixer, Recipe, match_label};
use crate::palette::{self, LibColour, Medium, Store, Transparency};
use crate::recent::{self, Recent};
use crate::ui::{self, BG, BORDER, MUTED, PANEL, Pick, TEXT, Ui, WARN, col};
use image::RgbImage;
use macroquad::prelude::*;

pub const TOP_BAR: f32 = 52.0;
pub const LEFT_W: f32 = 250.0;
pub const RIGHT_W: f32 = 430.0;
pub const BOTTOM_STRIP: f32 = 58.0;
pub const RECIPE_ROW_H: f32 = 66.0;
/// Recipe row on a narrow panel, where the paints may take two lines.
pub const RECIPE_ROW_H_NARROW: f32 = 84.0;
/// Time per frame spent on recipe search, so the window stays responsive.
pub const RECIPE_BUDGET_MS: f64 = 12.0;
/// Below this window width (logical px) the compact layout is used: one pane at a time,
/// chosen in a bar under the top bar (phones, tablets held upright, narrow windows).
pub const COMPACT_W: f32 = 900.0;
/// Height of the compact layout's pane bar.
pub const PANE_BAR: f32 = 44.0;
/// Compact layout: height of the clicked-spot card under the picture.
pub const PICKED_CARD_H: f32 = 104.0;
/// Painting screen, desktop layout: below this window width the side panels start folded
/// (`PANEL_RAIL`), so the picture keeps its room; from it on they start open.
pub const PANELS_FOLD_W: f32 = 1200.0;
/// Width of a folded side panel: a rail with an arrow and the panel's name that opens it.
pub const PANEL_RAIL: f32 = 32.0;
/// Canvas zoom: factor per mouse wheel notch (about the pointer), per "+" / "-" press, and
/// the largest zoom (1 = the whole picture fits the canvas).
pub const ZOOM_WHEEL: f32 = 1.18;
pub const ZOOM_STEP: f32 = 1.25;
pub const ZOOM_MAX: f32 = 8.0;

pub const CROP_ASPECTS: [(&str, f32); 9] = [
    ("Free", 0.0),
    ("1:1", 1.0),
    ("4:5", 0.8),
    ("3:4", 0.75),
    ("2:3", 0.6667),
    ("5:4", 1.25),
    ("4:3", 1.3333),
    ("3:2", 1.5),
    ("16:9", 1.7778),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Palettes,
    Painting,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum View {
    Original,
    Greyscale,
    Values,
    Colours,
    Contours,
    /// The colour levels, each in the colour its recipe mixes from the chosen palette.
    Mixes,
}

impl View {
    /// In the order of the view buttons (two per row): "Palette mixes" comes under "Colour levels".
    pub const ALL: [View; 6] = [View::Original, View::Greyscale, View::Values, View::Colours, View::Contours, View::Mixes];
    pub fn label(self) -> &'static str {
        match self {
            View::Original => "Original",
            View::Greyscale => "Greyscale",
            View::Values => "Value levels",
            View::Colours => "Colour levels",
            View::Contours => "Contours",
            View::Mixes => "Palette mixes",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            View::Original => "view_original",
            View::Greyscale => "view_grey",
            View::Values => "view_values",
            View::Colours => "view_colours",
            View::Contours => "view_contours",
            View::Mixes => "view_mixes",
        }
    }

    /// The picture is shown in colour levels (as found, or as the palette mixes them): a
    /// click picks out a level, and the strip under the picture shows the levels.
    pub fn is_levels(self) -> bool {
        matches!(self, View::Colours | View::Mixes)
    }
}

pub struct LoadedImage {
    pub name: String,
    pub original: RgbImage,
    pub crop: Option<(u32, u32, u32, u32)>,
    /// Working copy of the (cropped) original, as it is: "Hold: Original" shows it.
    pub plain: RgbImage,
    /// `plain`, adjusted for painting when `adjusted` says so: everything is studied in it.
    pub work: RgbImage,
    pub analysis: Analysis,
    /// Medium and detail step `work` is adjusted for, if it is.
    pub adjusted: Option<(Medium, i32)>,
}


#[derive(Clone, Copy)]
enum CropDrag {
    New(Vec2),
    Move(Vec2),
    Corner(usize),
}

pub struct Picked {
    pub pos: Vec2,
    pub srgb: [u8; 3],
    pub recipe: Option<Recipe>,
}

pub struct App {
    pub store: Store,
    pub persist: bool,
    dirty: bool,
    pub screen: Screen,
    pub medium: Medium,
    pub palette_idx: Option<usize>,
    /// "Adjust for <medium>": the picture is prepared for painting in the chosen medium
    /// (`adjust::apply`), with detail step `adjust_detail`.
    pub adjust: bool,
    pub adjust_detail: i32,
    /// A mouse button or finger is down this frame: the picture follows the Detail slider
    /// when it is let go (each step takes a few hundred ms in the browser).
    pointer_held: bool,

    pub edit_palette: Option<usize>,
    pub edit_paint: Option<usize>,
    hex_edit: String,
    pub lib_search: String,
    /// First row shown of the colour library list.
    pub lib_scroll: usize,
    /// Row of the colour library list (in `library_rows`) with the keyboard cursor: Enter adds it.
    pub lib_cursor: Option<usize>,
    /// Colour library filters: kind of paint (None = all) and brand (None = all, kept as text).
    pub lib_use: Option<Medium>,
    pub lib_brand: Option<String>,
    pub lib_group: LibGroup,
    /// Colour of the artist's own library open in the editor (index in `store.library`).
    pub lib_edit: Option<usize>,
    /// Colour just added ("+ New colour" or "Save to my colour library") and not yet saved:
    /// its editor offers Cancel (remove it again) and Save instead of Delete and Done.
    pub lib_unsaved: Option<usize>,
    /// Brand of the colour edited last, given to the next new colour.
    lib_last_brand: String,
    /// Scroll the library list to the edited colour on the next frame.
    lib_reveal: bool,
    /// Palette paints (palette, paint) that are the library colour being edited (index
    /// first): its changes are copied into them. Found again when the palettes change.
    lib_copies: Option<(usize, Vec<(usize, usize)>)>,
    /// First row shown of the paint list.
    pub paint_scroll: usize,

    pub img: Option<LoadedImage>,
    pub view: View,
    pub value_levels: i32,
    pub colour_levels: i32,
    pub values: Option<ValueLevels>,
    pub colours: Option<ColourLevels>,
    /// Contour (edge) map of the working copy, computed when shown.
    pub contours: Option<Vec<bool>>,
    pub contour_detail: i32,
    /// Draw the contour lines over the other views too.
    pub contours_on_top: bool,
    texture: Option<Texture2D>,
    orig_tex: Option<Texture2D>,
    tex_dirty: bool,
    pub display_rgba: Vec<u8>,
    crop_tex: Option<Texture2D>,
    /// The level colours the Palette mixes view was last drawn with (empty in other views).
    shown_mixes: Vec<[u8; 3]>,
    pub highlight: Option<usize>,
    pub overlay: OverlaySettings,
    pub overlay_segments: usize,

    pub cropping: bool,
    crop_aspect: usize,
    pub crop_sel: Option<Rect>,
    crop_drag: Option<CropDrag>,

    pub mixer: Option<Mixer>,
    mix_dirty: bool,
    pub recipes: Vec<Option<Recipe>>,
    pub max_paints: i32,
    pub allow_lighten: bool,
    /// Spectral or RGB Kubelka-Munk.
    pub mix_model: MixModel,
    /// Recipes as mixtures or as glazes (transparent layers).
    pub method: Method,
    pub picked: Option<Picked>,
    /// "Fewer paints...": the search for the fewest paints of the palette (while its dialog is open).
    pub fewer: Option<crate::fewer::FewerPaints>,
    /// First row shown of the recipe list.
    pub recipe_scroll: usize,
    /// Recipe row with the keyboard cursor (the highlighted colour level when there is one).
    pub recipe_cursor: Option<usize>,

    status: String,
    status_until: f64,
    /// Where "Export PDF" saves without asking (used by the self-test).
    pub export_path_override: Option<std::path::PathBuf>,
    /// File "Export..." writes and "Import..." reads instead of asking (self-test).
    pub palette_file_override: Option<std::path::PathBuf>,
    /// Confirmation or notice shown over everything (`app/dialog.rs`).
    pub dialog: Option<dialog::Dialog>,
    last_export_dir: Option<std::path::PathBuf>,
    pub canvas_rect: Rect,
    /// Pictures opened lately, newest first, with their settings (saved only when `persist`).
    pub recent: Recent,
    /// Key in `recent` of the open picture; `None` for the sample or a dropped picture without a file.
    pub picture_path: Option<std::path::PathBuf>,
    /// Compact layout: pane shown on the Painting screen (Picture, Adjust, Recipes)...
    pub pane_painting: usize,
    /// ...and on the Palettes screen (Palettes, Paints, Edit & library).
    pub pane_palettes: usize,
    /// Compact layout: how far the current pane is scrolled (px).
    pane_scroll: f32,
    /// Desktop panel scroll offsets (px): the Painting screen's left panel, the Palettes
    /// screen's palette column and editor column.
    pub left_scroll: f32,
    pub palette_scroll: f32,
    pub editor_scroll: f32,
    /// Painting screen, desktop layout: the artist's choice to show (true) or fold (false)
    /// the left (picture) and right (paints and recipes) panels; `None` follows the window
    /// width (`PANELS_FOLD_W`). Dropped when the window crosses that width.
    pub left_open: Option<bool>,
    pub right_open: Option<bool>,
    /// Whether the window was at least `PANELS_FOLD_W` wide when last drawn.
    panels_wide: Option<bool>,
    /// Compact layout: whether the mixing options above recipes are expanded.
    recipes_options_open: bool,
    /// Canvas zoom (1.0 = fit to view, up to `ZOOM_MAX`) and pan offset in picture units
    /// (0 = centred).
    pub zoom: f32,
    pub pan: Vec2,
    /// The original picture is shown while "Hold: Original" (or O / Space) is held.
    pub peek_original: bool,
    /// `--view` screenshot mode: suppress canvas corner HUD controls.
    pub clean_canvas: bool,
    /// Colour editor sliders: false = RGB, true = HSL.
    pub hsl_mode: bool,
    /// What the mixing chart says about the square under the pointer (read by the self-test).
    pub chart_tip: Option<String>,
    /// First time the app started (no saved palettes yet).
    first_start: bool,
    /// Asks GitHub whether a newer version is out (when the "About" dialog opens).
    pub update: crate::update::UpdateCheck,
    /// The "About" dialog is shown (opened from the app's name in the top bar).
    pub about_open: bool,
}

impl App {
    pub fn new(store: Store, persist: bool, first_start: bool) -> Self {
        let mut app = App {
            store,
            persist,
            dirty: false,
            screen: Screen::Painting,
            medium: Medium::Watercolor,
            palette_idx: None,
            adjust: false,
            adjust_detail: crate::adjust::preset(Medium::Watercolor).detail,
            pointer_held: false,
            edit_palette: None,
            edit_paint: None,
            hex_edit: String::new(),
            lib_search: String::new(),
            lib_scroll: 0,
            lib_cursor: None,
            lib_use: None,
            lib_brand: None,
            lib_group: LibGroup::Brand,
            lib_edit: None,
            lib_unsaved: None,
            lib_last_brand: String::new(),
            lib_reveal: false,
            lib_copies: None,
            paint_scroll: 0,
            img: None,
            view: View::Original,
            value_levels: 5,
            colour_levels: 8,
            values: None,
            colours: None,
            contours: None,
            contour_detail: 5,
            contours_on_top: false,
            texture: None,
            orig_tex: None,
            tex_dirty: true,
            display_rgba: Vec::new(),
            crop_tex: None,
            shown_mixes: Vec::new(),
            highlight: None,
            overlay: OverlaySettings {
                kind: Overlay::None,
                cells: 6,
                diagonals: false,
                flip_x: false,
                flip_y: false,
                colour: 0,
                opacity: 0.8,
            },
            overlay_segments: 0,
            cropping: false,
            crop_aspect: 0,
            crop_sel: None,
            crop_drag: None,
            mixer: None,
            mix_dirty: true,
            recipes: Vec::new(),
            max_paints: 3,
            allow_lighten: true,
            mix_model: MixModel::Spectral,
            method: Method::Mix,
            picked: None,
            fewer: None,
            recipe_scroll: 0,
            recipe_cursor: None,
            status: String::new(),
            status_until: 0.0,
            canvas_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            export_path_override: None,
            palette_file_override: None,
            dialog: None,
            last_export_dir: None,
            recent: if persist { recent::load() } else { Recent::default() },
            picture_path: None,
            pane_painting: 0,
            pane_palettes: 0,
            pane_scroll: 0.0,
            left_scroll: 0.0,
            palette_scroll: 0.0,
            editor_scroll: 0.0,
            left_open: None,
            right_open: None,
            panels_wide: None,
            recipes_options_open: false,
            zoom: 1.0,
            pan: Vec2::ZERO,
            peek_original: false,
            clean_canvas: false,
            hsl_mode: false,
            chart_tip: None,
            first_start,
            update: crate::update::UpdateCheck::new(),
            about_open: false,
        };
        app.select_medium(Medium::Watercolor);
        app.edit_palette = if app.store.palettes.is_empty() { None } else { Some(0) };
        // start with the settings used last time (medium, palette, levels, overlay, ...)
        if let Some(s) = app.recent.start_settings() {
            app.apply_settings(&s);
        }
        app
    }

    fn say(&mut self, s: impl Into<String>) {
        self.status = s.into();
        self.status_until = get_time() + 5.0;
    }

    fn save_if_needed(&mut self) {
        if self.dirty {
            self.dirty = false;
            if self.persist {
                if let Err(e) = palette::save_store(&self.store) {
                    self.say(format!("Could not save palettes: {e}"));
                }
            }
        }
    }

    /// The window is too narrow for the side-by-side panels (see `COMPACT_W`).
    pub fn compact() -> bool {
        screen_width() < COMPACT_W
    }

    /// Top of the screen's content: under the top bar, and the pane bar when compact.
    fn content_top() -> f32 {
        if Self::compact() { TOP_BAR + PANE_BAR } else { TOP_BAR }
    }

    /// Compact layout: scrolls the pane so that `r` (a row the keyboard cursor just moved
    /// to) is in view; the pane clamps the scroll when it is drawn.
    fn pane_show(&mut self, r: Rect) {
        let (top, bottom) = (Self::content_top(), screen_height());
        if r.y < top {
            self.pane_scroll -= top - r.y;
        } else if r.y + r.h > bottom {
            self.pane_scroll += r.y + r.h - bottom;
        }
    }

    pub fn frame(&mut self, ui: &mut Ui) {
        clear_background(BG);
        self.pointer_held = ui.input.down;
        self.update_derived();
        let about_was_open = self.about_open;
        let dialog_was_open = self.dialog.is_some();
        if ui.focus.is_none() && !ui.has_popup() && !about_was_open && !dialog_was_open {
            if let Some(k) = ui.input.screen_key.take() {
                self.screen = if k == 0 { Screen::Palettes } else { Screen::Painting };
                self.pane_scroll = 0.0;
            }
        }
        ui.set_covered(about_was_open || dialog_was_open);
        // Content scrolled up under the bars is covered by them and must not react.
        ui.set_clip_top(Self::content_top());
        match self.screen {
            Screen::Painting => self.painting(ui),
            Screen::Palettes => self.palettes(ui),
        }
        ui.set_clip_top(0.0);
        if Self::compact() {
            self.pane_bar(ui);
        }
        let show_toast = self.top_bar(ui);
        if Self::compact() || show_toast {
            self.toast(ui);
        }
        ui.set_covered(false);
        self.about_dialog(ui, about_was_open);
        self.dialog(ui, dialog_was_open);
        ui.end();
        self.save_if_needed();
        // A finished change (no button held, e.g. mid slider drag) is kept for this picture.
        if !ui.input.down {
            self.remember_settings();
        }
    }
}

fn corners(r: Rect) -> [Vec2; 4] {
    [vec2(r.x, r.y), vec2(r.x + r.w, r.y), vec2(r.x + r.w, r.y + r.h), vec2(r.x, r.y + r.h)]
}

/// Small sign inside a paint dot: empty ring = transparent, half disc = half-transparent, full = opaque.
fn transparency_mark(cx: f32, cy: f32, t: Transparency) {
    let c = Color::new(1.0, 1.0, 1.0, 0.85);
    let shadow = Color::new(0.0, 0.0, 0.0, 0.5);
    draw_circle_lines(cx, cy, 4.5, 2.5, shadow);
    match t {
        Transparency::Transparent => draw_circle_lines(cx, cy, 4.0, 1.2, c),
        Transparency::HalfTransparent => {
            draw_circle_lines(cx, cy, 4.0, 1.2, c);
            draw_rectangle(cx - 4.0, cy, 8.0, 3.6, c);
        }
        Transparency::Opaque => draw_circle(cx, cy, 4.0, c),
    }
}
