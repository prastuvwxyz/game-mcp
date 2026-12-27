//! The look of a HUD: frames, bars and icons, from a thing of the game's world and a way of drawing.
//!
//! Two families. Soft: no frames at all, as in the games most people have on their phone (looked at on 2026-12-27);
//! each icon has the colour of what it shows. Framed: a wooden sign, a ticket, a torn page, drawn in a style of the
//! figures, for a game whose world asks for it.

use std::{collections::BTreeMap, fmt::Write};

use anyhow::{Context, Result, ensure};
use clap::ValueEnum;

use super::{
    judge::{luminance, ratio},
    shape::{Form, Paint, Shape, Spot, holds, short},
};
use crate::domain::{
    figure::Style,
    random::{Dice, mix},
};

const ICONS: &str = include_str!("icons.txt");
const SOFT: &str = include_str!("soft.css");
const GLASS: &str = include_str!("glass.css");
/// Side of the picture of a frame, and how much of it is a corner.
const SIDE: f32 = 96.0;
const CORNER: f32 = 32.0;
/// Room for the shadow and the line.
const EDGE: f32 = 5.0;

/// What things lie on. The first four are soft: no frame, only a round ground in a mood.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum Thing {
    /// Soft: dark and see-through, for fights and wide worlds.
    Glass,
    /// Soft: warm and light, for farms, shops, puzzles.
    Cream,
    /// Soft: white and blue, for sport and races.
    Clear,
    /// Soft: deep violet with yellow, for parties and quick games.
    Candy,
    /// Metal with cut corners and rivets.
    Plate,
    /// A board with nails.
    Wood,
    /// A page torn out of a book.
    Page,
    /// With a bite out of each corner.
    Ticket,
    /// Sewn on, with stitches.
    Cloth,
    /// Chipped at the edges.
    Stone,
    /// Only corners, as in a viewfinder.
    Viewfinder,
    /// A strip of label tape, cut askew.
    Tape,
    /// A playing card with a double line.
    Card,
    /// A flag with split ends.
    Banner,
    /// Paper rolled up at both ends.
    Scroll,
    /// A cloud of speech.
    Bubble,
    /// A tile of a board game, corners in steps.
    Tile,
    /// One stroke of a wide brush.
    Brush,
    /// A road sign.
    Sign,
    /// A blackboard in a frame.
    Blackboard,
}

impl Thing {
    pub fn is_soft(self) -> bool {
        matches!(self, Self::Glass | Self::Cream | Self::Clear | Self::Candy)
    }
}

pub type Colour = [u8; 3];

/// The colours of a skin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Under the words.
    pub paper: Colour,
    /// Words.
    pub ink: Colour,
    /// What can be pressed, and the most important bar.
    pub accent: Colour,
    pub second: Colour,
}

/// How a style draws.
#[derive(Debug, Clone, Copy)]
struct Hand {
    /// Of the line around things; 0 for none.
    line: f32,
    /// How far a line drawn by hand strays.
    stray: f32,
    /// Light edge above, dark edge below.
    bevel: f32,
    shadow: Spot,
    /// Side of one pixel in the picture of a frame, or 0. Icons have a third of it.
    pixel: f32,
    hatch: bool,
}

fn hand(style: Style) -> Hand {
    let plain = Hand {
        line: 2.5,
        stray: 0.0,
        bevel: 0.0,
        shadow: [0.0; 2],
        pixel: 0.0,
        hatch: false,
    };
    match style {
        Style::Realistic => Hand {
            line: 1.0,
            bevel: 2.0,
            shadow: [1.0, 3.0],
            ..plain
        },
        Style::SemiRealistic => Hand {
            line: 2.0,
            bevel: 2.5,
            shadow: [0.0, 3.0],
            ..plain
        },
        Style::Stylized => Hand {
            line: 3.0,
            bevel: 4.0,
            shadow: [0.0, 4.0],
            ..plain
        },
        Style::Chibi => Hand {
            line: 4.0,
            bevel: 4.0,
            ..plain
        },
        Style::Anime => Hand {
            line: 1.8,
            bevel: 1.5,
            ..plain
        },
        Style::Comic => Hand {
            line: 4.0,
            stray: 0.7,
            shadow: [4.0, 4.0],
            hatch: true,
            ..plain
        },
        Style::Cartoon => Hand { line: 5.0, ..plain },
        Style::Painted => Hand {
            line: 0.0,
            stray: 1.6,
            bevel: 5.0,
            ..plain
        },
        Style::EightBit => Hand {
            line: 8.0,
            pixel: 8.0,
            ..plain
        },
        Style::SixteenBit => Hand {
            line: 4.0,
            bevel: 4.0,
            pixel: 4.0,
            ..plain
        },
        Style::Pixel => Hand {
            line: 2.7,
            bevel: 2.7,
            shadow: [0.0, 2.7],
            pixel: 32.0 / 12.0,
            ..plain
        },
        Style::OneBit => Hand {
            line: 4.0,
            pixel: 4.0,
            ..plain
        },
        Style::Flat => Hand { line: 0.0, ..plain },
        Style::LowPoly => Hand {
            line: 0.0,
            bevel: 6.0,
            ..plain
        },
        Style::Clay => Hand {
            line: 0.0,
            stray: 1.0,
            bevel: 6.0,
            shadow: [1.0, 4.0],
            ..plain
        },
        Style::Paper => Hand {
            line: 0.0,
            stray: 0.6,
            shadow: [2.0, 3.5],
            ..plain
        },
        Style::Ink => Hand {
            line: 3.0,
            stray: 2.0,
            ..plain
        },
        Style::Silhouette => Hand { line: 1.4, ..plain },
    }
}

