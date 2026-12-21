//! Small immediate-mode UI on top of macroquad: buttons, sliders, text fields, dropdowns, tooltips.
//! Every widget records its rectangle by id so the self-test can click it like a person.

use macroquad::prelude::*;
use std::collections::{HashMap, HashSet};

pub const BG: Color = Color::new(0.105, 0.11, 0.125, 1.0);
pub const PANEL: Color = Color::new(0.145, 0.15, 0.17, 1.0);
pub const PANEL2: Color = Color::new(0.185, 0.19, 0.215, 1.0);
pub const PANEL3: Color = Color::new(0.235, 0.24, 0.27, 1.0);
pub const BORDER: Color = Color::new(0.30, 0.31, 0.35, 1.0);
pub const TEXT: Color = Color::new(0.92, 0.92, 0.94, 1.0);
pub const MUTED: Color = Color::new(0.62, 0.63, 0.68, 1.0);
pub const ACCENT: Color = Color::new(0.93, 0.62, 0.27, 1.0);
pub const ACCENT_DIM: Color = Color::new(0.42, 0.30, 0.17, 1.0);
pub const GOOD: Color = Color::new(0.45, 0.80, 0.52, 1.0);
pub const WARN: Color = Color::new(0.95, 0.72, 0.35, 1.0);
pub const BAD: Color = Color::new(0.93, 0.45, 0.42, 1.0);
/// Text of a menu item that cannot be used now.
pub const DISABLED: Color = Color::new(0.43, 0.44, 0.48, 1.0);

/// How far (px) the pointer may move between press and release and still count as a tap.
pub const TAP_SLOP: f32 = 10.0;

/// Taps on the same spot (within `TAP_SLOP`) at most this long apart (s) count as a double
/// (or triple) click: in a text field, a word (or all of the text) is selected.
pub const DOUBLE_TAP_S: f32 = 0.5;

/// Scroll bars: how far (px) on each side of the thin bar a press still takes it...
pub const SCROLLBAR_GRAB: f32 = 5.0;
/// ...and the shortest its thumb gets (px), so that it can be grabbed in a long list.
pub const SCROLLBAR_MIN_THUMB: f32 = 24.0;

#[derive(Default, Clone, Debug)]
pub struct Input {
    pub mouse: Vec2,
    pub down: bool,
    pub pressed: bool,
    /// The right button (on macOS also Ctrl with the left one) was pressed this frame: it
    /// opens a text field's menu.
    pub right: bool,
    pub wheel: f32,
    /// Typing and editing keys for the focused text field, in the order they came.
    pub edits: Vec<Edit>,
    /// Keys that move in a list or an open menu, in the order they came (held keys repeat).
    pub nav: Vec<Nav>,
    pub enter: bool,
    pub escape: bool,
    /// Tab pressed this frame: `Some(false)` = Tab, `Some(true)` = Shift+Tab.
    pub tab: Option<bool>,
    /// Number key 1 or 2 pressed without modifiers to switch screens.
    pub screen_key: Option<usize>,
}

/// A key that moves the cursor of a list or the highlighted item of an open menu, or removes
/// a menu item (Delete or Backspace). Enter and Escape are `Input::enter` and `Input::escape`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Nav {
    Up,
    Down,
    PageUp,
    PageDown,
    /// Home, or Cmd+Up on macOS.
    Home,
    /// End, or Cmd+Down on macOS.
    End,
    Delete,
}

/// What the keyboard did to a list this frame (see `Ui::list_keys`).
#[derive(Default, Clone, Copy, Debug)]
pub struct ListKeys {
    /// The cursor moved to this row.
    pub moved: Option<usize>,
    /// Enter was pressed on the cursor's row (`moved`, or the cursor given).
    pub enter: bool,
    /// The list has the keyboard and it is being used: draw the cursor's row with `focus_ring`.
    pub ring: bool,
}

/// Something typed into a text field.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    Char(char),
    /// An editing key; the bool is true when Shift was held (extends the selection).
    Key(EditKey, bool),
    /// Text from the clipboard (Cmd+V on macOS, Ctrl+V elsewhere).
    Paste(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EditKey {
    Left,
    Right,
    WordLeft,
    WordRight,
    Home,
    End,
    Backspace,
    Delete,
    SelectAll,
    Copy,
    Cut,
}

/// Most characters a text field holds.
pub const FIELD_MAX_CHARS: usize = 60;

thread_local! {
    /// macroquad input subscriber that hands key events (with modifiers and key repeat) to `Input`.
    static KEY_EVENTS: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// Collects the key and character events of one frame as `Edit`s and `Nav` keys.
#[derive(Default)]
struct KeyEvents {
    edits: Vec<Edit>,
    nav: Vec<Nav>,
}

/// The shortcut modifier: Cmd on macOS, Ctrl elsewhere (Ctrl+Alt is AltGr there, which types).
fn shortcut(m: miniquad::KeyMods) -> bool {
    if cfg!(target_os = "macos") { m.logo } else { m.ctrl && !m.alt }
}

/// Moves a word at a time: Option on macOS, Ctrl elsewhere.
fn word_mod(m: miniquad::KeyMods) -> bool {
    if cfg!(target_os = "macos") { m.alt } else { m.ctrl }
}

impl miniquad::EventHandler for KeyEvents {
    fn update(&mut self) {}
    fn draw(&mut self) {}

    fn char_event(&mut self, c: char, mods: miniquad::KeyMods, _repeat: bool) {
        // shortcuts are handled as keys; arrows and other function keys give characters of
        // the private use area on macOS
        if c.is_control() || ('\u{e000}'..='\u{f8ff}').contains(&c) || shortcut(mods) {
            return;
        }
        self.edits.push(Edit::Char(c));
    }

    fn key_down_event(&mut self, key: KeyCode, mods: miniquad::KeyMods, _repeat: bool) {
        let mac = cfg!(target_os = "macos");
        // for lists and menus; a focused text field takes the same keys as edits below
        let nav = match key {
            KeyCode::Up if mac && mods.logo => Some(Nav::Home),
            KeyCode::Down if mac && mods.logo => Some(Nav::End),
            KeyCode::Up => Some(Nav::Up),
            KeyCode::Down => Some(Nav::Down),
            KeyCode::PageUp => Some(Nav::PageUp),
            KeyCode::PageDown => Some(Nav::PageDown),
            KeyCode::Home => Some(Nav::Home),
            KeyCode::End => Some(Nav::End),
            KeyCode::Delete | KeyCode::Backspace => Some(Nav::Delete),
            _ => None,
        };
        self.nav.extend(nav);
        let shift = mods.shift;
        let k = match key {
            KeyCode::Left | KeyCode::Right if mac && mods.logo => if key == KeyCode::Left { EditKey::Home } else { EditKey::End },
            KeyCode::Left if word_mod(mods) => EditKey::WordLeft,
            KeyCode::Right if word_mod(mods) => EditKey::WordRight,
            KeyCode::Left => EditKey::Left,
            KeyCode::Right => EditKey::Right,
            KeyCode::Home | KeyCode::Up => EditKey::Home,
            KeyCode::End | KeyCode::Down => EditKey::End,
            KeyCode::Backspace => EditKey::Backspace,
            KeyCode::Delete => EditKey::Delete,
            KeyCode::A if shortcut(mods) => EditKey::SelectAll,
            KeyCode::C if shortcut(mods) => EditKey::Copy,
            KeyCode::X if shortcut(mods) => EditKey::Cut,
            KeyCode::V if shortcut(mods) => {
                // the browser build has real inputs over its fields, which paste themselves
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(text) = miniquad::window::clipboard_get() {
                    self.edits.push(Edit::Paste(text));
                }
                return;
            }
            _ => return,
        };
        self.edits.push(Edit::Key(k, shift));
    }
}

impl Input {
    pub fn from_system() -> Self {
        let (mx, my) = mouse_position();
        let sub = KEY_EVENTS.with(|k| match k.get() {
            Some(id) => id,
            None => {
                let id = macroquad::input::utils::register_input_subscriber();
                k.set(Some(id));
                id
            }
        });
        let mut keys = KeyEvents::default();
        macroquad::input::utils::repeat_all_miniquad_input(&mut keys, sub);
        // macroquad's own queue is not used; keep it from growing
        while get_char_pressed().is_some() {}
        let (_, wy) = mouse_wheel();
        // Ctrl+click is the right click on macOS: no left press for the widgets then
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let left = is_mouse_button_pressed(MouseButton::Left);
        let ctrl_click = cfg!(target_os = "macos") && ctrl && left;
        let no_mods = !is_key_down(KeyCode::LeftControl)
            && !is_key_down(KeyCode::RightControl)
            && !is_key_down(KeyCode::LeftSuper)
            && !is_key_down(KeyCode::RightSuper)
            && !is_key_down(KeyCode::LeftAlt)
            && !is_key_down(KeyCode::RightAlt);
        let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        let tab = if no_mods && is_key_pressed(KeyCode::Tab) { Some(shift) } else { None };
        let screen_key = if no_mods && !shift {
            if is_key_pressed(KeyCode::Key1) {
                Some(0)
            } else if is_key_pressed(KeyCode::Key2) {
                Some(1)
            } else {
                None
            }
        } else {
            None
        };
        Input {
            mouse: vec2(mx, my),
            down: is_mouse_button_down(MouseButton::Left),
            pressed: left && !ctrl_click,
            right: is_mouse_button_pressed(MouseButton::Right) || ctrl_click,
            wheel: wy.clamp(-3.0, 3.0),
            edits: keys.edits,
            nav: keys.nav,
            enter: is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter),
            escape: is_key_pressed(KeyCode::Escape),
            tab,
            screen_key,
        }
    }
}

/// Open list of choices. An item may hold a tab: the text after it is shown muted, as a note.
pub struct Popup {
    pub id: String,
    pub anchor: Rect,
    pub items: Vec<String>,
    /// The first `removable` items have a × at the right that removes them (see `Pick`).
    pub removable: usize,
    /// Width that fits the items (at least the anchor's).
    pub w: f32,
    /// Highlighted item: Enter picks it. The arrow keys move it, and so does the pointer
    /// moving over the items; a dropdown opens with its current choice highlighted.
    pub hot: Option<usize>,
    /// Items that cannot be used now (greyed out; empty: all can), e.g. Copy with nothing selected.
    pub disabled: Vec<bool>,
}

impl Popup {
    /// Item `i` can be picked (it is not greyed out).
    fn enabled(&self, i: usize) -> bool {
        !self.disabled.get(i).copied().unwrap_or(false)
    }
}

/// What was done with a popup item.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pick {
    /// The item was chosen; the popup closes.
    Item(usize),
    /// Its × was tapped; the popup stays open (refresh it with `Ui::set_popup_items`).
    Remove(usize),
}

