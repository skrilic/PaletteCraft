//! "Adjust for <medium>": one preset per paint medium that prepares the picture as a
//! reference to paint from, like a photo editor's preset with automatic tones.
//!
//! In order: a gentle white balance (only a cast beyond a small tolerance, and only half of
//! it, so warm or cool light stays);
//! the lightness is split into a base (guided filter, large radius), mid detail (clarity)
//! and fine detail (texture); the base gets the tones (exposure, shadows, highlights,
//! contrast, and blacks and whites mapped onto the lightness range the medium reaches);
//! the detail is kept or simplified by the Detail step; colours more saturated than paints
//! reach are softened. Dehaze is left alone: haze in the distance is the aerial perspective
//! a painter keeps.

use crate::colour::{lab_to_lin, lin_to_srgb8, srgb8_to_lab};
use crate::km::{DEFAULT_WHITE, PAPER};
use crate::palette::Medium;
use image::RgbImage;

/// Detail steps: `DETAIL_MIN` = broad shapes, `DETAIL_MAX` = all of the picture's detail.
pub const DETAIL_MIN: i32 = 1;
pub const DETAIL_MAX: i32 = 10;

/// Long side of the working copy the fine-detail radii are given for (`imgproc::WORK_MAX_SIDE`).
const REF_SIDE: f32 = 1400.0;
/// Base layer (clarity scale): guided-filter radius as a share of the long side, and the
/// edge strength (L*) it keeps.
pub const BASE_RADIUS: f32 = 0.02;
pub const BASE_EDGE: f32 = 10.0;
/// The base layer's filter works on a copy shrunk until its radius is about this many
/// pixels (fast guided filter): its coefficients change slowly at that scale anyway.
pub const BASE_COARSE_RADIUS: usize = 7;
/// Fine detail (texture) removed below `DETAIL_MAX`: guided-filter radius in px (at
/// `REF_SIDE`) and edge strength (L*) it keeps, from step `DETAIL_MAX - 1` to step `DETAIL_MIN`.
pub const FINE_RADIUS: [f32; 2] = [1.0, 8.0];
pub const FINE_EDGE: [f32; 2] = [2.0, 12.0];
/// Share of the mid detail (clarity) kept at step `DETAIL_MIN`; all of it at `DETAIL_MAX`.
pub const CLARITY_MIN: f32 = 0.5;
/// Exposure: share of the way the median lightness moves towards the middle of the range,
/// and the limits of the gamma doing it (a dark picture stays fairly dark).
pub const EXPOSURE_PULL: f32 = 0.2;
pub const EXPOSURE_GAMMA: [f32; 2] = [0.8, 1.25];
/// Percentiles of the base lightness taken as the picture's black and white points.
pub const TONE_PERCENTILES: [f32; 2] = [0.005, 0.995];
/// Steps of the table the tones are read from, per pixel (linear between steps).
const TONE_STEPS: usize = 1024;
/// Shadows and highlights: lift of the lightness range at 2/7, and drop at 5/7, per unit of
/// the preset's value; the deepest darks and the lightest lights stay where they are.
pub const SHADOWS_PEAK: f32 = 0.6;
/// White balance: light near-neutral pixels (chroma below, lightness within) give the cast;
/// only what goes beyond `WB_TOLERANCE` in a* or b* counts as one (less is taken as the
/// colour of the light), corrected by `WB_STRENGTH`, at most `WB_MAX`, and only when at
/// least `WB_MIN_SHARE` of the pixels are such. Darker colours get less of it: black stays black.
pub const WB_NEUTRAL_CHROMA: f32 = 12.0;
pub const WB_LIGHTNESS: [f32; 2] = [60.0, 97.0];
pub const WB_TOLERANCE: f32 = 4.0;
pub const WB_STRENGTH: f32 = 0.5;
pub const WB_MAX: f32 = 4.0;
pub const WB_MIN_SHARE: f32 = 0.02;
/// Vibrance: chroma below `CHROMA_KNEE` stays, above it is softened towards `CHROMA_MAX`.
pub const CHROMA_KNEE: f32 = 55.0;
pub const CHROMA_MAX: f32 = 85.0;