pub struct Skin {
    pub style: Style,
    pub thing: Thing,
    pub palette: Palette,
    seed: u64,
}

impl Skin {
    pub fn new(style: Style, thing: Thing, colours: &[String], seed: u64) -> Result<Self> {
        let mut palette = colours_of(thing);
        let given: Vec<Colour> = colours
            .iter()
            .map(|it| colour(it).with_context(|| format!("{it} is no colour such as #ffb020")))
            .collect::<Result<_>>()?;
        ensure!(given.len() <= 4, "colours are paper, ink, accent, second");
        let mut places = [
            &mut palette.paper,
            &mut palette.ink,
            &mut palette.accent,
            &mut palette.second,
        ];
        for (place, colour) in places.iter_mut().zip(given) {
            **place = colour;
        }
        let palette = match style {
            Style::OneBit => two_colours(palette),
            Style::Silhouette => Palette {
                paper: [12, 13, 18],
                ink: [244, 240, 228],
                ..palette
            },
            _ => palette,
        };
        let palette = if colours.is_empty() {
            apart(palette)
        } else {
            palette
        };
        Ok(Self {
            style,
            thing,
            palette,
            seed,
        })
    }

    /// What cannot be read in these colours.
    pub fn findings(&self) -> Vec<String> {
        let Palette {
            paper, ink, accent, ..
        } = self.palette;
        let pair = |name: &str, a: Colour, b: Colour, needs: f32| {
            let has = ratio(luminance(a), luminance(b));
            (has < needs).then(|| {
                format!("{name}: {has:.1} to 1, and needs {needs}: choose --colours farther apart")
            })
        };
        [
            pair("words on a frame", paper, ink, 4.5),
            pair("a bar or button on a frame", paper, accent, 3.0),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// All pictures by name, each an SVG: `frame`, `button`, `bar`, and the icons.
    pub fn pictures(&self, icons: &[&str], keys: &[&str]) -> Result<BTreeMap<String, String>> {
        let Palette { paper, accent, .. } = self.palette;
        let mut all = BTreeMap::from([
            ("frame".to_owned(), self.frame(paper, 1)),
            ("button".to_owned(), self.frame(accent, 2)),
        ]);
        if self.thing.is_soft() {
            all.clear();
            for name in icons {
                all.insert(
                    format!("icon-{name}"),
                    if self.thing == Thing::Glass {
                        flat_icon(name, tint(name))?
                    } else {
                        soft_icon(name, tint(name))?
                    },
                );
            }
            for name in keys {
                all.insert(format!("key-{name}"), glyph(name)?);
            }
            return Ok(all);
        }
        // A loop, not a map: a name may be unknown.
        let own = if self.style == Style::Silhouette {
            self.palette.ink
        } else {
            accent
        };
        for name in icons {
            all.insert(format!("icon-{name}"), self.icon(name, own)?);
        }
        for name in keys {
            all.insert(format!("key-{name}"), self.icon(name, self.on_accent())?);
        }
        Ok(all)
    }

    /// Words on the accent: whichever of these can be read there.
    fn on_accent(&self) -> Colour {
        let Palette {
            paper, ink, accent, ..
        } = self.palette;
        [paper, ink, [16, 14, 18], [255; 3]]
            .into_iter()
            .find(|it| ratio(luminance(*it), luminance(accent)) >= 4.5)
            .unwrap_or([16, 14, 18])
    }

    fn frame(&self, ground: Colour, part: u64) -> String {
        let hand = hand(self.style);
        let mut dice = Dice::new(self.seed, part);
        let mut body = body(self.thing, &mut dice);
        if hand.pixel == 0.0 && hand.stray > 0.0 {
            body = strayed(&body, hand.stray, mix(self.seed ^ part));
        }
        let mut shapes = vec![Shape::area(body.clone(), Paint::Main)];
        // In two colours a grain is as strong as the words on it.
        let is_kept = |it: &Shape| self.style != Style::OneBit || it.paint != Paint::Dark;
        shapes.extend(marks(self.thing).into_iter().filter(is_kept));
        if hand.hatch {
            shapes.extend((0..5).map(|i| {
                let i = i as f32 * 4.0;
                Shape::stroke(vec![[88.0 - i, 91.0], [91.0, 88.0 - i]], 1.2, Paint::Dark)
            }));
        }
        let colours = self.colours(ground);
        if hand.pixel > 0.0 {
            return pixels(&shapes, SIDE, hand.pixel, &colours, true, hand.bevel > 0.0);
        }
        let mut svg = open(SIDE);
        if self.thing == Thing::Viewfinder {
            // Glass: the game stays visible behind it, only the corners are drawn.
            let _ = write!(
                svg,
                "<g opacity='.72'>{}</g>",
                shapes[0].svg(&colours.main, 0.0)
            );
            for mark in &shapes[1..] {
                svg += &mark.svg(&hex(self.palette.ink), 0.0);
            }
            svg += "</svg>";
            return svg;
        }
        let line = &colours.line;
        if hand.shadow != [0.0; 2] {
            let [x, y] = hand.shadow;
            let shade = if self.style == Style::Comic {
                line.clone()
            } else {
                "rgba(0,0,0,.4)".to_owned()
            };
            let _ = write!(
                svg,
                "<g transform='translate({} {})'>{}</g>",
                short(x),
                short(y),
                shapes[0].svg(&shade, hand.line / 2.0)
            );
        }
        if hand.line > 0.0 {
            svg += &shapes[0].svg(line, hand.line / 2.0);
        }
        let _ = write!(
            svg,
            "<clipPath id='b'>{}</clipPath><g clip-path='url(#b)'>",
            shapes[0].svg("#000", 0.0)
        );
        svg += &shapes[0].svg(&colours.main, 0.0);
        if hand.bevel > 0.0 {
            svg += &bevel(&body, hand.bevel, self.style == Style::LowPoly);
        }
        for mark in &shapes[1..] {
            svg += &mark.svg(colours.of(mark.paint), 0.0);
        }
        svg += "</g></svg>";
        svg
    }

    fn icon(&self, name: &str, main: Colour) -> Result<String> {
        let shapes = icon(name)?;
        let hand = hand(self.style);
        let mut colours = self.colours(main);
        if main == self.on_accent() {
            // On a button: its line and its second colour are the button's.
            colours.line = hex(self.palette.accent);
            colours.second = hex(mixed(main, self.palette.accent, 0.45));
        }
        if matches!(self.style, Style::Silhouette | Style::OneBit) {
            // Two colours: what is cut out shows the other one.
            colours.line = hex(self.palette.paper);
        }
        if hand.pixel > 0.0 {
            let across = if self.style == Style::EightBit {
                12.0
            } else if self.style == Style::Pixel {
                24.0
            } else {
                16.0
            };
            return Ok(pixels(&shapes, 24.0, 24.0 / across, &colours, false, false));
        }
        let shapes: Vec<Shape> = if hand.stray > 0.0 {
            let number = name.bytes().fold(self.seed, |n, b| mix(n ^ u64::from(b)));
            shapes
                .iter()
                .enumerate()
                .map(|(i, it)| match &it.form {
                    Form::Area(points) => Shape::area(
                        strayed(points, hand.stray * 0.35, number ^ i as u64),
                        it.paint,
                    ),
                    Form::Stroke(..) => it.clone(),
                })
                .collect()
        } else {
            shapes
        };
        let mut svg = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='-2 -2 28 28'>".to_owned();
        let is_cut = |it: &&Shape| it.paint == Paint::Cut;
        let line = (hand.line * 0.42).min(1.7);
        if line > 0.0 {
            for shape in shapes.iter().filter(|it| !is_cut(it)) {
                svg += &shape.svg(&colours.line, line);
            }
        }
        if shapes.iter().any(|it| it.paint == Paint::Cut) {
            // In their order: the hands of a clock lie on what was cut out of it.
            let mask: String = shapes
                .iter()
                .map(|it| {
                    it.svg(
                        if it.paint == Paint::Cut {
                            "#000"
                        } else {
                            "#fff"
                        },
                        0.0,
                    )
                })
                .collect();
            let _ = write!(svg, "<mask id='m'>{mask}</mask><g mask='url(#m)'>");
        } else {
            svg += "<g>";
        }
        for shape in shapes.iter().filter(|it| !is_cut(it)) {
            svg += &shape.svg(colours.of(shape.paint), 0.0);
        }
        svg += "</g></svg>";
        Ok(svg)
    }

    fn colours(&self, main: Colour) -> Colours {
        let Palette {
            paper, ink, second, ..
        } = self.palette;
        let dark_paper = luminance(paper) < luminance(ink);
        let line = match self.style {
            Style::Silhouette => ink,
            Style::OneBit => ink,
            // The dark one of the two, darker still: a line holds a thing together on any ground.
            _ => mixed(if dark_paper { paper } else { ink }, [8, 6, 10], 0.75),
        };
        Colours {
            main: hex(main),
            second: hex(if self.style == Style::OneBit {
                paper
            } else {
                second
            }),
            light: hex(mixed(main, [255; 3], 0.35)),
            dark: hex(if self.style == Style::OneBit {
                ink
            } else {
                mixed(main, [0; 3], 0.35)
            }),
            line: hex(line),
        }
    }

    /// One file for a page: the colours, the frames and the icons as variables, used by `kit/web/hud.js`.
    pub fn css(&self, pictures: &BTreeMap<String, String>) -> String {
        let Palette {
            paper,
            ink,
            accent,
            second,
        } = self.palette;
        let hand = hand(self.style);
        let on = self.on_accent();
        // What runs over a button while it waits is the opposite of its words, so they stay readable.
        let shade = if luminance(on) < luminance(accent) {
            [255; 3]
        } else {
            [0; 3]
        };
        let wide = if hand.pixel > 0.0 {
            (CORNER / hand.pixel
                * if hand.pixel >= 8.0 {
                    4.0
                } else if hand.pixel >= 4.0 {
                    3.0
                } else {
                    2.0
                })
            .round()
        } else {
            22.0
        };
        let mut css = format!(
            ":where(:root) {{\n  --paper: {}; --ink: {}; --accent: {}; --on-accent: {}; --shade: {}; --second: {}; --line: {};\n  --edge: {}px; --corner: {CORNER}; --font: {};\n",
            hex(paper),
            hex(ink),
            hex(accent),
            hex(on),
            hex(shade),
            hex(second),
            self.colours(paper).line,
            short(wide),
            font(self.style, self.thing)
        );
        if self.thing.is_soft() {
            let solid = if self.thing == Thing::Glass { 62 } else { 94 };
            let _ = writeln!(css, "  --solid: {solid}%;");
        }
        for (name, svg) in pictures {
            let _ = writeln!(
                css,
                "  --{name}: url(\"data:image/svg+xml,{}\");",
                escaped(svg)
            );
        }
        css += "}\n";
        if self.thing.is_soft() {
            for name in icon_names() {
                let _ = writeln!(css, "[data-icon={name}] {{ --tint: {}; }}", hex(tint(name)));
            }
            css += SOFT;
            if self.thing == Thing::Glass {
                css += GLASS;
            }
            return css;
        }
        if hand.pixel > 0.0 {
            css += ".hud, .menu { image-rendering: pixelated; -webkit-font-smoothing: none; }\n";
        }
        css
    }
}

/// The colour a thing has in most games, so that it is known before it is read.
fn tint(icon: &str) -> Colour {
    match icon {
        "pin" | "heart" | "target" | "horns" | "flag" => [255, 84, 104],
        "coin" | "star" | "crown" | "trophy" | "key" | "chest" | "bolt" => [255, 190, 38],
        "boot" | "hourglass" | "flame" | "bomb" | "horn" | "hammer" | "bullet" | "burst"
        | "food" => [255, 132, 46],
        "clock" | "eye" | "drop" | "snow" | "shield" | "signal" | "person" | "people" => {
            [58, 160, 255]
        }
        "gem" | "potion" | "spark" | "note" | "magnet" | "skull" => [176, 104, 255],
        "leaf" | "wind" | "battery" | "check" | "play" | "plus" => [66, 201, 112],
        _ => [150, 170, 205],
    }
}

/// Which part of an icon is taken away, as a mask.
fn mask(shapes: &[Shape], grow: f32) -> String {
    shapes.iter().fold(String::new(), |all, it| {
        let cut = it.paint == Paint::Cut;
        all + &it.svg(
            if cut { "#000" } else { "#fff" },
            if cut { 0.0 } else { grow },
        )
    })
}

/// Round, with light from above and an edge of its own colour, so it stands on any ground.
fn soft_icon(name: &str, main: Colour) -> Result<String> {
    let shapes = icon(name)?;
    let solid: Vec<&Shape> = shapes.iter().filter(|it| it.paint != Paint::Cut).collect();
    let edge = hex(mixed(main, [24, 16, 48], 0.62));
    let around: String = solid.iter().map(|it| it.svg(&edge, 2.0)).collect();
    let inside: String = solid
        .iter()
        .map(|it| {
            let ground = if it.paint == Paint::Second {
                "url(#s)"
            } else {
                "url(#g)"
            };
            it.svg(ground, if it.paint == Paint::Second { 0.0 } else { 0.7 })
        })
        .collect();
    let ramp = |id: &str, from: Colour, to: Colour| {
        format!(
            "<linearGradient id='{id}' gradientUnits='userSpaceOnUse' x1='0' y1='2' x2='0' y2='22'><stop stop-color='{}'/><stop offset='1' stop-color='{}'/></linearGradient>",
            hex(from),
            hex(to)
        )
    };
    Ok(format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='-2.5 -2.5 29 29'>{}{}<mask id='m'>{}</mask>{around}<g mask='url(#m)'>{inside}<ellipse cx='10' cy='4' rx='13' ry='6.5' fill='#fff' opacity='.26'/></g></svg>",
        ramp(
            "g",
            mixed(main, [255; 3], 0.22),
            mixed(main, [120, 20, 60], 0.14)
        ),
        ramp(
            "s",
            mixed(main, [255; 3], 0.72),
            mixed(main, [255; 3], 0.45)
        ),
        mask(&shapes, 0.7)
    ))
}

/// White, for a round button.
fn glyph(name: &str) -> Result<String> {
    drawn_flat(name, "#fff", "#b9c3d8")
}

/// One colour with a lighter one, no line.
fn flat_icon(name: &str, main: Colour) -> Result<String> {
    let light = mixed(main, [255; 3], 0.25);
    drawn_flat(name, &hex(light), &hex(mixed(main, [255; 3], 0.75)))
}

fn drawn_flat(name: &str, main: &str, other: &str) -> Result<String> {
    let shapes = icon(name)?;
    let body: String = shapes
        .iter()
        .filter(|it| it.paint != Paint::Cut)
        .map(|it| {
            let second = it.paint == Paint::Second;
            it.svg(
                if second { other } else { main },
                if second { 0.0 } else { 0.5 },
            )
        })
        .collect();
    Ok(format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='-1 -1 26 26'><mask id='m'>{}</mask><g mask='url(#m)'>{body}</g></svg>",
        mask(&shapes, 0.5)
    ))
}

