//! "Fewer paints": the smallest part of a palette that mixes a picture's colour levels as
//! well as the whole palette does.
//!
//! The recipes of a picture seldom use every paint of the palette. First the paints that no
//! recipe uses go: that changes no recipe. Then, round by round, each paint still kept is
//! tried out: the recipes that use it are searched again without it. It may go when every
//! one of those colour levels keeps its match rating (`match_band`) and its dE rises by at
//! most `FEWER_DE_SLACK` over the whole palette's recipe. Of the paints that may go, the one
//! that costs least (dE rise weighted by the level's share of the picture) goes, and the
//! next round starts. A paint that could not go is not tried again: with fewer paints the
//! best recipes only get worse. The work is time-sliced (`step`) like the recipe search.
//!
//! The white of acrylic and oil paints is not a recipe paint (it only lightens) and always
//! stays; one recipe paint always stays.

use crate::km::{Mixer, Recipe, match_band};

/// How much worse (dE) a colour level's recipe may get without the paints left out.
pub const FEWER_DE_SLACK: f32 = 1.0;

/// Whether `new` may replace `base`, the whole palette's recipe for the same colour level.
pub fn as_good(base: &Recipe, new: &Recipe) -> bool {
    new.de <= base.de + FEWER_DE_SLACK && match_band(new.de) <= match_band(base.de)
}

/// A paint being tried out: the recipes without it.
struct Trial {
    paint: usize,
    mixer: Mixer,
    /// Colour levels whose recipe uses the paint, and how many of them are searched.
    levels: Vec<usize>,
    searched: usize,
    recipes: Vec<Recipe>,
    /// dE rise so far, weighted by the levels' shares.
    cost: f32,
}

pub struct FewerPaints {
    mixer: Mixer,
    targets: Vec<[f32; 3]>,
    shares: Vec<f32>,
    max_paints: usize,
    allow_lighten: bool,
    /// Recipes with the whole palette, per colour level.
    pub base: Vec<Option<Recipe>>,
    /// Palette paints kept (all of them until the whole palette's recipes are found).
    pub keep: Vec<bool>,
    /// Recipes with the kept paints (once the whole palette's are found).
    pub recipes: Vec<Recipe>,
    /// Paints that could not go.
    needed: Vec<bool>,
    /// Paints still to try this round; the least used one last (popped first).
    queue: Vec<usize>,
    trial: Option<Trial>,
    /// The cheapest paint that may go this round, its cost and the recipes without it.
    best: Option<(usize, f32, Vec<Recipe>)>,
    started: bool,
    pub done: bool,
}

impl FewerPaints {
    /// Starts looking. `mixer` is the whole palette's recipe mixer, `targets` the colour
    /// levels (Lab) with their `shares` of the picture; `known` are recipes already found
    /// with that mixer (`None` where not yet).
    pub fn new(mixer: Mixer, targets: Vec<[f32; 3]>, shares: Vec<f32>, max_paints: usize, allow_lighten: bool, known: &[Option<Recipe>]) -> Self {
        let n = mixer.optics.len();
        let base = if known.len() == targets.len() { known.to_vec() } else { vec![None; targets.len()] };
        let done = mixer.candidates.len() < 2 || targets.is_empty();
        FewerPaints {
            mixer,
            targets,
            shares,
            max_paints,
            allow_lighten,
            base,
            keep: vec![true; n],
            recipes: Vec::new(),
            needed: vec![false; n],
            queue: Vec::new(),
            trial: None,
            best: None,
            started: false,
            done,
        }
    }

    /// Works for about `budget_ms` (at least one recipe search).
    pub fn step(&mut self, budget_ms: f64) {
        let start = macroquad::miniquad::date::now();
        while !self.done {
            self.work();
            if (macroquad::miniquad::date::now() - start) * 1000.0 > budget_ms {
                break;
            }
        }
    }

    /// Works until done (tests).
    #[cfg(test)]
    pub fn run(&mut self) {
        while !self.done {
            self.work();
        }
    }