/// The tones one medium gets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    /// Lightness L* of the darkest passage the medium paints: the picture's black point.
    pub dark: f32,
    /// Lightness of the lightest: the white paper (watercolor) or white paint.
    pub light: f32,
    /// Shadows opened (0..0.5): lifts the dark third of the range.
    pub shadows: f32,
    /// Highlights held (0..0.5): darkens the light third of the range.
    pub highlights: f32,
    /// Mid-tone contrast (S-curve, 0..1).
    pub contrast: f32,
    /// Detail step the preset starts with.
    pub detail: i32,
}

pub fn preset(m: Medium) -> Preset {
    let white = srgb8_to_lab(DEFAULT_WHITE)[0];
    match m {
        Medium::Watercolor => Preset { dark: 22.0, light: srgb8_to_lab(PAPER)[0], shadows: 0.2, highlights: 0.2, contrast: 0.0, detail: 4 },
        Medium::Acrylic => Preset { dark: 16.0, light: white, shadows: 0.15, highlights: 0.15, contrast: 0.1, detail: 6 },
        Medium::Oil => Preset { dark: 10.0, light: white, shadows: 0.1, highlights: 0.15, contrast: 0.2, detail: 7 },
    }
}

/// The picture adjusted for painting in `medium`, with detail step `detail`.
pub fn apply(img: &RgbImage, medium: Medium, detail: i32) -> RgbImage {
    let p = preset(medium);
    let (w, h) = (img.width() as usize, img.height() as usize);
    if w == 0 || h == 0 {
        return img.clone();
    }
    let lab: Vec<[f32; 3]> = img.pixels().map(|px| srgb8_to_lab(px.0)).collect();
    let (da, db, lw) = white_balance(&lab);
    // the shift grows with lightness as a camera's cast does (L* is about the cube root of
    // luminance), full at the light neutrals it was measured on
    let wb = |c: &[f32; 3]| ((c[0] + 16.0) / (lw + 16.0)).min(1.0);
    let l: Vec<f32> = lab.iter().map(|c| c[0]).collect();
    let mut a: Vec<f32> = lab.iter().map(|c| c[1] + da * wb(c)).collect();
    let mut b: Vec<f32> = lab.iter().map(|c| c[2] + db * wb(c)).collect();
    drop(lab);

    let long = w.max(h) as f32;
    let base_r = ((long * BASE_RADIUS).round() as usize).max(1);
    let base = guided_coarse(&l, w, h, base_r, BASE_EDGE * BASE_EDGE, (base_r / BASE_COARSE_RADIUS).max(1));
    let detail = detail.clamp(DETAIL_MIN, DETAIL_MAX);
    // 0 at all detail, 1 at the broadest shapes
    let s = (DETAIL_MAX - detail) as f32 / (DETAIL_MAX - DETAIL_MIN) as f32;
    let smooth = if detail < DETAIL_MAX {
        let r = ((lerp(FINE_RADIUS, s) * long / REF_SIDE).round() as usize).max(1);
        let eps = lerp(FINE_EDGE, s).powi(2);
        a = guided(&a, w, h, r, eps);
        b = guided(&b, w, h, r, eps);
        guided(&l, w, h, r, eps)
    } else {
        l
    };
    let clarity = 1.0 - (1.0 - CLARITY_MIN) * s;

    // tones, from the base layer's black point, white point and median
    let mut sample: Vec<f32> = base.iter().step_by(7).copied().collect();
    let last = sample.len() - 1;
    let mut pick = |q: f32| *sample.select_nth_unstable_by((last as f32 * q) as usize, |x, y| x.total_cmp(y)).1;
    let (lo, hi, med) = (pick(TONE_PERCENTILES[0]), pick(TONE_PERCENTILES[1]), pick(0.5));
    let range = (hi - lo).max(1.0);
    // detail scaled like the tones (less where the range is compressed)
    let gain = ((p.light - p.dark) / range).clamp(0.5, 1.5);
    let mt = ((med - lo) / range).clamp(0.02, 0.98);
    let target = mt + EXPOSURE_PULL * (0.5 - mt);
    let gamma = (target.ln() / mt.ln()).clamp(EXPOSURE_GAMMA[0], EXPOSURE_GAMMA[1]);

    // the base lightness's place in its range (0..1) to the medium's lightness
    let table: Vec<f32> =
        (0..=TONE_STEPS).map(|i| p.dark + (p.light - p.dark) * tone((i as f32 / TONE_STEPS as f32).powf(gamma), &p)).collect();
    let tones = |v: f32| {
        let x = ((v - lo) / range).clamp(0.0, 1.0) * TONE_STEPS as f32;
        let i = (x as usize).min(TONE_STEPS - 1);
        table[i] + (table[i + 1] - table[i]) * (x - i as f32)
    };

    let mut out = RgbImage::new(w as u32, h as u32);
    for (i, px) in out.pixels_mut().enumerate() {
        let li = (tones(base[i]) + gain * clarity * (smooth[i] - base[i])).clamp(p.dark, p.light);
        let (ai, bi) = soften_chroma(a[i], b[i]);
        px.0 = lab_to_srgb8_fit(li, ai, bi);
    }
    out
}