struct Colours {
    main: String,
    second: String,
    light: String,
    dark: String,
    line: String,
}

impl Colours {
    fn of(&self, paint: Paint) -> &str {
        match paint {
            Paint::Main | Paint::Cut => &self.main,
            Paint::Second => &self.second,
            Paint::Light => &self.light,
            Paint::Dark => &self.dark,
            Paint::Line => &self.line,
        }
    }
}

fn open(side: f32) -> String {
    let side = short(side);
    format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{side}' height='{side}' viewBox='0 0 {side} {side}'>"
    )
}

pub fn icon(name: &str) -> Result<Vec<Shape>> {
    let line = ICONS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .find_map(|line| line.split_once(" | ").filter(|(it, _)| *it == name))
        .with_context(|| format!("no icon {name}; there are {}", icon_names().join(", ")))?;
    line.1.split(';').map(Shape::parse).collect()
}

pub fn icon_names() -> Vec<&'static str> {
    ICONS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| Some(line.split_once(" | ")?.0))
        .collect()
}

/// The outline of a thing. Its corners lie in the corners of the picture; between them one piece repeats, so it must
/// end where it began.
fn body(thing: Thing, dice: &mut Dice) -> Vec<Spot> {
    let (a, z) = (EDGE, SIDE - EDGE);
    let corner = |cut: f32| {
        vec![
            [a + cut, a],
            [z - cut, a],
            [z, a + cut],
            [z, z - cut],
            [z - cut, z],
            [a + cut, z],
            [a, z - cut],
            [a, a + cut],
        ]
    };
    match thing {
        // Drawn by soft.css.
        Thing::Glass | Thing::Cream | Thing::Clear | Thing::Candy => rounded(a, z, 25.0),
        Thing::Plate => corner(11.0),
        Thing::Card => rounded(a, z, 7.0),
        Thing::Sign | Thing::Cloth => rounded(a, z, 14.0),
        Thing::Blackboard | Thing::Viewfinder => corner(1.0),
        Thing::Tile => {
            let s = 8.0;
            let steps = |x: f32, y: f32, dx: f32, dy: f32| {
                vec![
                    [x, y + dy * 2.0 * s],
                    [x + dx * s, y + dy * 2.0 * s],
                    [x + dx * s, y + dy * s],
                    [x + dx * 2.0 * s, y + dy * s],
                    [x + dx * 2.0 * s, y],
                ]
            };
            let mut all = steps(a, a, 1.0, 1.0);
            all.extend(steps(z, a, -1.0, 1.0).into_iter().rev());
            all.extend(steps(z, z, -1.0, -1.0));
            all.extend(steps(a, z, 1.0, -1.0).into_iter().rev());
            all
        }
        Thing::Ticket => {
            // A quarter circle taken out of each corner.
            let bite = |x: f32, y: f32, from: f32| {
                (0..=6).map(move |i| {
                    let turn = (from - 15.0 * i as f32).to_radians();
                    [x + 13.0 * turn.cos(), y + 13.0 * turn.sin()]
                })
            };
            bite(a, a, 90.0)
                .chain(bite(z, a, 180.0))
                .chain(bite(z, z, 270.0))
                .chain(bite(a, z, 360.0))
                .collect()
        }
        Thing::Bubble => rounded(a, z, 25.0),
        Thing::Tape => vec![[a + 7.0, a], [z, a], [z - 7.0, z], [a, z]],
        Thing::Banner => vec![
            [a, a],
            [z, a],
            [z - 13.0, SIDE / 2.0],
            [z, z],
            [a, z],
            [a + 13.0, SIDE / 2.0],
        ],
        Thing::Scroll => vec![
            [a + 6.0, a + 5.0],
            [z - 6.0, a + 5.0],
            [z - 6.0, a],
            [z, a],
            [z, z],
            [z - 6.0, z],
            [z - 6.0, z - 5.0],
            [a + 6.0, z - 5.0],
            [a + 6.0, z],
            [a, z],
            [a, a],
            [a + 6.0, a],
        ],
        Thing::Wood => rough(dice, &[1.6, 0.6, 1.6, 0.6], 16.0),
        Thing::Stone => rough(dice, &[4.0, 4.0, 4.0, 4.0], 8.0),
        Thing::Page => rough(dice, &[0.4, 2.2, 5.0, 0.4], 5.4),
        Thing::Brush => rough(dice, &[2.4, 10.0, 2.4, 10.0], 5.4),
    }
}

