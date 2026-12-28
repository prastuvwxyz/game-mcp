//! Can what lies over the game be read and reached? Judged by the picture itself, once with the words and once
//! without: only so an outline, a shadow and the game behind them count as a person sees them.

use serde::Deserialize;

use crate::domain::effect::Drawn;

/// Contrast of words (WCAG 1.4.3): normal ones, and large ones.
const READABLE: [f32; 2] = [4.5, 3.0];
/// Below this nobody reads it in passing, however large.
const LOST: [f32; 2] = [3.0, 2.0];
/// Words of this many pixels are large, or a little smaller when bold.
const LARGE: f32 = 24.0;
const LARGE_BOLD: f32 = 18.7;
/// A finger device: Apple writes nothing smaller, and body text at 17.
const PHONE_SMALLEST: f32 = 11.0;
const PHONE_BODY: f32 = 14.0;
/// A computer, as shares of the height of the screen: 9 px at 800 (Steam Deck), 18 px at 1080 (Xbox guideline 101).
const DESK_SMALLEST: f32 = 9.0 / 800.0;
const DESK_BODY: f32 = 18.0 / 1080.0;
/// More of the picture than this under words and panels while playing is a lot. Measured: 8% in one shooter, 28% in one
/// strategy game (Caroux and Isbister 2016).
const MUCH: f32 = 0.3;
/// The middle of the picture, where the player looks: this share of each side.
const MIDDLE: f32 = 0.4;
const MUCH_OF_MIDDLE: f32 = 0.1;
/// So many of one kind are named.
const MOST_NAMED: usize = 4;

type Box4 = [f32; 4];