/// Width of the × area at the right of a removable popup item.
const REMOVE_W: f32 = 34.0;

/// Help box shown while the mouse is over `anchor`; drawn on top of everything in `end()`.
struct Tooltip {
    anchor: Rect,
    lines: Vec<(String, Color)>,
}

pub struct Ui {
    pub input: Input,
    pub font: Option<Font>,
    pub active: Option<String>,
    pub focus: Option<String>,
    pub rects: HashMap<String, Rect>,
    pub prev_rects: HashMap<String, Rect>,
    /// Names of on-screen information drawn this frame (read by the self-test).
    pub hud: HashSet<String>,
    pub prev_hud: HashSet<String>,
    /// Buttons drawn greyed out (disabled) this frame (read by the self-test).
    pub disabled: HashSet<String>,
    popup: Option<Popup>,
    popup_result: Option<(String, Pick)>,
    tooltip: Option<Tooltip>,
    swallow: bool,
    block: Option<Rect>,
    pub time: f32,
    /// Where the button or finger went down, while it is held.
    press_at: Option<Vec2>,
    /// The pointer moved more than `TAP_SLOP` since the press (a drag, not a tap).
    dragged: bool,
    /// Released this frame without dragging: buttons react to this, so dragging to scroll
    /// a list on a touch screen does not press the buttons under the finger.
    tap: bool,
    tap_from: Vec2,
    pub mouse_delta: Vec2,
    row_drag: f32,
    /// Nothing above this y reacts to the pointer (content scrolled under the top bars).
    clip_top: f32,
    /// A dialog lies over what is drawn now: none of it reacts (see `set_covered`).
    covered: bool,
    /// Cursor and the other end of the selection (character indexes) in the focused text
    /// field, and its first character shown (fields scroll to keep the cursor in view).
    caret: usize,
    anchor: usize,
    field_scroll: usize,
    /// Text copied or cut from a field this frame, for the system clipboard (see `main`).
    pub copied: Option<String>,
    /// List that takes the arrow keys, Enter and Escape (see `list_keys`); while it is
    /// `None`, the list under the pointer does.
    pub list_focus: Option<String>,
    /// The keyboard was used on a list or menu since the last press: its cursor is shown.
    focus_visible: bool,
    /// When this frame began, no text field had the keyboard and no menu was open.
    keys_to_lists: bool,
    /// Text field that had the keyboard when this frame began.
    field_at_start: Option<String>,
    /// How far below the top of its thumb the scroll bar being dragged was grabbed (px);
    /// `None` when the press was on the bar beside the thumb (a page).
    scroll_grab: Option<f32>,
    /// Taps in a row on the same spot (see `DOUBLE_TAP_S`): 2 for a double click; set on
    /// the frame of the tap.
    taps: u32,
    /// Time and place of the last tap.
    last_tap: Option<(f32, Vec2)>,
    /// Self-test only: stands in for the system clipboard (Paste in a text field's menu reads
    /// it; `main` puts what is copied in it).
    pub test_clipboard: Option<String>,
    /// Order in which text fields were drawn this frame and last frame (for Tab navigation).
    field_order: Vec<String>,
    prev_field_order: Vec<String>,
    /// Text field that just received focus via Tab and should select all on this frame.
    select_all_on_focus: Option<String>,
    /// Tooltip ID pinned open by tapping on touch/click (dismissed on next press elsewhere).
    pinned_tip: Option<String>,
    prev_pinned_tip: Option<String>,
}

/// Text sizes the UI draws with (whole pixels, as macroquad rounds them down).
const FONT_SIZES: std::ops::RangeInclusive<u16> = 7..=18;

impl Ui {
    pub fn new(font: Option<Font>) -> Self {
        // macroquad replaces its glyph atlas with a bigger texture when a new glyph does not
        // fit, and text already drawn in that frame then points at the deleted one. Cache the
        // usual characters now, so the atlas grows before the first frame, not during one.
        if let Some(f) = &font {
            let chars: Vec<char> = (' '..='~').chain(['\u{a0}', '·', '×', '—', '°', '…']).collect();
            for size in FONT_SIZES {
                f.populate_font_cache(&chars, size);
            }
        }
        Ui {
            input: Input::default(),
            font,
            active: None,
            focus: None,
            rects: HashMap::new(),
            prev_rects: HashMap::new(),
            hud: HashSet::new(),
            prev_hud: HashSet::new(),
            disabled: HashSet::new(),
            popup: None,
            popup_result: None,
            tooltip: None,
            swallow: false,
            block: None,
            time: 0.0,
            press_at: None,
            dragged: false,
            tap: false,
            tap_from: Vec2::ZERO,
            mouse_delta: Vec2::ZERO,
            row_drag: 0.0,
            clip_top: 0.0,
            covered: false,
            caret: 0,
            anchor: 0,
            field_scroll: 0,
            copied: None,
            list_focus: None,
            focus_visible: false,
            keys_to_lists: true,
            field_at_start: None,
            scroll_grab: None,
            taps: 0,
            last_tap: None,
            test_clipboard: None,
            field_order: Vec::new(),
            prev_field_order: Vec::new(),
            select_all_on_focus: None,
            pinned_tip: None,
            prev_pinned_tip: None,
        }
    }

    pub fn begin(&mut self, input: Input, dt: f32) {
        let prev_mouse = self.input.mouse;
        self.input = input;
        self.mouse_delta = if self.input.pressed { Vec2::ZERO } else { self.input.mouse - prev_mouse };
        if self.input.pressed {
            self.press_at = Some(self.input.mouse);
            self.dragged = false;
            self.row_drag = 0.0;
        }
        if self.press_at.is_some_and(|p| p.distance(self.input.mouse) > TAP_SLOP) {
            self.dragged = true;
        }
        self.tap = false;
        if !self.input.down {
            if let Some(p) = self.press_at.take() {
                self.tap = !self.dragged;
                self.tap_from = p;
            }
        }
        self.clip_top = 0.0;
        self.covered = false;
        self.time += dt;
        if self.tap {
            let again = self.last_tap.is_some_and(|(t, at)| self.time - t <= DOUBLE_TAP_S && at.distance(self.input.mouse) <= TAP_SLOP);
            self.taps = if again { self.taps + 1 } else { 1 };
            self.last_tap = Some((self.time, self.input.mouse));
        }
        self.prev_rects = std::mem::take(&mut self.rects);
        self.prev_hud = std::mem::take(&mut self.hud);
        self.disabled.clear();
        self.prev_field_order = std::mem::take(&mut self.field_order);
        self.select_all_on_focus = None;
        // a text field or list not drawn last frame (another screen or pane) lets go of the keyboard
        if self.focus.as_ref().is_some_and(|f| !self.prev_rects.contains_key(f)) {
            self.focus = None;
        }
        if self.list_focus.as_ref().is_some_and(|f| !self.prev_rects.contains_key(f)) {
            self.list_focus = None;
        }
        if let (Some(shift), Some(cur), None) = (self.input.tab, self.focus.as_deref(), &self.popup) {
            if let Some(pos) = self.prev_field_order.iter().position(|id| id == cur) {
                let n = self.prev_field_order.len();
                let next_idx = if shift { (pos + n - 1) % n } else { (pos + 1) % n };
                let next_id = self.prev_field_order[next_idx].clone();
                self.focus = Some(next_id.clone());
                self.select_all_on_focus = Some(next_id);
                self.field_scroll = 0;
                self.input.tab = None;
                self.input.edits.clear();
            }
        }
        self.field_at_start = self.focus.clone();
        self.keys_to_lists = self.focus.is_none() && self.popup.is_none();
        if self.input.pressed || self.input.right {
            self.focus_visible = false;
        }
        self.tooltip = None;
        if self.input.pressed {
            self.prev_pinned_tip = self.pinned_tip.take();
        } else if self.input.escape {
            self.pinned_tip = None;
            self.prev_pinned_tip = None;
        }
        self.block = self.popup.as_ref().map(|p| popup_rect(p));
        // While a popup is open, a press or tap goes to the popup only.
        self.swallow = self.popup.is_some() && (self.input.pressed || self.tap);
        if !self.input.down && !self.input.pressed {
            self.active = None;
        }
    }