fn rounded(a: f32, z: f32, r: f32) -> Vec<Spot> {
    [
        ([z - r, a + r], 270.0),
        ([z - r, z - r], 0.0),
        ([a + r, z - r], 90.0),
        ([a + r, a + r], 180.0),
    ]
    .into_iter()
    .flat_map(|([x, y], from): (Spot, f32)| {
        (0..=6).map(move |i| {
            let turn = (from + 15.0 * i as f32).to_radians();
            [x + r * turn.cos(), y + r * turn.sin()]
        })
    })
    .collect()
}

/// A square whose sides (top, right, bottom, left) go in and out by so much, every `step`.
fn rough(dice: &mut Dice, depth: &[f32; 4], step: f32) -> Vec<Spot> {
    let (a, long) = (EDGE, SIDE - 2.0 * EDGE);
    let count = (long / step) as usize;
    (0..4)
        .flat_map(|side| (0..count).map(move |i| (side, i as f32 * step)))
        .map(|(side, along)| {
            // Nothing where the piece in the middle meets itself.
            let at = along + EDGE;
            let joint = (at - CORNER).abs().min((at - (SIDE - CORNER)).abs()) < step / 2.0;
            let deep = if joint || along == 0.0 {
                0.0
            } else {
                dice.between(0.0, depth[side])
            };
            let far = a + long;
            match side {
                0 => [a + along, a + deep],
                1 => [far - deep, a + along],
                2 => [far - along, far - deep],
                _ => [a + deep, far - along],
            }
        })
        .collect()
}