fn lerp(r: [f32; 2], s: f32) -> f32 {
    r[0] + (r[1] - r[0]) * s
}

/// Shadows, highlights and contrast on a lightness 0..1.
fn tone(t: f32, p: &Preset) -> f32 {
    // t²(1-t)⁵ peaks at 2/7 (1/65.88), flat at 0 and 1: deepest darks and whites stay
    let bump = |t: f32| 65.88 * t * t * (1.0 - t).powi(5);
    let t = (t + SHADOWS_PEAK * (p.shadows * bump(t) - p.highlights * bump(1.0 - t))).clamp(0.0, 1.0);
    t + p.contrast * (t * t * (3.0 - 2.0 * t) - t)
}

/// The a*, b* shift that takes away a colour cast beyond the tolerance, and the mean
/// lightness of the pixels it was measured on.
fn white_balance(lab: &[[f32; 3]]) -> (f32, f32, f32) {
    let (mut sa, mut sb, mut sl, mut k, mut total) = (0.0f64, 0.0f64, 0.0f64, 0usize, 0usize);
    let c2 = WB_NEUTRAL_CHROMA * WB_NEUTRAL_CHROMA;
    for c in lab.iter().step_by(3) {
        total += 1;
        if (WB_LIGHTNESS[0]..=WB_LIGHTNESS[1]).contains(&c[0]) && c[1] * c[1] + c[2] * c[2] < c2 {
            sa += c[1] as f64;
            sb += c[2] as f64;
            sl += c[0] as f64;
            k += 1;
        }
    }
    if k == 0 || (k as f32) < WB_MIN_SHARE * total as f32 {
        return (0.0, 0.0, 50.0);
    }
    let fix = |m: f64| {
        let m = (m / k as f64) as f32;
        let beyond = m.abs() - WB_TOLERANCE;
        if beyond <= 0.0 { 0.0 } else { -m.signum() * (beyond * WB_STRENGTH).min(WB_MAX) }
    };
    (fix(sa), fix(sb), (sl / k as f64) as f32)
}

fn soften_chroma(a: f32, b: f32) -> (f32, f32) {
    let c = (a * a + b * b).sqrt();
    if c <= CHROMA_KNEE {
        return (a, b);
    }
    let span = CHROMA_MAX - CHROMA_KNEE;
    let k = (CHROMA_KNEE + span * ((c - CHROMA_KNEE) / span).tanh()) / c;
    (a * k, b * k)
}

/// Lab to sRGB; a colour outside the sRGB gamut loses chroma (same lightness and hue) until it fits.
fn lab_to_srgb8_fit(l: f32, a: f32, b: f32) -> [u8; 3] {
    let inside = |c: [f32; 3]| c.iter().all(|v| (-1e-4..=1.0001).contains(v));
    let lin = lab_to_lin([l, a, b]);
    if inside(lin) {
        return lin_to_srgb8(lin);
    }
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..8 {
        let m = 0.5 * (lo + hi);
        if inside(lab_to_lin([l, a * m, b * m])) {
            lo = m;
        } else {
            hi = m;
        }
    }
    lin_to_srgb8(lab_to_lin([l, a * lo, b * lo]))
}