    pub fn end(&mut self) {
        self.popup_keys();
        // the pointer moving over an item highlights it (one resting there does not take
        // the highlight back from the arrow keys)
        let moved = self.mouse_delta != Vec2::ZERO || self.input.pressed || self.tap;
        if let Some(p) = self.popup.as_mut().filter(|_| moved) {
            let r = popup_rect(p);
            let over = (0..p.items.len()).find(|&i| Rect::new(r.x, r.y + 4.0 + i as f32 * 28.0, r.w, 28.0).contains(self.input.mouse));
            p.hot = over.filter(|&i| p.enabled(i)).or(p.hot);
        }
        // a right click beside a menu that was open closes it
        if self.input.right && self.block.is_some_and(|b| !b.contains(self.input.mouse)) {
            self.popup = None;
        }
        if let Some(p) = &self.popup {
            let r = popup_rect(p);
            draw_rectangle(r.x + 3.0, r.y + 4.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.35));
            draw_rectangle(r.x, r.y, r.w, r.h, PANEL2);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, BORDER);
            let mut chosen = None;
            let mut tapped_off = false;
            for (i, item) in p.items.iter().enumerate() {
                let ir = Rect::new(r.x, r.y + 4.0 + i as f32 * 28.0, r.w, 28.0);
                self.rects.insert(format!("{}#{}", p.id, i), ir);
                let removable = i < p.removable;
                let xr = Rect::new(ir.x + ir.w - REMOVE_W, ir.y, REMOVE_W, ir.h);
                let on = p.enabled(i);
                if p.hot == Some(i) && on {
                    draw_rectangle(ir.x + 2.0, ir.y, ir.w - 4.0, ir.h, PANEL3);
                }
                if ir.contains(self.input.mouse) && self.tap {
                    chosen = Some(if removable && xr.contains(self.input.mouse) { Pick::Remove(i) } else { Pick::Item(i) });
                    if !on {
                        tapped_off = true;
                    }
                }
                if removable {
                    self.rects.insert(format!("{}#{}:remove", p.id, i), xr);
                    let over = xr.contains(self.input.mouse);
                    let (cx, cy) = (xr.x + xr.w / 2.0, xr.y + xr.h / 2.0);
                    if over {
                        draw_circle(cx, cy, 10.0, PANEL2);
                    }
                    let c = if over { TEXT } else { MUTED };
                    draw_line(cx - 4.0, cy - 4.0, cx + 4.0, cy + 4.0, 1.5, c);
                    draw_line(cx - 4.0, cy + 4.0, cx + 4.0, cy - 4.0, 1.5, c);
                }
                let max_w = ir.w - 20.0 - if removable { REMOVE_W - 6.0 } else { 0.0 };
                let (main_c, note_c) = if on { (TEXT, MUTED) } else { (DISABLED, DISABLED) };
                match item.split_once('\t') {
                    Some((main, note)) => {
                        let mw = self.measure(main, 15.0).min(max_w);
                        self.text_fit(main, ir.x + 10.0, ir.y + 19.0, 15.0, main_c, max_w);
                        if max_w - mw > 40.0 {
                            self.text_fit(note, ir.x + 10.0 + mw + 12.0, ir.y + 19.0, 13.0, note_c, max_w - mw - 12.0);
                        }
                    }
                    None => self.text_fit(item, ir.x + 10.0, ir.y + 19.0, 15.0, main_c, max_w),
                }
            }
            if self.tap {
                // a greyed-out item does nothing and keeps the menu open
                if tapped_off {
                    chosen = None;
                }
                let keep_open = tapped_off || matches!(chosen, Some(Pick::Remove(_)));
                if let Some(pick) = chosen {
                    self.popup_result = Some((p.id.clone(), pick));
                }
                if !keep_open {
                    self.popup = None;
                }
            }
        }
        if let Some(t) = &self.tooltip {
            self.draw_tooltip(t);
        }
        #[cfg(target_arch = "wasm32")]
        crate::web::frame_end();
    }

    fn draw_tooltip(&self, t: &Tooltip) {
        // Shrunk to fit narrow screens (phones).
        let sw = screen_width();
        let full_w = self.tooltip_width(t, 14.0, 14.0) + 20.0;
        let k = ((sw - 8.0) / full_w).clamp(0.6, 1.0);
        let (size, line, pad, gap) = (14.0 * k, 19.0 * k, 10.0 * k, 14.0 * k);
        self.draw_tooltip_sized(t, size, line, pad, gap);
    }

    /// Width of the tooltip's text: the widest line, with tab columns lined up.
    fn tooltip_width(&self, t: &Tooltip, size: f32, gap: f32) -> f32 {
        let rows: Vec<Vec<&str>> = t.lines.iter().map(|(s, _)| s.split('\t').collect()).collect();
        let mut col_w: Vec<f32> = Vec::new();
        for row in rows.iter().filter(|r| r.len() > 1) {
            col_w.resize(col_w.len().max(row.len()), 0.0);
            for (k, cell) in row.iter().enumerate() {
                col_w[k] = col_w[k].max(self.measure(cell, size));
            }
        }
        let table_w = col_w.iter().sum::<f32>() + gap * col_w.len().saturating_sub(1) as f32;
        rows.iter().map(|r| if r.len() > 1 { table_w } else { self.measure(r[0], size) }).fold(0.0, f32::max)
    }

    fn draw_tooltip_sized(&self, t: &Tooltip, size: f32, line: f32, pad: f32, gap: f32) {
        let rows: Vec<Vec<&str>> = t.lines.iter().map(|(s, _)| s.split('\t').collect()).collect();
        // Columns line up across all lines that have tabs.
        let mut col_w: Vec<f32> = Vec::new();
        for row in rows.iter().filter(|r| r.len() > 1) {
            col_w.resize(col_w.len().max(row.len()), 0.0);
            for (k, cell) in row.iter().enumerate() {
                col_w[k] = col_w[k].max(self.measure(cell, size));
            }
        }
        let table_w = col_w.iter().sum::<f32>() + gap * col_w.len().saturating_sub(1) as f32;
        let line_h = |row: &[&str]| if row.iter().all(|c| c.is_empty()) { line / 2.0 } else { line };
        let content_w = rows.iter().map(|r| if r.len() > 1 { table_w } else { self.measure(r[0], size) }).fold(0.0, f32::max);
        let w = content_w + 2.0 * pad;
        let h = rows.iter().map(|r| line_h(r)).sum::<f32>() - line + size + 2.0 * pad;
        let (sw, sh) = (screen_width(), screen_height());
        let x = (t.anchor.x + t.anchor.w - w).clamp(4.0, (sw - w - 4.0).max(4.0));
        let mut y = t.anchor.y - h - 6.0;
        if y < 4.0 {
            y = (t.anchor.y + t.anchor.h + 6.0).min((sh - h - 4.0).max(4.0));
        }
        let r = Rect::new(x, y, w, h);
        draw_rectangle(r.x + 3.0, r.y + 4.0, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.35));
        rrect(r, 5.0, BG);
        rrect_lines(r, 5.0, BORDER);
        let mut ty = r.y + pad + size * 0.8;
        for (row, (_, colour)) in rows.iter().zip(&t.lines) {
            let mut tx = r.x + pad;
            for (k, cell) in row.iter().enumerate() {
                self.text(cell, tx, ty, size, *colour);
                tx += col_w.get(k).copied().unwrap_or(0.0) + gap;
            }
            ty += line_h(row);
        }
    }

    pub fn mark(&mut self, id: &str, r: Rect) {
        self.rects.insert(id.to_string(), r);
    }

    pub fn hud(&mut self, name: &str) {
        self.hud.insert(name.to_string());
    }

    /// Hover help for `anchor`: while the mouse is over it, `lines()` (text, colour) are shown
    /// in a box above it. A tab inside a line starts a new column. The box is drawn last, on top.
    /// Registers `anchor` under `id`, and `id` as on-screen information while the box is shown.
    pub fn tooltip(&mut self, id: &str, anchor: Rect, lines: impl FnOnce() -> Vec<(String, Color)>) {
        self.mark(id, anchor);
        if self.hovered(anchor) && self.active.is_none() && self.popup.is_none() {
            self.tooltip = Some(Tooltip { anchor, lines: lines() });
            self.hud(id);
        }
    }

    /// Hover + tap-to-pin help for `anchor` (useful for touchscreens on non-button labels).
    /// Returns true when `anchor` was tapped this frame.
    pub fn tooltip_tappable(&mut self, id: &str, anchor: Rect, lines: impl FnOnce() -> Vec<(String, Color)>) -> bool {
        self.mark(id, anchor);
        let tapped = self.clicked(anchor);
        if tapped {
            if self.prev_pinned_tip.as_deref() == Some(id) {
                self.pinned_tip = None;
            } else {
                self.pinned_tip = Some(id.to_string());
            }
        }
        let pinned = self.pinned_tip.as_deref() == Some(id);
        if pinned || (self.hovered(anchor) && self.active.is_none() && self.popup.is_none()) {
            self.tooltip = Some(Tooltip { anchor, lines: lines() });
            self.hud(id);
        }
        tapped
    }

    /// Small `(i)` info circle centred at `(cx, cy)` that shows `lines` on hover or tap.
    pub fn info_button(&mut self, id: &str, cx: f32, cy: f32, lines: impl FnOnce() -> Vec<(String, Color)>) -> bool {
        let hit = Rect::new(cx - 12.0, cy - 12.0, 24.0, 24.0);
        let active = self.pinned_tip.as_deref() == Some(id) || self.hovered(hit);
        draw_circle(cx, cy, 8.0, if active { ACCENT_DIM } else { PANEL2 });
        draw_circle_lines(cx, cy, 8.0, 1.0, if active { ACCENT } else { BORDER });
        self.text("i", cx - self.measure("i", 12.0) / 2.0, cy + 4.0, 12.0, if active { ACCENT } else { MUTED });
        self.tooltip_tappable(id, hit, lines)
    }

    /// Text of the tooltip shown this frame, lines joined by newlines (read by the self-test).
    pub fn tooltip_text(&self) -> Option<String> {
        self.tooltip.as_ref().map(|t| t.lines.iter().map(|(s, _)| s.as_str()).collect::<Vec<_>>().join("\n"))
    }

    /// Mouse is over `r` and not covered by a popup or the top bars.
    pub fn hovered(&self, r: Rect) -> bool {
        r.contains(self.input.mouse)
            && !self.covered
            && self.input.mouse.y >= self.clip_top
            && !self.block.is_some_and(|b| b.contains(self.input.mouse))
    }

    /// Tapped (pressed and released without dragging) inside `r` this frame.
    pub fn clicked(&self, r: Rect) -> bool {
        !self.swallow && self.tap && self.hovered(r) && r.contains(self.tap_from)
    }

    /// Pressed inside `r` this frame: for things that are dragged (sliders, crop frame).
    pub fn pressed_in(&self, r: Rect) -> bool {
        !self.swallow && self.input.pressed && self.hovered(r)
    }

    /// From here on, nothing above `y` reacts to the pointer (until the next frame or reset).
    pub fn set_clip_top(&mut self, y: f32) {
        self.clip_top = y;
    }

    /// From here on, nothing reacts to the pointer, as a dialog will be drawn over it; set it
    /// back to false before drawing the dialog. Reset each frame.
    pub fn set_covered(&mut self, on: bool) {
        self.covered = on;
    }

    /// A drag that started inside `r` and is not moving a slider or a popup.
    pub fn dragging_in(&self, r: Rect) -> bool {
        !self.covered
            && self.dragged
            && self.input.down
            && self.active.is_none()
            && self.popup.is_none()
            && self.press_at.is_some_and(|p| r.contains(p) && p.y >= self.clip_top)
    }

    /// Scrolls a pane by pixels: mouse wheel over `r`, or a drag (touch) that began in it.
    pub fn scroll_px(&mut self, r: Rect, offset: &mut f32, max: f32) {
        if self.hovered(r) && self.input.wheel != 0.0 {
            *offset -= self.input.wheel * 40.0;
        }
        if self.dragging_in(r) {
            *offset -= self.mouse_delta.y;
        }
        *offset = offset.clamp(0.0, max.max(0.0));
    }

    /// Rows to scroll a list that moves a whole row at a time: `wheel_rows` per wheel step
    /// over `r`, or one row per `row_h` dragged. Positive moves further down the list.
    pub fn scroll_rows(&mut self, r: Rect, row_h: f32, wheel_rows: isize) -> isize {
        let mut rows = 0;
        if self.hovered(r) && self.input.wheel != 0.0 {
            rows = if self.input.wheel < 0.0 { wheel_rows } else { -wheel_rows };
        }
        if self.dragging_in(r) {
            self.row_drag -= self.mouse_delta.y;
            while self.row_drag >= row_h {
                rows += 1;
                self.row_drag -= row_h;
            }
            while self.row_drag <= -row_h {
                rows -= 1;
                self.row_drag += row_h;
            }
        }
        rows
    }

    /// Scroll bar beside a list that shows `visible` of its `total` rows from row `*scroll`,
    /// drawn in the thin `track`: its thumb can be dragged, and a press on the bar above or
    /// below the thumb moves a page. Registers the bar, with the room to grab it, under `id`.
    pub fn scrollbar(&mut self, id: &str, track: Rect, visible: usize, total: usize, scroll: &mut usize) {
        let max = total.saturating_sub(visible);
        if max == 0 {
            return;
        }
        let grab = Rect::new(track.x - SCROLLBAR_GRAB, track.y, track.w + 2.0 * SCROLLBAR_GRAB, track.h);
        self.mark(id, grab);
        let th = (track.h * visible as f32 / total as f32).max(SCROLLBAR_MIN_THUMB).min(track.h);
        let span = (track.h - th).max(1.0);
        let top = |s: usize| track.y + span * s.min(max) as f32 / max as f32;
        if self.pressed_in(grab) {
            self.active = Some(id.to_string());
            // the press is not a tap on a row beside the bar when it is let go
            self.dragged = true;
            let (y, ty) = (self.input.mouse.y, top(*scroll));
            self.scroll_grab = if y < ty {
                *scroll = scroll.saturating_sub(visible.max(1));
                None
            } else if y > ty + th {
                *scroll = (*scroll + visible.max(1)).min(max);
                None
            } else {
                Some(y - ty)
            };
        }
        let held = self.active.as_deref() == Some(id) && self.input.down;
        if let (true, Some(g)) = (held, self.scroll_grab) {
            let t = ((self.input.mouse.y - g - track.y) / span).clamp(0.0, 1.0);
            *scroll = (t * max as f32).round() as usize;
        }
        *scroll = (*scroll).min(max);
        draw_rectangle(track.x, track.y, track.w, track.h, PANEL2);
        let lit = held || self.hovered(grab);
        let (tx, tw) = if lit { (track.x - 1.0, track.w + 2.0) } else { (track.x, track.w) };
        draw_rectangle(tx, top(*scroll), tw, th, if lit { TEXT } else { MUTED });
    }

    /// Scroll bar beside a pixel-scrolled panel (`view_h` shown of `content_h`).
    pub fn scrollbar_px(&mut self, id: &str, track: Rect, view_h: f32, content_h: f32, scroll: &mut f32) {
        let max = (content_h - view_h).max(0.0);
        if max < 1.0 {
            *scroll = 0.0;
            return;
        }
        let grab = Rect::new(track.x - SCROLLBAR_GRAB, track.y, track.w + 2.0 * SCROLLBAR_GRAB, track.h);
        self.mark(id, grab);
        let th = (track.h * view_h / content_h).max(SCROLLBAR_MIN_THUMB).min(track.h);
        let span = (track.h - th).max(1.0);
        let top = |s: f32| track.y + span * s.clamp(0.0, max) / max;
        if self.pressed_in(grab) {
            self.active = Some(id.to_string());
            self.dragged = true;
            let (y, ty) = (self.input.mouse.y, top(*scroll));
            self.scroll_grab = if y < ty {
                *scroll = (*scroll - view_h * 0.85).max(0.0);
                None
            } else if y > ty + th {
                *scroll = (*scroll + view_h * 0.85).min(max);
                None
            } else {
                Some(y - ty)
            };
        }
        let held = self.active.as_deref() == Some(id) && self.input.down;
        if let (true, Some(g)) = (held, self.scroll_grab) {
            let t = ((self.input.mouse.y - g - track.y) / span).clamp(0.0, 1.0);
            *scroll = t * max;
        }
        *scroll = scroll.clamp(0.0, max);
        draw_rectangle(track.x, track.y, track.w, track.h, PANEL2);
        let lit = held || self.hovered(grab);
        let (tx, tw) = if lit { (track.x - 1.0, track.w + 2.0) } else { (track.x, track.w) };
        draw_rectangle(tx, top(*scroll), tw, th, if lit { TEXT } else { MUTED });
    }

    pub fn has_popup(&self) -> bool {
        self.popup.is_some()
    }

    // ---------- keyboard for lists ----------

    /// Keyboard of a list of `n` rows laid out in `r`, `page` of them on screen from row
    /// `first`, with its cursor on row `cursor`; only rows for which `pick` is true take the
    /// cursor (not group headers). The list takes the keyboard when pressed or scrolled with
    /// the wheel; while no list has it, the list under the pointer gets the keys. Up and Down
    /// move the cursor a row, Page Up and Page Down a page, Home and End to the first and the
    /// last row (a cursor not yet placed starts on the first row shown); Enter is for the
    /// cursor's row; Escape lets go of the keyboard. Nothing happens while a text field has
    /// the keyboard, a menu is open or a dialog covers the list. Registers `r` under `id`.
    #[allow(clippy::too_many_arguments)]
    pub fn list_keys(&mut self, id: &str, r: Rect, n: usize, page: usize, first: usize, cursor: Option<usize>, pick: impl Fn(usize) -> bool) -> ListKeys {
        self.mark(id, r);
        if self.pressed_in(r) || (self.hovered(r) && self.input.wheel != 0.0) {
            self.list_focus = Some(id.to_string());
        }
        let mine = match &self.list_focus {
            Some(f) => f == id,
            None => self.hovered(r),
        };
        let mut out = ListKeys::default();
        if mine && n > 0 && self.keys_to_lists && self.focus.is_none() && self.popup.is_none() && !self.covered {
            let start = cursor.filter(|&c| c < n && pick(c));
            let mut at = start;
            for k in std::mem::take(&mut self.input.nav) {
                at = list_move(k, at, n, page, first, &pick);
                self.focus_list(id);
            }
            if at != start {
                out.moved = at;
            }
            let focused = self.list_focus.as_deref() == Some(id);
            if focused && at.is_some() && std::mem::take(&mut self.input.enter) {
                out.enter = true;
                self.focus_visible = true;
            }
            if focused && std::mem::take(&mut self.input.escape) {
                self.list_focus = None;
            }
        }
        out.ring = self.focus_visible && self.focus.is_none() && self.list_focus.as_deref() == Some(id);
        out
    }

    /// Gives list `id` the keyboard, with its cursor shown.
    pub fn focus_list(&mut self, id: &str) {
        self.list_focus = Some(id.to_string());
        self.focus_visible = true;
    }

    /// Down was pressed in text field `id`, which had the keyboard when this frame began: the
    /// field lets go of the keyboard, for the list under it to take (see `focus_list`).
    pub fn field_down(&mut self, id: &str) -> bool {
        // with the field's menu open, Down moves in the menu
        if self.field_at_start.as_deref() != Some(id) || self.popup.is_some() {
            return false;
        }
        let Some(k) = self.input.nav.iter().position(|n| *n == Nav::Down) else { return false };
        self.input.nav.remove(k);
        if self.focus.as_deref() == Some(id) {
            self.focus = None;
            #[cfg(target_arch = "wasm32")]
            crate::web::blur_field();
        }
        true
    }

    /// Keys for the menu that was open when this frame began: Up and Down (Page Up and Down,
    /// Home and End) move its highlighted item, Enter picks it, Delete or Backspace removes it
    /// where it has a ×, Escape closes the menu.
    fn popup_keys(&mut self) {
        if self.block.is_none() {
            return;
        }
        let Some(p) = self.popup.as_mut() else { return };
        let n = p.items.len();
        let mut pick = None;
        for k in std::mem::take(&mut self.input.nav) {
            self.focus_visible = true;
            // greyed-out items are passed over
            let up = |from: usize| (0..from.min(n)).rev().find(|&i| p.enabled(i));
            let down = |from: usize| (from..n).find(|&i| p.enabled(i));
            p.hot = match k {
                Nav::Up => p.hot.map_or_else(|| up(n), |h| up(h).or(Some(h))),
                Nav::Down => p.hot.map_or_else(|| down(0), |h| down(h + 1).or(Some(h))),
                Nav::Home | Nav::PageUp => down(0).or(p.hot),
                Nav::End | Nav::PageDown => up(n).or(p.hot),
                Nav::Delete => {
                    if let Some(h) = p.hot.filter(|&h| h < p.removable) {
                        pick = Some(Pick::Remove(h));
                    }
                    p.hot
                }
            };
        }
        if std::mem::take(&mut self.input.enter) {
            if let Some(h) = p.hot.filter(|&h| p.enabled(h)) {
                pick = Some(Pick::Item(h));
            }
        }
        let close = std::mem::take(&mut self.input.escape) || matches!(pick, Some(Pick::Item(_)));
        if let Some(pick) = pick {
            self.popup_result = Some((p.id.clone(), pick));
        }
        if close {
            self.popup = None;
        }
    }

    // ---------- drawing helpers ----------

    pub fn text(&self, s: &str, x: f32, y: f32, size: f32, color: Color) {
        draw_text_ex(
            s,
            x.round(),
            y.round(),
            TextParams { font: self.font.as_ref(), font_size: size as u16, color, ..Default::default() },
        );
    }

    pub fn measure(&self, s: &str, size: f32) -> f32 {
        measure_text(s, self.font.as_ref(), size as u16, 1.0).width
    }

    pub fn text_centered(&self, s: &str, r: Rect, size: f32, color: Color) {
        let w = self.measure(s, size);
        self.text(s, r.x + (r.w - w) / 2.0, r.y + r.h / 2.0 + size * 0.35, size, color);
    }

    /// Text cut with "..." to fit `max_w`.
    pub fn text_fit(&self, s: &str, x: f32, y: f32, size: f32, color: Color, max_w: f32) {
        if self.measure(s, size) <= max_w {
            self.text(s, x, y, size, color);
            return;
        }
        let mut t: String = s.to_string();
        while !t.is_empty() && self.measure(&format!("{t}..."), size) > max_w {
            t.pop();
        }
        self.text(&format!("{t}..."), x, y, size, color);
    }

    /// `s` broken at spaces into lines no wider than `w` at `size` (a longer word is cut when
    /// drawn with `text_fit`).
    pub fn wrap(&self, s: &str, size: f32, w: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in s.split(' ') {
            let joined = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && self.measure(&joined, size) > w {
                lines.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = joined;
            }
        }
        lines.push(line);
        lines
    }

    pub fn header(&self, s: &str, x: f32, y: f32) {
        self.text(s, x, y, 13.0, MUTED);
    }

    // ---------- widgets ----------

    pub fn button(&mut self, id: &str, r: Rect, label: &str) -> bool {
        self.button_ex(id, r, label, false)
    }

    pub fn button_enabled(&mut self, id: &str, r: Rect, label: &str, enabled: bool) -> bool {
        self.button_ex_enabled(id, r, label, false, enabled)
    }

    /// "Open picture" button. In the browser the file input lies over it (see
    /// `web::picture_button`); the click then goes to the browser, not to the app.
    pub fn picture_button(&mut self, id: &str, r: Rect, label: &str) -> bool {
        self.picture_button_ex(id, r, label, false)
    }

    /// `picture_button` drawn like `button_ex` (`selected`: the main action). Several may be
    /// on screen at once; each gets its own label in the browser.
    pub fn picture_button_ex(&mut self, id: &str, r: Rect, label: &str, selected: bool) -> bool {
        #[cfg(target_arch = "wasm32")]
        if r.y >= self.clip_top && self.popup.is_none() && !self.covered {
            crate::web::picture_button(r);
        }
        self.button_ex(id, r, label, selected)
    }

    /// "Support on Ko-fi" button: a blue heart, then the label.
    pub fn support_button(&mut self, id: &str, r: Rect, label: &str) -> bool {
        self.mark(id, r);
        rrect(r, 5.0, if self.hovered(r) { PANEL3 } else { PANEL2 });
        let tw = self.measure(label, 14.0);
        let x = r.x + (r.w - tw - 20.0) / 2.0;
        heart(x + 6.0, r.y + r.h / 2.0, 12.0, KOFI_BLUE);
        self.text(label, x + 20.0, r.y + r.h / 2.0 + 5.0, 14.0, TEXT);
        self.clicked(r)
    }

    pub fn button_ex(&mut self, id: &str, r: Rect, label: &str, selected: bool) -> bool {
        self.button_ex_enabled(id, r, label, selected, true)
    }

    pub fn button_ex_enabled(&mut self, id: &str, r: Rect, label: &str, selected: bool, enabled: bool) -> bool {
        self.mark(id, r);
        if !enabled {
            self.disabled.insert(id.to_string());
        }
        let hov = enabled && self.hovered(r);
        let bg = if !enabled {
            PANEL
        } else if selected {
            ACCENT_DIM
        } else if hov {
            PANEL3
        } else {
            PANEL2
        };
        rrect(r, 5.0, bg);
        if !enabled {
            rrect_lines(r, 5.0, Color::new(0.24, 0.25, 0.28, 1.0));
        } else if selected {
            rrect_lines(r, 5.0, ACCENT);
        }
        let colour = if !enabled {
            DISABLED
        } else if selected {
            Color::new(1.0, 0.86, 0.66, 1.0)
        } else {
            TEXT
        };
        // a label too wide for a narrow button (phones) is set smaller, then cut
        let size = if self.measure(label, 15.0) <= r.w - 8.0 { 15.0 } else { 13.0 };
        if self.measure(label, size) <= r.w - 8.0 {
            self.text_centered(label, r, size, colour);
        } else {
            self.text_fit(label, r.x + 4.0, r.y + r.h / 2.0 + size * 0.35, size, colour, r.w - 8.0);
        }
        enabled && self.clicked(r)
    }

    /// Row of mutually exclusive options; returns the newly picked index.
    pub fn segmented(&mut self, id: &str, r: Rect, labels: &[&str], selected: usize) -> Option<usize> {
        let w = r.w / labels.len() as f32;
        let mut out = None;
        for (i, l) in labels.iter().enumerate() {
            let br = Rect::new(r.x + i as f32 * w, r.y, w - 3.0, r.h);
            if self.button_ex(&format!("{id}_{i}"), br, l, i == selected) {
                out = Some(i);
            }
        }
        out
    }

    pub fn checkbox(&mut self, id: &str, r: Rect, label: &str, value: &mut bool) -> bool {
        self.mark(id, r);
        let b = Rect::new(r.x, r.y + (r.h - 16.0) / 2.0, 16.0, 16.0);
        rrect(b, 3.0, if *value { ACCENT } else { PANEL3 });
        if *value {
            draw_line(b.x + 3.5, b.y + 8.5, b.x + 7.0, b.y + 12.0, 2.0, BG);
            draw_line(b.x + 7.0, b.y + 12.0, b.x + 13.0, b.y + 4.0, 2.0, BG);
        }
        self.text(label, r.x + 24.0, r.y + r.h / 2.0 + 5.0, 15.0, TEXT);
        if self.clicked(r) {
            *value = !*value;
            return true;
        }
        false
    }

    pub fn slider_int(&mut self, id: &str, r: Rect, value: &mut i32, min: i32, max: i32) -> bool {
        let mut f = *value as f32;
        let old = *value;
        self.slider_core(id, r, &mut f, min as f32, max as f32, (max - min) as usize);
        *value = (f.round() as i32).clamp(min, max);
        *value != old
    }

    pub fn slider_f(&mut self, id: &str, r: Rect, value: &mut f32, min: f32, max: f32) -> bool {
        let old = *value;
        self.slider_core(id, r, value, min, max, 0);
        (*value - old).abs() > f32::EPSILON
    }

    fn slider_core(&mut self, id: &str, r: Rect, value: &mut f32, min: f32, max: f32, ticks: usize) {
        self.mark(id, r);
        let track = Rect::new(r.x + 8.0, r.y + r.h / 2.0 - 2.0, r.w - 16.0, 4.0);
        if self.pressed_in(r) {
            self.active = Some(id.to_string());
        }
        if self.active.as_deref() == Some(id) && (self.input.down || self.input.pressed) {
            let t = ((self.input.mouse.x - track.x) / track.w).clamp(0.0, 1.0);
            *value = min + t * (max - min);
        }
        let t = ((*value - min) / (max - min)).clamp(0.0, 1.0);
        rrect(track, 2.0, PANEL3);
        rrect(Rect::new(track.x, track.y, track.w * t, track.h), 2.0, ACCENT);
        if ticks > 0 && ticks <= 30 {
            for i in 0..=ticks {
                let x = track.x + track.w * i as f32 / ticks as f32;
                draw_line(x, track.y + 7.0, x, track.y + 10.0, 1.0, BORDER);
            }
        }
        let hx = track.x + track.w * t;
        let hov = self.hovered(r) || self.active.as_deref() == Some(id);
        draw_circle(hx, track.y + 2.0, if hov { 8.0 } else { 7.0 }, TEXT);
        draw_circle(hx, track.y + 2.0, 4.0, ACCENT);
    }

    pub fn text_field(&mut self, id: &str, r: Rect, value: &mut String, placeholder: &str) -> bool {
        self.mark(id, r);
        self.field_order.push(id.to_string());
        if self.select_all_on_focus.as_deref() == Some(id) {
            self.select_all_on_focus = None;
            self.anchor = 0;
            self.caret = value.chars().count();
        }
        // In the browser a real (see-through) input lies over the field, so phones and
        // tablets show their keyboard; the field shows what was typed there.
        #[cfg(target_arch = "wasm32")]
        if r.y >= self.clip_top && self.popup.is_none() && !self.covered {
            let (focused, typed) = crate::web::text_field(id, r, value, placeholder);
            let mut changed = false;
            if let Some(v) = typed {
                *value = v;
                changed = true;
            }
            if focused {
                // the browser's input draws its own cursor and selection over the field
                self.focus = Some(id.to_string());
                self.caret = value.chars().count();
                self.anchor = self.caret;
            } else if self.focus.as_deref() == Some(id) {
                self.focus = None;
            }
            self.draw_field(id, r, value, placeholder);
            return changed;
        }
        let was = self.focus.as_deref() == Some(id);
        let menu = format!("{id}_menu");
        let mut changed = false;
        // what was picked in the field's menu (right click)
        if let Some((_, Pick::Item(k))) = self.popup_result.take_if(|(m, _)| *m == menu) {
            if was {
                changed |= self.field_menu_pick(value, k);
            }
        }
        if self.clicked(r) {
            if !was {
                self.field_scroll = 0;
            }
            let at = self.char_at(value, r, self.input.mouse.x);
            self.focus = Some(id.to_string());
            match self.taps {
                // a double click selects the word under the pointer, a triple click all
                2 => {
                    let chars: Vec<char> = value.chars().collect();
                    (self.anchor, self.caret) = word_at(&chars, self.char_under(value, r, self.input.mouse.x));
                }
                n if n >= 3 => (self.anchor, self.caret) = (0, value.chars().count()),
                _ => (self.caret, self.anchor) = (at, at),
            }
        } else if self.input.right && self.hovered(r) && self.popup.is_none() {
            self.open_field_menu(id, r, value);
        } else if was && self.input.pressed && !self.hovered(r) && !self.block.is_some_and(|b| b.contains(self.input.mouse)) {
            // a press elsewhere ends the typing; one on the field's menu does not
            self.focus = None;
        }
        // while the field's menu is open, the keys are the menu's
        if self.focus.as_deref() == Some(id) && self.popup.is_none() {
            let n = value.chars().count();
            self.caret = self.caret.min(n);
            self.anchor = self.anchor.min(n);
            for e in std::mem::take(&mut self.input.edits) {
                changed |= self.edit_field(value, &e);
            }
            if self.input.enter || self.input.escape {
                self.focus = None;
            }
        }
        self.draw_field(id, r, value, placeholder);
        changed
    }

    /// Right click on text field `id`: it takes the keyboard, the cursor goes to the pointer
    /// (a selection under the pointer stays), and its menu opens there: Cut, Copy, Paste and
    /// Select all, those that cannot be used greyed out. The menu's id is `<id>_menu`.
    fn open_field_menu(&mut self, id: &str, r: Rect, value: &str) {
        let was = self.focus.as_deref() == Some(id);
        if !was {
            self.field_scroll = 0;
        }
        let at = self.char_at(value, r, self.input.mouse.x);
        let (lo, hi) = (self.caret.min(self.anchor), self.caret.max(self.anchor));
        if !was || lo == hi || at < lo || at > hi {
            (self.caret, self.anchor) = (at, at);
        }
        self.focus = Some(id.to_string());
        let key = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };
        let items = vec![format!("Cut\t{key}+X"), format!("Copy\t{key}+C"), format!("Paste\t{key}+V"), format!("Select all\t{key}+A")];
        let none_selected = self.caret == self.anchor;
        let disabled = vec![none_selected, none_selected, self.clipboard().is_none(), value.is_empty()];
        let anchor = Rect::new(self.input.mouse.x, self.input.mouse.y, 0.0, 0.0);
        self.open_popup(&format!("{id}_menu"), anchor, items, 0, None, disabled);
    }

    /// Does item `k` of a text field's menu (see `open_field_menu`) to the focused field's
    /// `value`; true when the text changed.
    fn field_menu_pick(&mut self, value: &mut String, k: usize) -> bool {
        let edit = match k {
            0 => Edit::Key(EditKey::Cut, false),
            1 => Edit::Key(EditKey::Copy, false),
            2 => match self.clipboard() {
                Some(text) => Edit::Paste(text),
                None => return false,
            },
            _ => Edit::Key(EditKey::SelectAll, false),
        };
        self.edit_field(value, &edit)
    }

    /// Text on the clipboard, if any: the system's, or the self-test's stand-in.
    fn clipboard(&self) -> Option<String> {
        if let Some(t) = &self.test_clipboard {
            return Some(t.clone()).filter(|t| !t.is_empty());
        }
        // the browser build has real inputs over its fields, with the browser's own menu
        #[cfg(not(target_arch = "wasm32"))]
        return miniquad::window::clipboard_get().filter(|t| !t.is_empty());
        #[cfg(target_arch = "wasm32")]
        None
    }

    /// Applies one edit to the focused field's `value`; true when the text changed.
    fn edit_field(&mut self, value: &mut String, e: &Edit) -> bool {
        let chars: Vec<char> = value.chars().collect();
        let n = chars.len();
        let (lo, hi) = (self.caret.min(self.anchor), self.caret.max(self.anchor));
        let selected: String = chars[lo..hi].iter().collect();
        let go = |ui: &mut Self, to: usize, shift: bool| {
            ui.caret = to.min(n);
            if !shift {
                ui.anchor = ui.caret;
            }
        };
        match e {
            Edit::Char(c) => return self.replace_selection(value, &c.to_string()),
            Edit::Paste(text) => {
                // one line: line breaks and tabs become spaces
                let line: String = text.trim_end_matches(['\r', '\n']).chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
                return self.replace_selection(value, &line);
            }
            Edit::Key(k, shift) => {
                let shift = *shift;
                match k {
                    EditKey::Left if lo != hi && !shift => go(self, lo, false),
                    EditKey::Right if lo != hi && !shift => go(self, hi, false),
                    EditKey::Left => go(self, self.caret.saturating_sub(1), shift),
                    EditKey::Right => go(self, self.caret + 1, shift),
                    EditKey::WordLeft => go(self, word_start(&chars, self.caret), shift),
                    EditKey::WordRight => go(self, word_end(&chars, self.caret), shift),
                    EditKey::Home => go(self, 0, shift),
                    EditKey::End => go(self, n, shift),
                    EditKey::SelectAll => {
                        self.anchor = 0;
                        self.caret = n;
                    }
                    EditKey::Copy => {
                        if lo != hi {
                            self.copied = Some(selected);
                        }
                    }
                    EditKey::Cut => {
                        if lo != hi {
                            self.copied = Some(selected);
                            return self.replace_selection(value, "");
                        }
                    }
                    EditKey::Backspace | EditKey::Delete => {
                        if lo == hi {
                            if *k == EditKey::Backspace && self.caret > 0 {
                                self.anchor = self.caret - 1;
                            } else if *k == EditKey::Delete && self.caret < n {
                                self.anchor = self.caret + 1;
                            } else {
                                return false;
                            }
                        }
                        return self.replace_selection(value, "");
                    }
                }
            }
        }
        false
    }

    /// Puts `text` in place of the selection (or at the cursor), as much as fits in
    /// `FIELD_MAX_CHARS`; true when the value changed.
    fn replace_selection(&mut self, value: &mut String, text: &str) -> bool {
        let chars: Vec<char> = value.chars().collect();
        let (lo, hi) = (self.caret.min(self.anchor), self.caret.max(self.anchor));
        let room = FIELD_MAX_CHARS.saturating_sub(chars.len() - (hi - lo));
        let ins: Vec<char> = text.chars().take(room).collect();
        if lo == hi && ins.is_empty() {
            return false;
        }
        let new: String = chars[..lo].iter().chain(ins.iter()).chain(chars[hi..].iter()).collect();
        self.caret = lo + ins.len();
        self.anchor = self.caret;
        let changed = new != *value;
        *value = new;
        changed
    }

    /// Index of the character under `x` in a field showing `value` (the last one when `x`
    /// is past the end).
    fn char_under(&self, value: &str, r: Rect, x: f32) -> usize {
        let chars: Vec<char> = value.chars().collect();
        let from = self.field_scroll.min(chars.len());
        let x0 = r.x + 9.0;
        (from..chars.len())
            .find(|&i| x < x0 + self.measure(&chars[from..=i].iter().collect::<String>(), 15.0))
            .unwrap_or(chars.len().saturating_sub(1))
    }

    /// Cursor position (character index) nearest to `x` in a field showing `value`.
    fn char_at(&self, value: &str, r: Rect, x: f32) -> usize {
        let chars: Vec<char> = value.chars().collect();
        let from = self.field_scroll.min(chars.len());
        let x0 = r.x + 9.0;
        let mut best = (chars.len(), f32::MAX);
        for i in from..=chars.len() {
            let w = self.measure(&chars[from..i].iter().collect::<String>(), 15.0);
            let d = (x0 + w - x).abs();
            if d < best.1 {
                best = (i, d);
            }
            if x0 + w > x + 20.0 {
                break;
            }
        }
        best.0
    }

    fn draw_field(&mut self, id: &str, r: Rect, value: &str, placeholder: &str) {
        let focused = self.focus.as_deref() == Some(id);
        rrect(r, 4.0, if focused { BG } else { PANEL2 });
        rrect_lines(r, 4.0, if focused { ACCENT } else { BORDER });
        let ty = r.y + r.h / 2.0 + 5.0;
        if !focused {
            if value.is_empty() {
                self.text(placeholder, r.x + 8.0, ty, 15.0, MUTED);
            } else {
                self.text_fit(value, r.x + 8.0, ty, 15.0, TEXT, r.w - 18.0);
            }
            return;
        }
        // focused: the part around the cursor, the selection and the cursor
        let chars: Vec<char> = value.chars().collect();
        let n = chars.len();
        let avail = r.w - 18.0;
        let width = |ui: &Self, a: usize, b: usize| ui.measure(&chars[a..b].iter().collect::<String>(), 15.0);
        let caret = self.caret.min(n);
        let mut from = self.field_scroll.min(caret);
        while from < caret && width(self, from, caret) > avail {
            from += 1;
        }
        while from > 0 && width(self, from - 1, n) <= avail {
            from -= 1;
        }
        self.field_scroll = from;
        let mut to = from;
        while to < n && width(self, from, to + 1) <= avail {
            to += 1;
        }
        let (lo, hi) = (self.caret.min(self.anchor).clamp(from, to), self.caret.max(self.anchor).clamp(from, to));
        if lo < hi {
            let x0 = r.x + 9.0 + width(self, from, lo);
            draw_rectangle(x0, r.y + 6.0, width(self, lo, hi), r.h - 12.0, ACCENT_DIM);
        }
        self.text(&chars[from..to].iter().collect::<String>(), r.x + 8.0, ty, 15.0, TEXT);
        if (self.time * 2.0).fract() < 0.6 {
            let x = r.x + 9.0 + width(self, from, caret);
            draw_line(x, r.y + 6.0, x, r.y + r.h - 6.0, 1.5, ACCENT);
        }
    }

    /// Button that opens a list; returns the picked index once chosen.
    pub fn dropdown(&mut self, id: &str, r: Rect, label: &str, items: &[String]) -> Option<usize> {
        self.mark(id, r);
        let hov = self.hovered(r);
        rrect(r, 5.0, if hov { PANEL3 } else { PANEL2 });
        rrect_lines(r, 5.0, BORDER);
        self.text_fit(label, r.x + 10.0, r.y + r.h / 2.0 + 5.0, 15.0, TEXT, r.w - 34.0);
        down_arrow(r.x + r.w - 16.0, r.y + r.h / 2.0);
        let current = items.iter().position(|s| s == label);
        match self.popup_on_click(id, r, r, current, || (items.to_vec(), 0)) {
            Some(Pick::Item(i)) => Some(i),
            _ => None,
        }
    }

    /// Small arrow button that opens a menu under `anchor`; returns what was done with an
    /// item. `items` (the items, and how many of the first ones can be removed) is only
    /// built when the menu opens.
    pub fn menu_button(&mut self, id: &str, r: Rect, anchor: Rect, items: impl FnOnce() -> (Vec<String>, usize)) -> Option<Pick> {
        self.mark(id, r);
        let open = self.popup.as_ref().is_some_and(|p| p.id == id);
        rrect(r, 5.0, if self.hovered(r) || open { PANEL3 } else { PANEL2 });
        down_arrow(r.x + r.w / 2.0, r.y + r.h / 2.0);
        self.popup_on_click(id, r, anchor, None, items)
    }

    /// Replaces the items of the open popup `id` (after one was removed), keeping it open.
    pub fn set_popup_items(&mut self, id: &str, items: Vec<String>, removable: usize) {
        if let Some(p) = self.popup.as_mut().filter(|p| p.id == id && !items.is_empty()) {
            p.hot = p.hot.map(|h| h.min(items.len() - 1));
            p.items = items;
            p.removable = removable;
        }
    }

    /// Opens the popup `id` when `r` is clicked, with item `hot` highlighted; returns what
    /// was done with an item, once.
    fn popup_on_click(&mut self, id: &str, r: Rect, anchor: Rect, hot: Option<usize>, items: impl FnOnce() -> (Vec<String>, usize)) -> Option<Pick> {
        if self.clicked(r) {
            let (items, removable) = items();
            if !items.is_empty() {
                self.open_popup(id, anchor, items, removable, hot, Vec::new());
                // Do not let this same tap close the popup again in end().
                self.swallow = true;
                self.tap = false;
            }
        }
        if let Some((pid, i)) = &self.popup_result {
            if pid == id {
                let i = *i;
                self.popup_result = None;
                return Some(i);
            }
        }
        None
    }

    /// Opens popup `id` under `anchor`, as wide as its items need (at least the anchor);
    /// `removable`, `hot` and `disabled` as in `Popup`.
    fn open_popup(&mut self, id: &str, anchor: Rect, items: Vec<String>, removable: usize, hot: Option<usize>, disabled: Vec<bool>) {
        let widest = items
            .iter()
            .map(|s| match s.split_once('\t') {
                Some((a, b)) => self.measure(a, 15.0) + 12.0 + self.measure(b, 13.0),
                None => self.measure(s, 15.0),
            })
            .fold(0.0, f32::max);
        let widest = widest + if removable > 0 { REMOVE_W - 6.0 } else { 0.0 };
        let w = (widest + 24.0).clamp(anchor.w.max(180.0), 520.0_f32.max(anchor.w)).min(screen_width() - 8.0);
        let hot = hot.filter(|&h| h < items.len());
        self.popup = Some(Popup { id: id.to_string(), anchor, items, removable, w, hot, disabled });
    }
}