/// What lies on the body: nails, stitches, lines.
fn marks(thing: Thing) -> Vec<Shape> {
    let corners = |inset: f32| {
        [
            [inset, inset],
            [SIDE - inset, inset],
            [SIDE - inset, SIDE - inset],
            [inset, SIDE - inset],
        ]
    };
    let frame = |inset: f32, width: f32, paint| {
        let mut line = corners(inset).to_vec();
        line.push(line[0]);
        Shape::stroke(line, width, paint)
    };
    let nails = |inset: f32| {
        corners(inset).into_iter().flat_map(|[x, y]| {
            [
                Shape::dot([x, y], 2.8, Paint::Dark),
                Shape::dot([x - 0.7, y - 0.7], 1.5, Paint::Light),
            ]
        })
    };
    match thing {
        Thing::Glass | Thing::Cream | Thing::Clear | Thing::Candy => Vec::new(),
        Thing::Plate => nails(15.0).collect(),
        Thing::Wood => {
            let grain = [16.0, 27.0, 71.0, 82.0]
                .map(|y| Shape::stroke(vec![[EDGE, y], [SIDE - EDGE, y]], 1.0, Paint::Dark));
            grain.into_iter().chain(nails(13.0)).collect()
        }
        Thing::Cloth => {
            // Eight to a piece, so the seam goes on over the joints.
            let stitch = |from: Spot, to: Spot| Shape::stroke(vec![from, to], 1.8, Paint::Light);
            let near = 12.0;
            (3..9)
                .map(|i| i as f32 * 8.0 + 2.0)
                .flat_map(|at| {
                    [
                        stitch([at, near], [at + 4.0, near]),
                        stitch([at, SIDE - near], [at + 4.0, SIDE - near]),
                        stitch([near, at], [near, at + 4.0]),
                        stitch([SIDE - near, at], [SIDE - near, at + 4.0]),
                    ]
                })
                .collect()
        }
        Thing::Card => vec![frame(11.0, 1.2, Paint::Line), frame(14.5, 1.2, Paint::Line)],
        Thing::Sign => {
            let mut ring = rounded(10.5, SIDE - 10.5, 10.0);
            ring.push(ring[0]);
            vec![Shape::stroke(ring, 2.6, Paint::Light)]
        }
        Thing::Viewfinder => {
            let (a, z, long) = (EDGE + 1.5, SIDE - EDGE - 1.5, 17.0);
            [
                [a, a, 1.0, 1.0],
                [z, a, -1.0, 1.0],
                [z, z, -1.0, -1.0],
                [a, z, 1.0, -1.0],
            ]
            .map(|[x, y, dx, dy]| {
                let bent = vec![[x + dx * long, y], [x, y], [x, y + dy * long]];
                Shape::stroke(bent, 3.0, Paint::Light)
            })
            .to_vec()
        }
        Thing::Blackboard => vec![
            frame(EDGE + 2.0, 8.0, Paint::Second),
            frame(EDGE + 6.5, 1.2, Paint::Line),
        ],
        Thing::Scroll => [EDGE + 6.0, SIDE - EDGE - 6.0]
            .map(|x| {
                Shape::stroke(
                    vec![[x, EDGE + 5.0], [x, SIDE - EDGE - 5.0]],
                    1.6,
                    Paint::Dark,
                )
            })
            .to_vec(),
        Thing::Ticket => (0..11)
            .map(|i| Shape::dot([20.0, 8.0 + i as f32 * 8.0], 1.3, Paint::Dark))
            .collect(),
        Thing::Page
        | Thing::Stone
        | Thing::Tape
        | Thing::Banner
        | Thing::Bubble
        | Thing::Tile
        | Thing::Brush => vec![],
    }
}