/// What the page says is there.
#[derive(Debug, Clone, Deserialize)]
pub struct Hud {
    width: f32,
    height: f32,
    finger: bool,
    over_game: bool,
    /// The page asks for the whole screen (viewport-fit=cover); without it the safe area is always 0 on a real phone,
    /// though not in this Chrome.
    #[serde(default)]
    covers: bool,
    words: Vec<Words>,
    panels: Vec<Panel>,
    controls: Vec<Control>,
    /// Takes the touch, and is no button.
    takes: Vec<String>,
    /// Two frames that cover each other.
    #[serde(default)]
    overlaps: Vec<String>,
    /// Blinks more than three times a second.
    flashes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct Words {
    name: String,
    /// Left, top, width, height.
    #[serde(rename = "box")]
    place: Box4,
    px: f32,
    bold: bool,
    /// Right on the picture, without a panel or an outline.
    bare: bool,
    emoji: bool,
    /// The name of a font that everybody has.
    plain: Option<String>,
    /// A number that changes its width when it counts.
    jitters: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct Panel {
    #[serde(rename = "box")]
    place: Box4,
    /// Dark, round and see-through.
    card: bool,
    /// Blurs the game behind it, in every frame.
    blurs: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct Control {
    name: String,
    #[serde(rename = "box")]
    place: Box4,
}

/// What a phone keeps for its camera, its round corners and its own gestures.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Insets {
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    pub left: u32,
}

impl Insets {
    /// Of a phone of this size, as an iPhone 17 has them (useyourloaf.com/blog/iphone-17-screen-sizes). Nothing for a tablet or a computer.
    pub fn of(width: u32, height: u32) -> Self {
        let (short, long) = (width.min(height), width.max(height));
        if short > 500 || long * 10 < short * 19 {
            return Self::default();
        }
        if height > width {
            Self {
                top: 62,
                bottom: 34,
                ..Self::default()
            }
        } else {
            Self {
                left: 62,
                right: 62,
                bottom: 21,
                top: 20,
            }
        }
    }

    fn any(self) -> bool {
        self != Self::default()
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Judged {
    pub saw: String,
    /// Almost surely mistakes.
    pub faults: Vec<String>,
    /// Places to look at.
    pub notes: Vec<String>,
}

/// `with` and `without` are the same moment, with and without the words. `except` holds kinds that are meant so.
pub fn judge(
    hud: &Hud,
    with: &Drawn,
    without: &Drawn,
    insets: Insets,
    except: &[String],
) -> Judged {
    let mut found = Found::new(except);
    let light = Light::of(without);
    for words in &hud.words {
        readable(words, hud, with, without, &light, &mut found);
        large_enough(words, hud, &mut found);
    }
    inside(hud, insets, &mut found);
    in_reach(hud, &mut found);
    let [all, middle] = covered(hud);
    if hud.over_game && (all > MUCH || middle > MUCH_OF_MIDDLE) {
        found.note("room", format!(
            "{:.0}% of the picture and {:.0}% of its middle lie under words and panels: while playing, keep the middle free and hide what is not needed now",
            all * 100.0, middle * 100.0
        ));
    }
    same_as_all(hud, &mut found);
    for name in &hud.takes {
        found.add(
            Weight::Note,
            "taps",
            name,
            "takes the finger away from the game and is no button: pointer-events: none".to_owned(),
        );
    }
    for pair in &hud.overlaps {
        found.add(
            Weight::Fault,
            "overlap",
            pair,
            "lie on top of each other at this screen: fewer things in one row, or smaller"
                .to_owned(),
        );
    }
    for name in &hud.flashes {
        found.add(Weight::Fault, "flash", name, "blinks more than three times a second, which can cause a seizure: blink slower, or change its form".to_owned());
    }
    if hud.words.is_empty() && hud.controls.is_empty() {
        found.note("canvas", "no words or buttons on the page: what the game draws inside its canvas cannot be checked, look at a shot".to_owned());
    }
    if hud.panels.iter().any(|it| it.blurs) && hud.over_game {
        found.note(
            "blur",
            "a panel blurs the game behind it (backdrop-filter) in every frame, slow on phones: a plain colour".to_owned(),
        );
    }
    let sizes = sizes(hud);
    Judged {
        saw: format!(
            "{} words, {} buttons, {} sizes of text; {:.0}% of the picture covered{}",
            hud.words.len(),
            hud.controls.len(),
            sizes.len(),
            all * 100.0,
            if insets.any() {
                ", with the notch of a phone"
            } else {
                ""
            }
        ),
        faults: found.told(Weight::Fault),
        notes: found.told(Weight::Note),
    }
}

/// Is it a mistake, or a place to look at?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Weight {
    Fault,
    Note,
}

/// One kind of finding, and all that have it: twenty words that are too small are one thing to repair.
struct Finding {
    weight: Weight,
    kind: &'static str,
    /// What is wrong and what to do, after the names.
    what: String,
    names: Vec<String>,
}

struct Found<'a> {
    except: &'a [String],
    all: Vec<Finding>,
}

impl<'a> Found<'a> {
    fn new(except: &'a [String]) -> Self {
        Self {
            except,
            all: Vec::new(),
        }
    }

    fn add(&mut self, weight: Weight, kind: &'static str, name: &str, what: String) {
        if self.except.iter().any(|it| it == kind) {
            return;
        }
        let names: Vec<String> = (!name.is_empty())
            .then(|| name.to_owned())
            .into_iter()
            .collect();
        let same = |it: &&mut Finding| it.weight == weight && it.kind == kind && it.what == what;
        match self.all.iter_mut().find(same) {
            Some(one) => one.names.extend(names),
            None => self.all.push(Finding {
                weight,
                kind,
                what,
                names,
            }),
        }
    }

    fn note(&mut self, kind: &'static str, what: String) {
        self.add(Weight::Note, kind, "", what);
    }

    fn told(&self, weight: Weight) -> Vec<String> {
        self.all
            .iter()
            .filter(|it| it.weight == weight)
            .map(|it| {
                let names = named(it.names.iter()).join(", ");
                let gap = if names.is_empty() { "" } else { " " };
                format!("{}: {names}{gap}{}", it.kind, it.what)
            })
            .collect()
    }
}

fn readable(
    words: &Words,
    hud: &Hud,
    with: &Drawn,
    without: &Drawn,
    light: &Light,
    found: &mut Found,
) {
    // Outside the screen: `layout` says so.
    let [x, y, w, h] = words.place;
    if x < 0.0 || y < 0.0 || x + w > hud.width || y + h > hud.height {
        return;
    }
    let size = usize::from(words.px >= LARGE || (words.bold && words.px >= LARGE_BOLD));
    let Some(seen) = contrast(words, with, without) else {
        // An emoji has its own colours and stays when words are made clear.
        if !words.emoji {
            found.add(
                Weight::Fault,
                "contrast",
                &words.name,
                "cannot be seen: the colour of what is behind it".to_owned(),
            );
        }
        return;
    };
    let needs = READABLE[size];
    let name = format!("{} ({:.1} to 1)", words.name, seen.ratio);
    if seen.ratio < LOST[size] {
        found.add(Weight::Fault, "contrast", &name, format!(
            "hard to read where it is worst, needs {needs} to 1: a panel, a dark outline, or another colour"
        ));
    } else if seen.ratio < needs {
        found.add(
            Weight::Note,
            "contrast",
            &name,
            format!("needs {needs} to 1"),
        );
    } else if words.bare && light.worst_for(seen.light) < LOST[size] {
        found.add(Weight::Note, "contrast", &words.name, "can be read here, but stands right on the game and is lost over other parts of this picture: an outline or a panel".to_owned());
    }
}

struct Seen {
    ratio: f32,
    /// How bright the letters are.
    light: f32,
}

/// The worst place along the words. `None` when nothing of them can be seen.
fn contrast(words: &Words, with: &Drawn, without: &Drawn) -> Option<Seen> {
    let scale = 1; // game-mcp opens every game with one pixel for one CSS pixel.
    let at = |i: usize| (words.place[i].max(0.0) as usize) * scale;
    let (left, top) = (at(0), at(1));
    let right = (left + at(2)).min(with.width as usize);
    let bottom = (top + at(3)).min(with.height as usize);
    let cell = (words.px * 1.2) as usize + 4;
    // A narrow rest at the end holds only the soft edge of the last letter: it goes with the one before it.
    let cells = ((right.saturating_sub(left) + cell / 2) / cell).max(1);
    (0..cells)
        .filter_map(|i| {
            let from = left + i * cell;
            let to = if i + 1 == cells { right } else { from + cell };
            letter(with, without, [from, top, to, bottom])
        })
        .min_by(|a, b| a.ratio.total_cmp(&b.ratio))
}

/// The contrast of what is written in this place to what is right beside it.
fn letter(with: &Drawn, without: &Drawn, [left, top, right, bottom]: [usize; 4]) -> Option<Seen> {
    /// Fewer pixels than this are the edge of a neighbour.
    const ENOUGH: usize = 6;
    let (w, h) = (right.saturating_sub(left), bottom.saturating_sub(top));
    let changed: Vec<u8> = (0..w * h)
        .map(|i| {
            let (a, b) = (
                pixel(with, left + i % w, top + i / w),
                pixel(without, left + i % w, top + i / w),
            );
            (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap_or(0)
        })
        .collect();
    let most = *changed.iter().max()?;
    if most < 6 {
        return None;
    }
    // Only the middle of a stroke has the colour of the letter; its edge is mixed.
    let core: Vec<usize> = (0..w * h)
        .filter(|&i| u32::from(changed[i]) * 10 >= u32::from(most) * 8)
        .collect();
    let mut beside = vec![false; w * h];
    for &i in &core {
        let (x, y) = (i % w, i / w);
        for by in y.saturating_sub(2)..(y + 3).min(h) {
            for bx in x.saturating_sub(2)..(x + 3).min(w) {
                beside[by * w + bx] |= u32::from(changed[by * w + bx]) * 10 < u32::from(most);
            }
        }
    }
    let ground: Vec<usize> = (0..w * h).filter(|&i| beside[i]).collect();
    if core.len() < ENOUGH || ground.len() < ENOUGH {
        return None;
    }
    let middle = |all: &[usize]| {
        let mut light: Vec<f32> = all
            .iter()
            .map(|&i| luminance(pixel(with, left + i % w, top + i / w)))
            .collect();
        light.sort_by(f32::total_cmp);
        light[light.len() / 2]
    };
    let light = middle(&core);
    Some(Seen {
        ratio: ratio(light, middle(&ground)),
        light,
    })
}

fn pixel(picture: &Drawn, x: usize, y: usize) -> [u8; 3] {
    let at = (y * picture.width as usize + x) * 4;
    [
        picture.pixels[at],
        picture.pixels[at + 1],
        picture.pixels[at + 2],
    ]
}

/// Relative luminance, as WCAG has it.
pub(super) fn luminance(colour: [u8; 3]) -> f32 {
    let [r, g, b] = colour.map(|c| {
        let c = f32::from(c) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

pub(super) fn ratio(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// How dark and how bright the picture is, without what covers only a little of it.
struct Light {
    dark: f32,
    bright: f32,
}

impl Light {
    fn of(picture: &Drawn) -> Self {
        let mut all: Vec<f32> = picture
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .step_by(37)
            .map(|p| luminance([p[0], p[1], p[2]]))
            .collect();
        all.sort_by(f32::total_cmp);
        let at = |share: f32| {
            all.get((all.len() as f32 * share) as usize)
                .copied()
                .unwrap_or_default()
        };
        Self {
            dark: at(0.08),
            bright: at(0.92),
        }
    }

    fn worst_for(&self, light: f32) -> f32 {
        if (self.dark..=self.bright).contains(&light) {
            return 1.0;
        }
        ratio(light, self.dark).min(ratio(light, self.bright))
    }
}

fn large_enough(words: &Words, hud: &Hud, found: &mut Found) {
    let (smallest, body) = if hud.finger {
        (PHONE_SMALLEST, PHONE_BODY)
    } else {
        (DESK_SMALLEST * hud.height, DESK_BODY * hud.height)
    };
    let name = format!("{} ({:.0} px)", words.name, words.px);
    if words.px < smallest - 0.1 {
        let what = format!(
            "too small: at least {:.0} px at this screen",
            smallest.ceil()
        );
        found.add(Weight::Fault, "size", &name, what);
    } else if words.px < body - 0.5 {
        let what = format!("{:.0} px reads well at this screen", body.ceil());
        found.add(Weight::Note, "size", &name, what);
    }
}

/// On a phone held sideways both thumbs lie at the sides; the middle belongs to nobody.
fn in_reach(hud: &Hud, found: &mut Found) {
    /// So many buttons are a menu, where one stops playing.
    const MENU: usize = 9;
    if !hud.finger || !hud.over_game || hud.width < hud.height * 1.5 || hud.controls.len() > MENU {
        return;
    }
    for it in &hud.controls {
        let [x, y, w, h] = it.place;
        let (across, down) = ((x + w / 2.0) / hud.width, (y + h / 2.0) / hud.height);
        if (0.36..0.64).contains(&across) && down > 0.25 {
            found.add(
                Weight::Note,
                "reach",
                &it.name,
                "in the middle, away from both thumbs: to a lower corner when it is used while playing".to_owned(),
            );
        }
    }
}

/// Under the camera, or where a swipe goes home.
fn inside(hud: &Hud, insets: Insets, found: &mut Found) {
    if !insets.any() {
        return;
    }
    if !hud.covers {
        found.note("notch", "the page does not ask for the whole screen of a phone: <meta name=viewport content=\"width=device-width, viewport-fit=cover\">; without it env(safe-area-inset-top) is 0 on a real one".to_owned());
    }
    let [top, right, bottom, left] =
        [insets.top, insets.right, insets.bottom, insets.left].map(|it| it as f32);
    let things = hud
        .words
        .iter()
        .map(|it| (&it.name, it.place))
        .chain(hud.controls.iter().map(|it| (&it.name, it.place)));
    for (name, [x, y, w, h]) in things {
        let sides = [
            (y + 1.0 < top, "top"),
            (x + 1.0 < left, "left"),
            (x + w - 1.0 > hud.width - right, "right"),
            (y + h - 1.0 > hud.height - bottom, "bottom"),
        ];
        if let Some((_, side)) = sides.into_iter().find(|(is, _)| *is) {
            found.add(Weight::Fault, "notch", &format!("{name} at the {side}"), "under the camera, a round corner or the home bar of a phone: viewport-fit=cover, and env(safe-area-inset-top) and its sisters as padding".to_owned());
        }
    }
}

/// How much of the picture lies under the HUD, and how much of its middle.
fn covered(hud: &Hud) -> [f32; 2] {
    const COLUMNS: usize = 64;
    const ROWS: usize = 36;
    let boxes: Vec<Box4> = hud
        .words
        .iter()
        .map(|it| it.place)
        .chain(hud.panels.iter().map(|it| it.place))
        .chain(hud.controls.iter().map(|it| it.place))
        .collect();
    let edge = (1.0 - MIDDLE) / 2.0;
    let (mut all, mut middle, mut cells_of_middle) = (0, 0, 0);
    for i in 0..COLUMNS * ROWS {
        let u = ((i % COLUMNS) as f32 + 0.5) / COLUMNS as f32;
        let v = ((i / COLUMNS) as f32 + 0.5) / ROWS as f32;
        let (x, y) = (u * hud.width, v * hud.height);
        let under = boxes
            .iter()
            .any(|[l, t, w, h]| x >= *l && x < l + w && y >= *t && y < t + h);
        let central = [u, v].iter().all(|it| (edge..1.0 - edge).contains(it));
        all += usize::from(under);
        middle += usize::from(under && central);
        cells_of_middle += usize::from(central);
    }
    [
        all as f32 / (COLUMNS * ROWS) as f32,
        middle as f32 / cells_of_middle as f32,
    ]
}

fn sizes(hud: &Hud) -> Vec<u32> {
    let mut sizes: Vec<u32> = hud.words.iter().map(|it| it.px.round() as u32).collect();
    sizes.sort_unstable();
    sizes.dedup();
    sizes
}

/// The habits by which a player knows that nobody designed it.
fn same_as_all(hud: &Hud, found: &mut Found) {
    let names = |wanted: fn(&&Words) -> bool| {
        named(hud.words.iter().filter(wanted).map(|it| &it.name)).join(", ")
    };
    let emoji = names(|it| it.emoji);
    if !emoji.is_empty() {
        found.note("emoji", format!("an emoji looks different on every phone, and like a chat: draw an icon in the style of the game ({emoji})"));
    }
    if let Some(font) = hud.words.iter().find_map(|it| it.plain.as_ref())
        && hud.over_game
    {
        found.note("font", format!("the words are in {font}, as on any page: one font with character for names and numbers, a plain one for long text"));
    }
    let cards = hud.panels.iter().filter(|it| it.card).count();
    if cards >= 3 && hud.over_game {
        found.note("cards", format!("{cards} dark, see-through cards with round corners: the look of every first draft. A pill that is only as large as its number, or a frame from this game's world (guide: hudlook)"));
    }
    if hud.words.len() >= 5 && sizes(hud).len() == 1 {
        found.note("rank", "all words have one size, so nothing is more important: the number that decides the next second is the largest".to_owned());
    }
    let jitters = names(|it| it.jitters);
    if !jitters.is_empty() {
        found.note("digits", format!("a number that counts will tremble, its digits differ in width: font-variant-numeric: tabular-nums ({jitters})"));
    }
}

fn named<'a>(all: impl Iterator<Item = &'a String>) -> Vec<String> {
    let mut all: Vec<String> = all.cloned().collect();
    all.dedup();
    let more = all.len().saturating_sub(MOST_NAMED);
    all.truncate(MOST_NAMED);
    if more > 0 {
        all.push(format!("and {more} more"));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (u32, u32) = (60, 30);

    fn plain(colour: [u8; 3]) -> Drawn {
        let [r, g, b] = colour;
        Drawn {
            width: SIZE.0,
            height: SIZE.1,
            pixels: [r, g, b, 255].repeat((SIZE.0 * SIZE.1) as usize),
        }
    }

    /// Two strokes of four pixels, as of a large letter.
    fn with_letters(ground: &Drawn, colour: [u8; 3]) -> Drawn {
        let mut picture = Drawn {
            width: ground.width,
            height: ground.height,
            pixels: ground.pixels.clone(),
        };
        for (x, y) in (0..SIZE.0).flat_map(|x| (6..24).map(move |y| (x, y))) {
            if [10, 34].iter().any(|from| (*from..from + 4).contains(&x)) {
                let at = ((y * SIZE.0 + x) * 4) as usize;
                picture.pixels[at..at + 3].copy_from_slice(&colour);
            }
        }
        picture
    }

    fn words(bare: bool) -> Words {
        Words {
            name: "p \"10\"".to_owned(),
            place: [4.0, 2.0, 50.0, 26.0],
            px: 20.0,
            bold: false,
            bare,
            emoji: false,
            plain: None,
            jitters: false,
        }
    }

    fn hud(words: Vec<Words>) -> Hud {
        Hud {
            width: 390.0,
            height: 844.0,
            finger: true,
            over_game: true,
            covers: true,
            words,
            panels: vec![],
            controls: vec![],
            takes: vec![],
            overlaps: vec![],
            flashes: vec![],
        }
    }

    fn judged(ground: &Drawn, colour: [u8; 3], bare: bool) -> Judged {
        let hud = hud(vec![words(bare)]);
        judge(
            &hud,
            &with_letters(ground, colour),
            ground,
            Insets::default(),
            &[],
        )
    }

    #[test]
    fn contrast_is_what_the_picture_shows() {
        assert!((ratio(luminance([255; 3]), luminance([0; 3])) - 21.0).abs() < 0.01);
        let grass = plain([90, 160, 60]);
        assert_eq!(judged(&grass, [0, 0, 0], false).faults, [""; 0]);
        let pale = judged(&grass, [150, 200, 120], false);
        assert!(pale.faults[0].contains("hard to read"), "{pale:?}");
        let gone = judged(&grass, [90, 160, 60], false);
        assert!(gone.faults[0].contains("cannot be seen"), "{gone:?}");
    }

    #[test]
    fn the_soft_edge_of_the_last_letter_is_no_letter() {
        let ground = plain([20, 30, 40]);
        let mut drawn = with_letters(&ground, [255; 3]);
        for (x, y) in [38, 39].iter().flat_map(|x| (6..24).map(move |y| (x, y))) {
            let at = ((y * SIZE.0 + x) * 4) as usize;
            drawn.pixels[at..at + 3].copy_from_slice(&[60, 70, 80]);
        }
        let mut line = words(false);
        line.place = [10.0, 2.0, 31.0, 26.0];
        let seen = contrast(&line, &drawn, &ground).unwrap();
        assert!(seen.ratio > 10.0, "{}", seen.ratio);
    }

    #[test]
    fn words_right_on_the_game_must_hold_everywhere() {
        // Dark on the left, where the words are; bright on the right.
        let mut ground = plain([20, 30, 40]);
        for (i, pixel) in ground.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            if i % SIZE.0 as usize > 54 {
                *pixel = [250, 250, 240, 255];
            }
        }
        let bare = judged(&ground, [255; 3], true);
        assert_eq!(bare.faults, [""; 0]);
        assert!(bare.notes[0].contains("right on the game"), "{bare:?}");
        assert_eq!(judged(&ground, [255; 3], false).notes, [""; 0]);
    }

    #[test]
    fn a_phone_keeps_places_for_itself() {
        assert_eq!(Insets::of(390, 844).top, 62);
        assert_eq!(Insets::of(844, 390).left, 62);
        for none in [(1280, 720), (768, 1024), (390, 600)] {
            assert_eq!(Insets::of(none.0, none.1), Insets::default(), "{none:?}");
        }
        let ground = plain([0; 3]);
        let picture = with_letters(&ground, [255; 3]);
        let told = |except: &[String]| {
            let hud = hud(vec![words(false)]);
            judge(&hud, &picture, &ground, Insets::of(390, 844), except).faults
        };
        assert!(told(&[])[0].starts_with("notch: "));
        assert_eq!(told(&["notch".to_owned()]), [""; 0]);
    }

    #[test]
    fn one_kind_is_told_once_with_all_its_names() {
        let small = |name: &str| Words {
            name: name.to_owned(),
            px: 9.0,
            jitters: true,
            ..words(false)
        };
        let hud = hud(["a", "b", "c", "d", "e", "f"].map(small).to_vec());
        let ground = plain([0; 3]);
        let picture = with_letters(&ground, [255; 3]);
        let told = judge(&hud, &picture, &ground, Insets::default(), &[]);
        assert_eq!(told.faults.len(), 1, "{told:?}");
        assert!(told.faults[0].starts_with("size: a (9 px), b (9 px)"));
        assert!(told.faults[0].contains("and 2 more too small"), "{told:?}");
        let digits: Vec<_> = told
            .notes
            .iter()
            .filter(|it| it.starts_with("digits: "))
            .collect();
        assert_eq!(digits.len(), 1, "{told:?}");
    }

    #[test]
    fn a_thumb_reaches_the_sides_only() {
        let mut hud = hud(vec![]);
        (hud.width, hud.height) = (844.0, 390.0);
        let button = |name: &str, x| Control {
            name: name.to_owned(),
            place: [x, 300.0, 70.0, 70.0],
        };
        hud.controls = vec![button("hit", 380.0), button("jump", 700.0)];
        let ground = plain([0; 3]);
        let notes = judge(&hud, &ground, &ground, Insets::default(), &[]).notes;
        let told: Vec<_> = notes
            .iter()
            .filter(|it| it.starts_with("reach: "))
            .collect();
        assert_eq!(told.len(), 1, "{notes:?}");
        assert!(told[0].starts_with("reach: hit in the middle"));
    }

    #[test]
    fn the_middle_stays_free() {
        let panel = |place| Panel {
            place,
            card: true,
            blurs: false,
        };
        let mut hud = hud(vec![]);
        hud.panels = vec![panel([0.0, 0.0, 390.0, 60.0])];
        assert!(covered(&hud)[0] < 0.1 && covered(&hud)[1] < 0.01);
        hud.panels = vec![panel([100.0, 300.0, 200.0, 200.0]); 3];
        assert!(covered(&hud)[1] > 0.3);
        let ground = plain([0; 3]);
        let notes = judge(&hud, &ground, &ground, Insets::default(), &[]).notes;
        assert!(notes.iter().any(|it| it.starts_with("room: ")), "{notes:?}");
        assert!(
            notes.iter().any(|it| it.starts_with("cards: ")),
            "{notes:?}"
        );
    }
}