fn popup_rect(p: &Popup) -> Rect {
    let h = p.items.len() as f32 * 28.0 + 8.0;
    let y = if p.anchor.y + p.anchor.h + h > screen_height() - 4.0 {
        (p.anchor.y - h).max(4.0)
    } else {
        p.anchor.y + p.anchor.h + 2.0
    };
    let x = p.anchor.x.min(screen_width() - p.w - 4.0).max(4.0);
    Rect::new(x, y, p.w, h)
}

/// Where key `k` moves a list's cursor from `at` (see `Ui::list_keys`): `n` rows, `page` on
/// screen from row `first`, only rows passing `pick` taken. Stays put where there is no
/// such row to go to.
fn list_move(k: Nav, at: Option<usize>, n: usize, page: usize, first: usize, pick: &impl Fn(usize) -> bool) -> Option<usize> {
    let after = |from: usize| (from..n).find(|&i| pick(i));
    let before = |to: usize| (0..to.min(n)).rev().find(|&i| pick(i));
    let page = page.max(1);
    match (k, at) {
        (Nav::Delete, at) => at,
        (Nav::Home, at) => after(0).or(at),
        (Nav::End, at) => before(n).or(at),
        // the first time, the cursor starts on the first row shown
        (_, None) => after(first.min(n - 1)).or_else(|| before(first)),
        (Nav::Up, Some(c)) => before(c).or(Some(c)),
        (Nav::Down, Some(c)) => after(c + 1).or(Some(c)),
        (Nav::PageUp, Some(c)) => {
            let t = c.saturating_sub(page);
            (t..c).find(|&i| pick(i)).or_else(|| before(t)).or(Some(c))
        }
        (Nav::PageDown, Some(c)) => {
            let t = (c + page).min(n - 1);
            before(t + 1).filter(|&i| i > c).or_else(|| after(t + 1)).or(Some(c))
        }
    }
}