/// As a hand draws it: each point a little off, none where pieces meet.
fn strayed(points: &[Spot], most: f32, seed: u64) -> Vec<Spot> {
    const PIECE: f32 = 7.0;
    let mut dice = Dice::new(seed, 7);
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .flat_map(|(a, b)| {
            let count = ((a[0] - b[0]).hypot(a[1] - b[1]) / PIECE).ceil().max(1.0) as usize;
            (0..count).map(move |i| [0, 1].map(|k| a[k] + (b[k] - a[k]) * i as f32 / count as f32))
        })
        .collect::<Vec<Spot>>()
        .into_iter()
        .map(|at| {
            let joint = at
                .iter()
                .any(|it| (it - CORNER).abs().min((it - (SIDE - CORNER)).abs()) < PIECE / 2.0);
            let far = if joint { 0.0 } else { most };
            at.map(|it| it + dice.between(-far, far))
        })
        .collect()
}

/// Edges that look up or left catch the light, the others lie in the shade.
fn bevel(body: &[Spot], width: f32, facets: bool) -> String {
    let sides = body.iter().zip(body.iter().cycle().skip(1));
    let turns = body
        .iter()
        .zip(body.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum::<f32>()
        .signum();
    sides
        .map(|(a, b)| {
            let out = [(b[1] - a[1]) * turns, (a[0] - b[0]) * turns];
            let long = out[0].hypot(out[1]).max(1e-3);
            // Light comes from above, a little from the left.
            let light = -(out[0] * 0.45 + out[1] * 0.9) / long;
            let strength = if facets {
                light.abs() * 0.5
            } else {
                light.abs() * 0.38
            };
            let colour = format!(
                "rgba({},{})",
                if light > 0.0 { "255,255,255" } else { "0,0,0" },
                (strength * 100.0).round() / 100.0
            );
            Shape::stroke(vec![*a, *b], width * 2.0, Paint::Main)
                .svg(&colour, 0.0)
                .replace("stroke-linecap='round'", "stroke-linecap='butt'")
        })
        .collect()
}

/// The shapes in large pixels, as runs of one colour.
fn pixels(
    shapes: &[Shape],
    side: f32,
    cell: f32,
    colours: &Colours,
    is_frame: bool,
    bevel: bool,
) -> String {
    let edge = if is_frame { 0 } else { 1 };
    let count = (side / cell).round() as i32;
    let inside = |x: i32, y: i32| {
        let at = [(x as f32 + 0.5) * cell, (y as f32 + 0.5) * cell];
        shapes
            .iter()
            .rev()
            .find(|it| {
                it.depth(at)
                    > if matches!(it.form, Form::Stroke(..)) {
                        -cell * 0.2
                    } else {
                        0.0
                    }
            })
            .map(|it| it.paint)
    };
    let solid = |x: i32, y: i32| inside(x, y).is_some_and(|it| it != Paint::Cut);
    let paint = |x: i32, y: i32| -> Option<&str> {
        let near = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        if is_frame {
            // The outermost pixels of the body are its line.
            let body = |x: i32, y: i32| {
                x >= 0
                    && y >= 0
                    && x < count
                    && y < count
                    && match &shapes[0].form {
                        Form::Area(points) => {
                            holds(points, [(x as f32 + 0.5) * cell, (y as f32 + 0.5) * cell])
                        }
                        Form::Stroke(..) => false,
                    }
            };
            if !body(x, y) {
                return None;
            }
            if near.iter().any(|(dx, dy)| !body(x + dx, y + dy)) {
                return Some(&colours.line);
            }
            if bevel && inside(x, y) == Some(Paint::Main) {
                if !body(x, y - 2) || !body(x - 2, y) {
                    return Some(&colours.light);
                }
                if !body(x, y + 2) || !body(x + 2, y) {
                    return Some(&colours.dark);
                }
            }
            return inside(x, y).map(|it| colours.of(it));
        }
        match inside(x, y) {
            Some(Paint::Cut) | None => near
                .iter()
                .any(|(dx, dy)| solid(x + dx, y + dy))
                .then_some(colours.line.as_str()),
            Some(it) => Some(colours.of(it)),
        }
    };
    let all = count + 2 * edge;
    let mut svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{0}' height='{0}' viewBox='0 0 {all} {all}' shape-rendering='crispEdges'>",
        if is_frame {
            short(side)
        } else {
            all.to_string()
        }
    );
    for y in -edge..count + edge {
        let mut x = -edge;
        while x < count + edge {
            let now = paint(x, y);
            let from = x;
            while x < count + edge && paint(x, y) == now {
                x += 1;
            }
            if let Some(colour) = now {
                let _ = write!(
                    svg,
                    "<path fill='{colour}' d='M{} {}h{}v1h-{}z'/>",
                    from + edge,
                    y + edge,
                    x - from,
                    x - from
                );
            }
        }
    }
    svg += "</svg>";
    svg
}

