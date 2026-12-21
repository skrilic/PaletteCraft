//! Recipes as text in the app: paints and parts, how much to lighten, and the match word
//! with its explanation (hover or tap).
use crate::km::{MATCH_CLOSE, MATCH_EXCELLENT, MATCH_GOOD, Mixer, Recipe, match_label};
use crate::ui::{BAD, GOOD, MUTED, TEXT, Ui, WARN};
use macroquad::prelude::*;

pub(super) fn match_colour(de: f32) -> Color {
    if de < MATCH_GOOD {
        GOOD
    } else if de < MATCH_CLOSE {
        WARN
    } else {
        BAD
    }
}

/// The match words with their dE range and what they mean for the painter, best first
/// (explained in the app's pop-up and in the PDF legend).
pub(super) fn match_bands() -> [(&'static str, String, &'static str); 4] {
    [
        ("excellent", format!("below {MATCH_EXCELLENT}"), "hard to tell apart"),
        ("good", format!("{MATCH_EXCELLENT} to {MATCH_GOOD}"), "small difference, seen side by side"),
        ("close", format!("{MATCH_GOOD} to {MATCH_CLOSE}"), "clearly different; adjust the mix by eye"),
        ("rough", format!("{MATCH_CLOSE} or more"), "your paints cannot reach this colour well"),
    ]
}

/// Hover help for the match word and its dE number; the band of this recipe is highlighted.
pub(super) fn match_tip(de: f32) -> Vec<(String, Color)> {
    let here = match_label(de);
    let mut lines = vec![
        (format!("Colour match: {here}  (dE {de:.1})"), TEXT),
        ("dE (delta E) is how far the mixed colour is from the picture's".into(), MUTED),
        ("colour (the two swatches), measured in Lab colour space (CIE76).".into(), MUTED),
        ("0 means the same colour; about 2.3 is the smallest difference".into(), MUTED),
        ("most people can see side by side. Smaller is better.".into(), MUTED),
        (String::new(), MUTED),
    ];
    for ((word, range, meaning), band_colour) in match_bands().into_iter().zip([GOOD, GOOD, WARN, BAD]) {
        let colour = if word == here { band_colour } else { MUTED };
        lines.push((format!("{word}\t{range}\t{meaning}"), colour));
    }
    lines.push((String::new(), MUTED));
    lines.push(("The mixed colour comes from a paint-mixing model (Kubelka-Munk);".into(), MUTED));
    lines.push(("real paints, paper and brushwork can shift it a little.".into(), MUTED));
    lines
}

/// The paints and parts of `rc` broken into at most `max_lines` lines of width `w`; a line
/// that still does not fit is cut short when drawn.
pub(super) fn recipe_lines(ui: &Ui, m: &Mixer, rc: &Recipe, w: f32, max_lines: usize) -> Vec<String> {
    // mixture: "3 Cobalt Blue + 1 Crimson"; glazes: "Cobalt Blue, then Crimson"
    let (pieces, sep) = m.part_pieces(rc);
    let mut lines = vec![String::new()];
    for (k, piece) in pieces.iter().enumerate() {
        let n = lines.len();
        let last = &mut lines[n - 1];
        let joined = if k == 0 { piece.to_string() } else { format!("{last}{sep}{piece}") };
        if k > 0 && ui.measure(&joined, 15.0) > w && n < max_lines {
            last.push_str(sep.trim_end());
            lines.push(piece.to_string());
        } else {
            *last = joined;
        }
    }
    lines
}

/// Recipe for a narrow card: the paints and parts broken over up to `max_lines` lines where
/// they do not fit, then how much to lighten and how well it matches. Returns `(lines, match_tapped)`.
#[allow(clippy::too_many_arguments)]
pub(super) fn recipe_text_wrapped(ui: &mut Ui, id: &str, m: &Mixer, rc: &Recipe, x: f32, y: f32, w: f32, max_lines: usize) -> (usize, bool) {
    let lines = recipe_lines(ui, m, rc, w, max_lines);
    for (k, l) in lines.iter().enumerate() {
        ui.text_fit(l, x, y + 17.0 * k as f32, 15.0, TEXT, w);
    }
    let ly = y + 17.0 * lines.len() as f32;
    let lighten = m.describe_lighten(rc);
    // the dE number stays in the pop-up when the line is too short for it
    let mut ml = format!("{}  (dE {:.1})", match_label(rc.de), rc.de);
    if ui.measure(&lighten, 13.0) + ui.measure(&ml, 12.0) + 10.0 > w {
        ml = match_label(rc.de).to_string();
    }
    let mw = ui.measure(&ml, 12.0);
    ui.text_fit(&lighten, x, ly, 13.0, MUTED, w - mw - 10.0);
    ui.text(&ml, x + w - mw, ly, 12.0, match_colour(rc.de));
    let de = rc.de;
    let tapped = ui.tooltip_tappable(id, Rect::new(x + w - mw - 3.0, ly - 13.0, mw + 6.0, 17.0), || match_tip(de));
    (lines.len() + 1, tapped)
}

/// Whether `recipe_text` shows `rc` whole in width `w`; if not, use `recipe_text_wrapped`.
pub(super) fn recipe_fits(ui: &Ui, m: &Mixer, rc: &Recipe, w: f32) -> bool {
    let ml = format!("{}  (dE {:.1})", match_label(rc.de), rc.de);
    ui.measure(&m.describe_parts(rc), 15.0) <= w && ui.measure(&m.describe_lighten(rc), 13.0) + ui.measure(&ml, 12.0) + 10.0 <= w
}

/// Recipe in two lines: paints and parts, then how much to lighten and how well it matches.
/// `id` names the match label, which explains itself on hover or tap. Returns whether the match label was tapped.
pub(super) fn recipe_text(ui: &mut Ui, id: &str, m: &Mixer, rc: &Recipe, x: f32, y: f32, w: f32) -> bool {
    ui.text_fit(&m.describe_parts(rc), x, y, 15.0, TEXT, w);
    let ml = format!("{}  (dE {:.1})", match_label(rc.de), rc.de);
    let mw = ui.measure(&ml, 12.0);
    ui.text_fit(&m.describe_lighten(rc), x, y + 17.0, 13.0, MUTED, w - mw - 10.0);
    ui.text(&ml, x + w - mw, y + 17.0, 12.0, match_colour(rc.de));
    let de = rc.de;
    ui.tooltip_tappable(id, Rect::new(x + w - mw - 3.0, y + 4.0, mw + 6.0, 17.0), || match_tip(de))
}