/// First row to show of a list that shows `visible` rows from `scroll`, so that row `row`
/// is among them.
pub fn scroll_to_show(row: usize, scroll: usize, visible: usize) -> usize {
    if row < scroll {
        row
    } else if row >= scroll + visible.max(1) {
        row + 1 - visible.max(1)
    } else {
        scroll
    }
}

/// Outline of the row that has the keyboard cursor of a list.
pub fn focus_ring(r: Rect) {
    rrect_lines(r, 5.0, ACCENT);
    rrect_lines(Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), 4.0, ACCENT);
}

fn down_arrow(cx: f32, cy: f32) {
    draw_triangle(vec2(cx - 5.0, cy - 2.5), vec2(cx + 5.0, cy - 2.5), vec2(cx, cy + 3.5), MUTED);
}

pub fn rrect(r: Rect, rad: f32, c: Color) {
    let rad = rad.min(r.w / 2.0).min(r.h / 2.0);
    if rad < 0.5 {
        draw_rectangle(r.x, r.y, r.w, r.h, c);
        return;
    }
    draw_rectangle(r.x + rad, r.y, r.w - 2.0 * rad, r.h, c);
    draw_rectangle(r.x, r.y + rad, rad, r.h - 2.0 * rad, c);
    draw_rectangle(r.x + r.w - rad, r.y + rad, rad, r.h - 2.0 * rad, c);
    for (x, y) in [
        (r.x + rad, r.y + rad),
        (r.x + r.w - rad, r.y + rad),
        (r.x + rad, r.y + r.h - rad),
        (r.x + r.w - rad, r.y + r.h - rad),
    ] {
        draw_circle(x, y, rad, c);
    }
}