    /// One piece of work: a recipe search, or the bookkeeping between them.
    fn work(&mut self) {
        if !self.started {
            match self.base.iter().position(Option::is_none) {
                Some(i) => {
                    self.base[i] = self.mixer.find(self.targets[i], self.max_paints, self.allow_lighten);
                    // no recipe at all: nothing to compare with
                    self.done = self.base[i].is_none();
                }
                None => self.start(),
            }
            return;
        }
        if let Some(t) = &mut self.trial {
            if let Some(&i) = t.levels.get(t.searched) {
                let base = self.base[i].as_ref().expect("whole palette's recipes are found first");
                match t.mixer.find(self.targets[i], self.max_paints, self.allow_lighten) {
                    Some(r) if as_good(base, &r) => {
                        t.cost += self.shares[i] * (r.de - self.recipes[i].de);
                        t.recipes[i] = r;
                        t.searched += 1;
                    }
                    _ => {
                        self.needed[t.paint] = true;
                        self.trial = None;
                    }
                }
                return;
            }
            let t = self.trial.take().expect("checked above");
            if self.best.as_ref().is_none_or(|b| t.cost < b.1) {
                self.best = Some((t.paint, t.cost, t.recipes));
            }
            return;
        }
        if let Some(p) = self.queue.pop() {
            let mut keep = self.keep.clone();
            keep[p] = false;
            let levels = (0..self.recipes.len()).filter(|&i| self.recipes[i].uses(p)).collect();
            let mixer = self.mixer.only(&keep);
            self.trial = Some(Trial { paint: p, mixer, levels, searched: 0, recipes: self.recipes.clone(), cost: 0.0 });
            return;
        }
        match self.best.take() {
            Some((p, _, recipes)) => {
                self.keep[p] = false;
                self.recipes = recipes;
                self.next_round();
            }
            None => self.done = true,
        }
    }

    /// The whole palette's recipes are found: the paints none of them uses go.
    fn start(&mut self) {
        self.started = true;
        self.recipes = self.base.iter().flatten().cloned().collect();
        for &i in &self.mixer.candidates {
            self.keep[i] = self.recipes.iter().any(|r| r.uses(i));
        }
        self.next_round();
    }

    /// Recipe paints still kept.
    fn kept_candidates(&self) -> Vec<usize> {
        self.mixer.candidates.iter().copied().filter(|&i| self.keep[i]).collect()
    }

    /// Queues the kept paints not known to be needed, the least used one first.
    fn next_round(&mut self) {
        let kept = self.kept_candidates();
        if kept.len() < 2 {
            self.done = true;
            return;
        }
        let used = |p: usize| -> f32 { (0..self.recipes.len()).filter(|&i| self.recipes[i].uses(p)).map(|i| self.shares[i]).sum() };
        let mut queue: Vec<(usize, f32)> = kept.into_iter().filter(|&p| !self.needed[p]).map(|p| (p, used(p))).collect();
        queue.sort_by(|a, b| b.1.total_cmp(&a.1));
        self.queue = queue.into_iter().map(|(p, _)| p).collect();
        self.best = None;
    }

    /// Names of the palette's paints.
    pub fn names(&self) -> &[String] {
        &self.mixer.names
    }

    /// Paints left out (palette indices).
    pub fn left_out(&self) -> Vec<usize> {
        (0..self.keep.len()).filter(|&i| !self.keep[i]).collect()
    }

    /// The colour level whose recipe changed most: (level, dE with the whole palette, dE now).
    pub fn largest_change(&self) -> Option<(usize, f32, f32)> {
        let changes = self.base.iter().zip(&self.recipes).enumerate();
        let rise = |(i, (b, r)): (usize, (&Option<Recipe>, &Recipe))| b.as_ref().map(|b| (i, b.de, r.de));
        changes.filter_map(rise).filter(|c| c.2 > c.1 + 0.05).max_by(|a, b| (a.2 - a.1).total_cmp(&(b.2 - b.1)))
    }