/// Guided filter with the picture as its own guide (He et al. 2010): smooths areas whose
/// local variance is well below `eps`, keeps edges well above it, without halos.
fn guided(p: &[f32], w: usize, h: usize, r: usize, eps: f32) -> Vec<f32> {
    let (ma, mb) = coefficients(p, w, h, r, eps);
    p.iter().zip(ma.iter().zip(&mb)).map(|(v, (a, b))| a * v + b).collect()
}

/// `guided` with its coefficients worked out on a copy shrunk `s` times and brought back to
/// full size (He and Sun 2015, fast guided filter); they multiply the full-size picture, so
/// its edges stay sharp.
fn guided_coarse(p: &[f32], w: usize, h: usize, r: usize, eps: f32, s: usize) -> Vec<f32> {
    if s <= 1 {
        return guided(p, w, h, r, eps);
    }
    let (sw, sh) = (w.div_ceil(s), h.div_ceil(s));
    let small = shrink(p, w, h, s);
    let rs = ((r as f32 / s as f32).round() as usize).max(1);
    let (ma, mb) = coefficients(&small, sw, sh, rs, eps);
    // bilinear, from the small copy's pixel centres to the full size's
    let axis = |n: usize, small_n: usize| -> Vec<(usize, usize, f32)> {
        (0..n)
            .map(|x| {
                let u = ((x as f32 + 0.5) / s as f32 - 0.5).clamp(0.0, (small_n - 1) as f32);
                let i = u as usize;
                (i, (i + 1).min(small_n - 1), u - i as f32)
            })
            .collect()
    };
    let xs = axis(w, sw);
    let (mut ra, mut rb) = (vec![0.0f32; sw], vec![0.0f32; sw]);
    let mut out = Vec::with_capacity(w * h);
    for (row, (y0, y1, fy)) in p.chunks_exact(w).zip(axis(h, sh)) {
        for (m, r) in [(&ma, &mut ra), (&mb, &mut rb)] {
            let (top, bottom) = (&m[y0 * sw..(y0 + 1) * sw], &m[y1 * sw..(y1 + 1) * sw]);
            for ((r, t), b) in r.iter_mut().zip(top).zip(bottom) {
                *r = t + (b - t) * fy;
            }
        }
        for (v, &(x0, x1, fx)) in row.iter().zip(&xs) {
            let a = ra[x0] + (ra[x1] - ra[x0]) * fx;
            let b = rb[x0] + (rb[x1] - rb[x0]) * fx;
            out.push(a * v + b);
        }
    }
    out
}

/// The guided filter's coefficients, averaged over each pixel's window.
fn coefficients(p: &[f32], w: usize, h: usize, r: usize, eps: f32) -> (Vec<f32>, Vec<f32>) {
    let mean = box_mean(p, w, h, r, |v| v);
    let mean_sq = box_mean(p, w, h, r, |v| v * v);
    let (ca, cb): (Vec<f32>, Vec<f32>) = mean
        .iter()
        .zip(&mean_sq)
        .map(|(m, m2)| {
            let var = (m2 - m * m).max(0.0);
            let k = var / (var + eps);
            (k, m - k * m)
        })
        .unzip();
    (box_mean(&ca, w, h, r, |v| v), box_mean(&cb, w, h, r, |v| v))
}

/// Each `s` x `s` block's average (fewer pixels at the right and bottom edges).
fn shrink(p: &[f32], w: usize, h: usize, s: usize) -> Vec<f32> {
    let (sw, sh) = (w.div_ceil(s), h.div_ceil(s));
    let mut sum = vec![0.0f32; sw * sh];
    for (y, row) in p.chunks_exact(w).enumerate() {
        let dst = &mut sum[(y / s) * sw..(y / s + 1) * sw];
        for (x, v) in row.iter().enumerate() {
            dst[x / s] += v;
        }
    }
    for (i, v) in sum.iter_mut().enumerate() {
        let (bx, by) = (i % sw, i / sw);
        let n = (s.min(w - bx * s) * s.min(h - by * s)) as f32;
        *v /= n;
    }
    sum
}