pub fn rrect_lines(r: Rect, rad: f32, c: Color) {
    let rad = rad.min(r.w / 2.0).min(r.h / 2.0);
    draw_line(r.x + rad, r.y + 0.5, r.x + r.w - rad, r.y + 0.5, 1.0, c);
    draw_line(r.x + rad, r.y + r.h - 0.5, r.x + r.w - rad, r.y + r.h - 0.5, 1.0, c);
    draw_line(r.x + 0.5, r.y + rad, r.x + 0.5, r.y + r.h - rad, 1.0, c);
    draw_line(r.x + r.w - 0.5, r.y + rad, r.x + r.w - 0.5, r.y + r.h - rad, 1.0, c);
    let seg = 6;
    for (cx, cy, a0) in [
        (r.x + rad, r.y + rad, std::f32::consts::PI),
        (r.x + r.w - rad, r.y + rad, 1.5 * std::f32::consts::PI),
        (r.x + r.w - rad, r.y + r.h - rad, 0.0),
        (r.x + rad, r.y + r.h - rad, 0.5 * std::f32::consts::PI),
    ] {
        for i in 0..seg {
            let a = a0 + std::f32::consts::FRAC_PI_2 * i as f32 / seg as f32;
            let b = a0 + std::f32::consts::FRAC_PI_2 * (i + 1) as f32 / seg as f32;
            let r0 = rad - 0.5;
            draw_line(cx + r0 * a.cos(), cy + r0 * a.sin(), cx + r0 * b.cos(), cy + r0 * b.sin(), 1.0, c);
        }
    }
}