    /// What is being done, for the user.
    pub fn progress(&self) -> String {
        if !self.started {
            let found = self.base.iter().filter(|r| r.is_some()).count();
            return format!("Mixing the colour levels with all the paints: {found} of {}", self.targets.len());
        }
        let kept = self.kept_candidates().len();
        match &self.trial {
            Some(t) => format!("{kept} paints so far; trying without {}", self.mixer.names[t.paint]),
            None => format!("{kept} paints so far"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colour::srgb8_to_lab;
    use crate::km::{Lighten, Method, MixModel};
    use crate::palette::{Medium, Palette, default_store};

    fn palette(medium: Medium) -> Palette {
        default_store().palettes.into_iter().find(|p| p.medium == medium).unwrap()
    }

    /// Colour levels made of the palette's own paints, so the whole palette matches them.
    fn targets(m: &Mixer) -> Vec<[f32; 3]> {
        let lighten = if m.medium.uses_water() { Lighten::Water(0.5) } else { Lighten::White(2) };
        let mixes: [&[(usize, u32)]; 5] = [&[(0, 1)], &[(1, 2), (2, 1)], &[(0, 1), (3, 1)], &[(4, 1), (5, 3)], &[(2, 1), (4, 1), (6, 1)]];
        let n = m.optics.len();
        let level = |parts: &[(usize, u32)]| {
            let parts: Vec<(usize, u32)> = parts.iter().map(|&(i, k)| (i % n, k)).collect();
            srgb8_to_lab(m.mix_srgb(&parts, lighten))
        };
        mixes.iter().map(|parts| level(parts)).collect()
    }

    fn fewer(p: &Palette, method: Method) -> FewerPaints {
        let m = Mixer::new(p, MixModel::Rgb).with_method(method);
        let t = targets(&m);
        let shares = vec![1.0 / t.len() as f32; t.len()];
        let mut f = FewerPaints::new(m, t, shares, 3, true, &[]);
        f.run();
        f
    }

    /// The recipes kept are as good as the whole palette's, and they use only kept paints.
    fn check(f: &FewerPaints) {
        assert!(f.done);
        for (b, r) in f.base.iter().zip(&f.recipes) {
            assert!(as_good(b.as_ref().unwrap(), r), "{} -> {}", b.as_ref().unwrap().de, r.de);
            for i in f.left_out() {
                assert!(!r.uses(i), "a recipe uses {} that was left out", f.names()[i]);
            }
        }
    }

    /// A second copy of a paint is never needed.
    #[test]
    fn leaves_out_a_copy() {
        let mut p = palette(Medium::Watercolor);
        let mut copy = p.paints[1].clone();
        copy.name = format!("{} again", copy.name);
        p.paints.push(copy);
        let f = fewer(&p, Method::Mix);
        check(&f);
        assert!(f.left_out().contains(&(p.paints.len() - 1)));
        assert!(f.left_out().len() < p.paints.len() - 1);
    }

    #[test]
    fn glazes_and_body_paints() {
        let f = fewer(&palette(Medium::Watercolor), Method::Glaze);
        check(&f);
        let p = palette(Medium::Acrylic);
        let f = fewer(&p, Method::Mix);
        check(&f);
        // the white only lightens: it stays
        let white = p.paints.iter().position(|q| q.is_white()).unwrap();
        assert!(f.keep[white]);
    }

    /// One paint cannot be left out of nothing, and a recipe paint always stays.
    #[test]
    fn keeps_a_paint() {
        let mut p = palette(Medium::Watercolor);
        p.paints.truncate(1);
        let f = fewer(&p, Method::Mix);
        assert!(f.done && f.left_out().is_empty());
    }

    #[test]
    fn as_good_keeps_the_rating() {
        let r = |de: f32| Recipe { parts: vec![(0, 1)], lighten: Lighten::None, glazes: Vec::new(), srgb: [0; 3], de };
        assert!(as_good(&r(1.0), &r(1.0 + FEWER_DE_SLACK)));
        assert!(!as_good(&r(1.0), &r(1.1 + FEWER_DE_SLACK)));
        // excellent below 2.5: 2.4 may not become 2.6 (good)
        assert!(!as_good(&r(2.4), &r(2.6)));
        assert!(as_good(&r(5.5), &r(6.0)));
    }
}