fn colours_of(thing: Thing) -> Palette {
    let p = |paper: u32, ink: u32, accent: u32, second: u32| {
        let of = |it: u32| {
            let [_, r, g, b] = it.to_be_bytes();
            [r, g, b]
        };
        Palette {
            paper: of(paper),
            ink: of(ink),
            accent: of(accent),
            second: of(second),
        }
    };
    match thing {
        Thing::Glass => p(0x0e1222, 0xffffff, 0xdc3350, 0x4db8ff),
        Thing::Cream => p(0xfff6e4, 0x4a2f27, 0x17814a, 0xff9f1c),
        Thing::Clear => p(0xffffff, 0x14213d, 0x2563eb, 0x12a594),
        Thing::Candy => p(0x2a1c5e, 0xffffff, 0xffc52e, 0xff5fa2),
        Thing::Plate => p(0x39434f, 0xf1f4f0, 0xf4a233, 0x7fc4d6),
        Thing::Wood => p(0x64401f, 0xfff0d2, 0xf5b933, 0xa7c957),
        Thing::Page => p(0xf4e8cd, 0x2b2017, 0xb5382a, 0x3f6f7a),
        Thing::Ticket => p(0xf7cd55, 0x2b190f, 0xc22c25, 0x1f5f8b),
        Thing::Cloth => p(0x2c4766, 0xf8f0e1, 0xeea83f, 0xe07a7a),
        Thing::Stone => p(0x54584f, 0xf7f4e8, 0xe9c46a, 0x86d0bd),
        Thing::Viewfinder => p(0x0c1b1c, 0xd5f7ea, 0xff7a55, 0xb9f24a),
        Thing::Tape => p(0x1b1b1d, 0xffffff, 0xffd21f, 0xff5d5d),
        Thing::Card => p(0xfdfaf1, 0x1c2944, 0xc02c39, 0x2f7d5b),
        Thing::Banner => p(0x96222a, 0xfff2d8, 0xffcd48, 0xf4f1e8),
        Thing::Scroll => p(0xeedcad, 0x3a2413, 0x943a1e, 0x47682c),
        Thing::Bubble => p(0xffffff, 0x131216, 0xe0245e, 0x1788c9),
        Thing::Tile => p(0x253c57, 0xf6f5ee, 0xffc91f, 0x4fd18b),
        Thing::Brush => p(0x151416, 0xfaf8f2, 0xf0303e, 0xf5d547),
        Thing::Sign => p(0x0a6238, 0xffffff, 0xffd51e, 0xff8f3a),
        Thing::Blackboard => p(0x283a33, 0xf6f3e6, 0xf4c552, 0x8a5a34),
    }
}