pub fn col(c: [u8; 3]) -> Color {
    Color::from_rgba(c[0], c[1], c[2], 255)
}

/// Ko-fi's blue, for the heart on the "Support on Ko-fi" button.
pub const KOFI_BLUE: Color = Color::new(0.447, 0.643, 0.949, 1.0);

/// Small heart centred on (cx, cy), `s` px wide.
pub fn heart(cx: f32, cy: f32, s: f32, c: Color) {
    let r = s * 0.27;
    draw_circle(cx - r, cy - r * 0.4, r, c);
    draw_circle(cx + r, cy - r * 0.4, r, c);
    draw_triangle(vec2(cx - 2.0 * r, cy - r * 0.15), vec2(cx + 2.0 * r, cy - r * 0.15), vec2(cx, cy + s * 0.5), c);
}

/// Arrow head pointing left or right, centred on (cx, cy), `s` px high (drawn with lines:
/// "‹" and "›" are not among the font's cached glyphs).
pub fn chevron(cx: f32, cy: f32, s: f32, left: bool, c: Color) {
    let d = if left { -s / 4.0 } else { s / 4.0 };
    draw_line(cx - d, cy - s / 2.0, cx + d, cy, 2.0, c);
    draw_line(cx + d, cy, cx - d, cy + s / 2.0, 2.0, c);
}