/// Mean of `f` over the (2r+1)² box around each pixel, clipped at the borders; running sums.
fn box_mean(src: &[f32], w: usize, h: usize, r: usize, f: impl Fn(f32) -> f32) -> Vec<f32> {
    // 1 / the window's length, for every length a clipped window can have
    let inv: Vec<f64> = (0..=2 * r + 1).map(|n| 1.0 / n.max(1) as f64).collect();
    let mut tmp = vec![0.0f32; w * h];
    // prefix[x * ROWS + k]: the sum over row k's first x pixels, for ROWS rows at a time
    // (independent sums keep the processor busy); a window is the difference of two
    const ROWS: usize = 8;
    let mut prefix = vec![0.0f64; (w + 1) * ROWS];
    for (rows, outs) in src.chunks(ROWS * w).zip(tmp.chunks_mut(ROWS * w)) {
        let n = rows.len() / w;
        let mut acc = [0.0f64; ROWS];
        for x in 0..w {
            let p = &mut prefix[(x + 1) * ROWS..(x + 2) * ROWS];
            for k in 0..n {
                acc[k] += f(rows[k * w + x]) as f64;
                p[k] = acc[k];
            }
        }
        for x in 0..w {
            let (lo, hi) = (x.saturating_sub(r), (x + r + 1).min(w));
            let k_inv = inv[hi - lo];
            let (a, b) = (&prefix[lo * ROWS..(lo + 1) * ROWS], &prefix[hi * ROWS..(hi + 1) * ROWS]);
            for k in 0..n {
                outs[k * w + x] = ((b[k] - a[k]) * k_inv) as f32;
            }
        }
    }
    let mut out = vec![0.0f32; w * h];
    let mut sum = vec![0.0f64; w];
    let add = |sum: &mut [f64], row: &[f32], sign: f64| {
        for (s, &v) in sum.iter_mut().zip(row) {
            *s += sign * v as f64;
        }
    };
    for row in tmp.chunks_exact(w).take(r + 1) {
        add(&mut sum, row, 1.0);
    }
    for (y, o) in out.chunks_exact_mut(w).enumerate() {
        let k = inv[(y + r + 1).min(h) - y.saturating_sub(r)];
        for (o, s) in o.iter_mut().zip(&sum) {
            *o = (s * k) as f32;
        }
        if y + r + 1 < h {
            add(&mut sum, &tmp[(y + r + 1) * w..(y + r + 2) * w], 1.0);
        }
        if y >= r {
            add(&mut sum, &tmp[(y - r) * w..(y - r + 1) * w], -1.0);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn ramp() -> RgbImage {
        RgbImage::from_fn(256, 48, |x, _| Rgb([x as u8; 3]))
    }

    fn labs(img: &RgbImage) -> Vec<[f32; 3]> {
        img.pixels().map(|p| srgb8_to_lab(p.0)).collect()
    }

    /// Noise around mid grey, left half darker than the right: texture and one strong edge.
    fn textured() -> RgbImage {
        let mut seed = 12345u32;
        RgbImage::from_fn(200, 120, |x, _| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let n = (seed >> 24) as i32 % 41 - 20;
            let v = if x < 100 { 80 } else { 170 } + n;
            Rgb([v.clamp(0, 255) as u8; 3])
        })
    }

    fn texture_energy(img: &RgbImage) -> f32 {
        let l = labs(img);
        let w = img.width() as usize;
        let mut sum = 0.0;
        let mut n = 0;
        for (i, c) in l.iter().enumerate() {
            let x = i % w;
            // within each half, away from the edge
            if x + 1 < w && x != 99 && x + 1 != 100 {
                sum += (c[0] - l[i + 1][0]).abs();
                n += 1;
            }
        }
        sum / n as f32
    }

    #[test]
    fn values_fit_the_medium() {
        for m in Medium::ALL {
            let p = preset(m);
            let out = apply(&ramp(), m, DETAIL_MAX);
            let ls: Vec<f32> = labs(&out).iter().map(|c| c[0]).collect();
            let (lo, hi) = ls.iter().fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
            assert!(lo >= p.dark - 0.6 && lo <= p.dark + 1.5, "{m:?}: darkest {lo}, wanted {}", p.dark);
            assert!(hi <= p.light + 0.6 && hi >= p.light - 1.5, "{m:?}: lightest {hi}, wanted {}", p.light);
        }
        // watercolor keeps its darks lighter than oil
        assert!(preset(Medium::Watercolor).dark > preset(Medium::Acrylic).dark);
        assert!(preset(Medium::Acrylic).dark > preset(Medium::Oil).dark);
    }

    #[test]
    fn greys_stay_grey() {
        for c in labs(&apply(&ramp(), Medium::Acrylic, 5)) {
            assert!(c[1].abs() < 1.5 && c[2].abs() < 1.5, "{c:?}");
        }
    }

    #[test]
    fn white_balance_takes_away_part_of_a_cast_only() {
        // light greys with a warm cast (b* about 10), and a few black pixels
        let warm = |r: u8, g: u8, b: u8| {
            RgbImage::from_fn(64, 64, move |x, y| {
                if x < 4 {
                    return Rgb([0, 0, 0]);
                }
                let d = ((x + y) % 16) as u8;
                Rgb([r + d, g + d, b + d])
            })
        };
        let mean_b = |img: &RgbImage| {
            let l = labs(img);
            let light: Vec<_> = l.iter().filter(|c| c[0] > 40.0).collect();
            light.iter().map(|c| c[2]).sum::<f32>() / light.len() as f32
        };
        let cast = warm(200, 190, 172);
        let before = mean_b(&cast);
        let out = apply(&cast, Medium::Oil, DETAIL_MAX);
        let after = mean_b(&out);
        assert!(before > 9.0 && before < 12.0, "test picture's cast: b* {before}");
        // beyond the tolerance, by half
        let want = before - (before - WB_TOLERANCE) * WB_STRENGTH;
        assert!((after - want).abs() < 1.0, "b* {before} -> {after}, wanted about {want}");
        // a slight tint is the colour of the light: it stays
        let tint = warm(200, 196, 189);
        let (b0, b1) = (mean_b(&tint), mean_b(&apply(&tint, Medium::Oil, DETAIL_MAX)));
        assert!(b0 < WB_TOLERANCE && (b0 - b1).abs() < 0.6, "b* {b0} -> {b1}");
        // black stays neutral
        let black = labs(&out)[0];
        assert!(black[1].abs() < 1.5 && black[2].abs() < 1.5, "{black:?}");
    }

    #[test]
    fn tones_keep_the_ends_and_their_order() {
        for m in Medium::ALL {
            let p = preset(m);
            let mut last = tone(0.0, &p);
            assert!(last.abs() < 1e-6 && (tone(1.0, &p) - 1.0).abs() < 1e-6);
            for i in 1..=100 {
                let t = tone(i as f32 / 100.0, &p);
                assert!(t > last, "{m:?}: tone not rising at {i}%");
                last = t;
            }
            let flat = Preset { shadows: 0.0, highlights: 0.0, ..p };
            assert!(tone(0.3, &p) > tone(0.3, &flat), "{m:?}: shadows opened");
            assert!(tone(0.7, &p) < tone(0.7, &flat), "{m:?}: highlights held");
        }
    }

    #[test]
    fn detail_steps_simplify_texture_and_keep_edges() {
        let img = textured();
        let outs: Vec<RgbImage> = [DETAIL_MIN, 5, DETAIL_MAX].iter().map(|&d| apply(&img, Medium::Acrylic, d)).collect();
        let e: Vec<f32> = outs.iter().map(texture_energy).collect();
        assert!(e[0] < e[1] && e[1] < e[2], "texture by detail step: {e:?}");
        assert!(e[0] < 0.5 * e[2], "step 1 should remove most texture: {e:?}");
        let halves = |img: &RgbImage| {
            let l = labs(img);
            let w = img.width() as usize;
            let (mut left, mut right) = (0.0, 0.0);
            for (i, c) in l.iter().enumerate() {
                if i % w < 100 { left += c[0] } else { right += c[0] }
            }
            (right - left) / (l.len() / 2) as f32
        };
        assert!(halves(&outs[0]) > 0.8 * halves(&outs[2]), "the edge between the halves stays");
    }

    #[test]
    fn same_size_and_deterministic() {
        let img = textured();
        let a = apply(&img, Medium::Watercolor, 3);
        assert_eq!(a.dimensions(), img.dimensions());
        assert_eq!(a, apply(&img, Medium::Watercolor, 3));
        assert_ne!(a, img);
    }

    #[test]
    fn box_mean_is_the_window_average() {
        let src: Vec<f32> = (0..30).map(|v| v as f32).collect();
        let m = box_mean(&src, 6, 5, 1, |v| v);
        // pixel (1, 1): rows 0..=2, columns 0..=2
        let want = [0.0, 1.0, 2.0, 6.0, 7.0, 8.0, 12.0, 13.0, 14.0].iter().sum::<f32>() / 9.0;
        assert!((m[7] - want).abs() < 1e-4);
        // corner (0, 0): 2 x 2 window
        assert!((m[0] - (0.0 + 1.0 + 6.0 + 7.0) / 4.0).abs() < 1e-4);
        // every pixel against the plain sum, more rows than are summed at a time, a window
        // wider than the picture, and a function of the values
        let (w, h) = (13, 19);
        let src: Vec<f32> = (0..w * h).map(|i| ((i * 37) % 101) as f32 * 0.7 - 20.0).collect();
        for r in [0, 3, 20] {
            let m = box_mean(&src, w, h, r, |v| v * v);
            for y in 0..h {
                for x in 0..w {
                    let (xs, ys) = (x.saturating_sub(r)..(x + r + 1).min(w), y.saturating_sub(r)..(y + r + 1).min(h));
                    let n = (xs.len() * ys.len()) as f32;
                    let sum: f32 = ys.flat_map(|yy| xs.clone().map(move |xx| (yy, xx))).map(|(yy, xx)| src[yy * w + xx].powi(2)).sum();
                    assert!((m[y * w + x] - sum / n).abs() < 1e-2, "r {r} at ({x}, {y}): {} vs {}", m[y * w + x], sum / n);
                }
            }
        }
    }

    #[test]
    fn coarse_filter_stays_close_to_the_full_one() {
        // lightness: two areas split by a slanted edge, a gradient and texture; sizes that
        // the shrink factor does not divide
        let (w, h) = (203, 131);
        let mut seed = 7u32;
        let p: Vec<f32> = (0..w * h)
            .map(|i| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let (x, y) = (i % w, i / w);
                let area = if x * 3 + y < 330 { 30.0 } else { 70.0 };
                area + y as f32 * 0.1 + ((seed >> 24) as f32 / 255.0 - 0.5) * 6.0
            })
            .collect();
        let full = guided(&p, w, h, 12, 100.0);
        let coarse = guided_coarse(&p, w, h, 12, 100.0, 3);
        assert_eq!(coarse.len(), full.len());
        let mean = full.iter().zip(&coarse).map(|(a, b)| (a - b).abs()).sum::<f32>() / p.len() as f32;
        assert!(mean < 0.5, "mean difference {mean} L*");
        // the edge stays as sharp as with the full filter (it crosses row 60 at x = 90)
        let jump = |q: &[f32]| {
            let row = &q[60 * w..61 * w];
            (row[92..100].iter().sum::<f32>() - row[80..88].iter().sum::<f32>()) / 8.0
        };
        assert!(jump(&coarse) > 0.95 * jump(&full) && jump(&coarse) > 30.0, "{} vs {}", jump(&coarse), jump(&full));
    }
}