/// Fonts most machines have, so the HUD has character before the game has a font of its own.
fn font(style: Style, thing: Thing) -> &'static str {
    match (style, thing) {
        (_, soft) if soft.is_soft() => {
            "'HudFont', ui-rounded, 'SF Pro Rounded', 'Nunito', 'Quicksand', 'Arial Rounded MT Bold', system-ui, sans-serif"
        }
        (Style::EightBit | Style::SixteenBit | Style::Pixel | Style::OneBit, _) => {
            "'HudFont', 'Press Start 2P', 'Silkscreen', 'Courier New', monospace"
        }
        (Style::Comic | Style::Cartoon | Style::Chibi, _) | (_, Thing::Bubble) => {
            "'HudFont', 'Bangers', 'Chalkboard SE', 'Comic Neue', fantasy"
        }
        (Style::Ink, _) | (_, Thing::Brush) => {
            "'HudFont', 'Impact', 'Anton', 'Haettenschweiler', sans-serif"
        }
        (_, Thing::Page | Thing::Scroll | Thing::Card | Thing::Banner) => {
            "'HudFont', 'Palatino', 'Book Antiqua', 'Noto Serif', serif"
        }
        (_, Thing::Wood | Thing::Ticket | Thing::Stone) => {
            "'HudFont', 'Rockwell', 'Roboto Slab', 'Noto Serif', serif"
        }
        (_, Thing::Tape | Thing::Viewfinder) => {
            "'HudFont', 'Menlo', 'DejaVu Sans Mono', 'Courier New', monospace"
        }
        _ => "'HudFont', 'Avenir Next Condensed', 'Futura', 'Oswald', 'Trebuchet MS', sans-serif",
    }
}

fn two_colours(Palette { paper, ink, .. }: Palette) -> Palette {
    let (dark, light) = if luminance(paper) < luminance(ink) {
        (paper, ink)
    } else {
        (ink, paper)
    };
    let (dark, light) = (mixed(dark, [0; 3], 0.6), mixed(light, [255; 3], 0.6));
    if luminance(paper) < luminance(ink) {
        Palette {
            paper: dark,
            ink: light,
            accent: light,
            second: light,
        }
    } else {
        Palette {
            paper: light,
            ink: dark,
            accent: dark,
            second: dark,
        }
    }
}

/// The accent, lighter or darker until it stands out from the paper.
fn apart(palette: Palette) -> Palette {
    let Palette {
        paper, ink, accent, ..
    } = palette;
    let accent = (0..10)
        .map(|i| mixed(accent, ink, i as f32 * 0.1))
        .find(|it| ratio(luminance(*it), luminance(paper)) >= 3.1)
        .unwrap_or(ink);
    Palette { accent, ..palette }
}

fn mixed(a: Colour, b: Colour, share: f32) -> Colour {
    [0, 1, 2].map(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * share).round() as u8)
}

fn colour(text: &str) -> Option<Colour> {
    let text = text.strip_prefix('#')?;
    let number = u32::from_str_radix(text, 16)
        .ok()
        .filter(|_| text.len() == 6)?;
    let [_, r, g, b] = number.to_be_bytes();
    Some([r, g, b])
}

pub fn hex([r, g, b]: Colour) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Only what a url in CSS cannot hold.
fn escaped(svg: &str) -> String {
    svg.replace('%', "%25")
        .replace('#', "%23")
        .replace('"', "'")
        .replace('<', "%3C")
        .replace('>', "%3E")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_can_be_drawn_and_told_from_the_others_without_colour() {
        let names = icon_names();
        assert!(names.len() >= 50);
        const SIDE: usize = 24;
        let black: Vec<Vec<bool>> = names
            .iter()
            .map(|name| {
                let shapes = icon(name).unwrap();
                (0..SIDE * SIDE)
                    .map(|i| {
                        let at = [(i % SIDE) as f32 + 0.5, (i / SIDE) as f32 + 0.5];
                        shapes
                            .iter()
                            .rev()
                            .find(|it| it.depth(at) > 0.0)
                            .is_some_and(|it| it.paint != Paint::Cut)
                    })
                    .collect()
            })
            .collect();
        for (i, a) in black.iter().enumerate() {
            let ink = a.iter().filter(|it| **it).count();
            assert!(ink > 60, "{} is nearly empty: {ink}", names[i]);
            for (j, b) in black.iter().enumerate().skip(i + 1) {
                let differ = a.iter().zip(b).filter(|(a, b)| a != b).count();
                assert!(
                    differ > 40,
                    "{} and {} look alike: {differ}",
                    names[i],
                    names[j]
                );
            }
        }
    }

    #[test]
    fn every_skin_can_be_read_and_repeats_without_a_step() {
        for thing in Thing::value_variants() {
            for style in Style::value_variants() {
                let skin = Skin::new(*style, *thing, &[], 1).unwrap();
                assert_eq!(skin.findings(), [""; 0], "{style:?} {thing:?}");
                let pictures = skin.pictures(&["heart"], &["heart"]).unwrap();
                let svg = &pictures[if thing.is_soft() {
                    "icon-heart"
                } else {
                    "frame"
                }];
                assert!(svg.len() < 60_000 && svg.ends_with("</svg>"));
            }
            // Where the piece in the middle begins, the edge is where it ends.
            let points = body(*thing, &mut Dice::new(3, 1));
            let top = |x: f32| {
                (0..300)
                    .map(|i| i as f32 * 0.2)
                    .find(|y| holds(&points, [x, *y]))
                    .unwrap_or(99.0)
            };
            let (from, to) = (top(CORNER + 0.2), top(SIDE - CORNER - 0.2));
            assert!((from - to).abs() < 1.3, "{thing:?}: {from} and {to}");
        }
    }

    #[test]
    fn colours_that_cannot_be_read_are_told() {
        let colours = ["#808080", "#8a8a8a"].map(str::to_owned);
        let skin = Skin::new(Style::Flat, Thing::Wood, &colours, 1).unwrap();
        assert!(skin.findings()[0].starts_with("words on a frame: 1."));
        assert!(Skin::new(Style::Flat, Thing::Wood, &["red".to_owned()], 1).is_err());
    }
}