/// Colour swatch with a thin outline.
pub fn swatch(r: Rect, c: [u8; 3]) {
    rrect(r, 4.0, col(c));
    rrect_lines(r, 4.0, Color::new(1.0, 1.0, 1.0, 0.18));
}

/// The run of characters of one kind (letters and digits, spaces, or other signs) around
/// character `i`, as (start, end): what a double click selects.
fn word_at(chars: &[char], i: usize) -> (usize, usize) {
    if chars.is_empty() {
        return (0, 0);
    }
    let i = i.min(chars.len() - 1);
    let kind = |c: char| if c.is_alphanumeric() { 0 } else if c.is_whitespace() { 1 } else { 2 };
    let k = kind(chars[i]);
    let start = (0..i).rev().take_while(|&j| kind(chars[j]) == k).last().unwrap_or(i);
    let end = (i + 1..chars.len()).take_while(|&j| kind(chars[j]) == k).last().map_or(i + 1, |j| j + 1);
    (start, end)
}

/// Start of the word before `at` (spaces before it skipped).
fn word_start(chars: &[char], at: usize) -> usize {
    let mut i = at.min(chars.len());
    while i > 0 && chars[i - 1].is_whitespace() {
        i -= 1;
    }
    while i > 0 && !chars[i - 1].is_whitespace() {
        i -= 1;
    }
    i
}

/// End of the word after `at` (spaces before it skipped).
fn word_end(chars: &[char], at: usize) -> usize {
    let mut i = at.min(chars.len());
    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
    }
    while i < chars.len() && !chars[i].is_whitespace() {
        i += 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::{Nav, list_move, scroll_to_show, word_at};

    /// Rows 0 and 4 are group headers: the cursor never lands on them.
    fn colour(i: usize) -> bool {
        i != 0 && i != 4
    }

    #[test]
    fn cursor_skips_headers() {
        let mv = |k, at| list_move(k, at, 9, 3, 0, &colour);
        assert_eq!(mv(Nav::Down, None), Some(1), "a cursor not yet placed starts on the first row shown");
        assert_eq!(mv(Nav::Down, Some(3)), Some(5));
        assert_eq!(mv(Nav::Up, Some(5)), Some(3));
        assert_eq!(mv(Nav::Up, Some(1)), Some(1), "nothing above the first colour");
        assert_eq!(mv(Nav::Down, Some(8)), Some(8), "nothing below the last row");
        assert_eq!(mv(Nav::Home, Some(6)), Some(1));
        assert_eq!(mv(Nav::End, None), Some(8));
        assert_eq!(mv(Nav::Delete, Some(6)), Some(6));
    }

    #[test]
    fn cursor_moves_a_page() {
        let mv = |k, at| list_move(k, at, 9, 3, 0, &colour);
        assert_eq!(mv(Nav::PageDown, Some(1)), Some(3), "row 4 is a header: the nearest colour before it");
        assert_eq!(mv(Nav::PageDown, Some(2)), Some(5), "a page of 3 rows from row 2");
        assert_eq!(mv(Nav::PageDown, Some(3)), Some(6));
        assert_eq!(mv(Nav::PageDown, Some(7)), Some(8));
        assert_eq!(mv(Nav::PageUp, Some(7)), Some(5), "row 4 is a header: the nearest colour after it");
        assert_eq!(mv(Nav::PageUp, Some(3)), Some(1));
        assert_eq!(mv(Nav::PageUp, Some(1)), Some(1));
    }

    #[test]
    fn cursor_starts_in_view() {
        assert_eq!(list_move(Nav::Up, None, 9, 3, 4, &colour), Some(5), "the first colour shown when scrolled to row 4");
        assert_eq!(list_move(Nav::Down, None, 9, 3, 20, &colour), Some(8), "scrolled past the end: the last row");
    }

    #[test]
    fn double_click_selects_a_word() {
        let chars: Vec<char> = "PR122+BV10  Opera Rose".chars().collect();
        assert_eq!(word_at(&chars, 2), (0, 5), "letters and digits: PR122");
        assert_eq!(word_at(&chars, 5), (5, 6), "a sign on its own: +");
        assert_eq!(word_at(&chars, 10), (10, 12), "the spaces between words");
        assert_eq!(word_at(&chars, 40), (18, 22), "past the end: the last word");
        assert_eq!(word_at(&[], 0), (0, 0));
    }

    #[test]
    fn scrolls_to_show_the_cursor() {
        assert_eq!(scroll_to_show(2, 5, 4), 2);
        assert_eq!(scroll_to_show(6, 5, 4), 5);
        assert_eq!(scroll_to_show(9, 5, 4), 6);
    }
}
