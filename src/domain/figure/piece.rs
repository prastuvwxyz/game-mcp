//! Clothes, armour and weapons that are there already, for a ready body. Each has a sharp outline of its own and can be
//! made longer, wider, torn or bent, so that two figures with the same pieces do not look alike.

use anyhow::{Result, ensure};
use serde::Deserialize;

use super::{
    Spot,
    body::{self, MIDDLE, Sex},
    recipe::{Bone, Dot, Hold, Part, Shape, Side},
};
use crate::domain::random::Dice;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    pub kind: Kind,
    /// The name of a material.
    pub of: String,
    /// Another material for the edge of a blade, the gem of a staff.
    pub edge: Option<String>,
    #[serde(default = "one")]
    pub long: f32,
    #[serde(default = "one")]
    pub wide: f32,
    /// How ragged the end of cloth is, 0 to 1. Each kind has its own.
    pub torn: Option<f32>,
    /// Of a blade, a horn: 1 is bent up, -1 down. Each kind has its own.
    pub curve: Option<f32>,
    /// Of what is worn on arms and legs: both without it.
    pub side: Option<Side>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Eye,
    Hood,
    Hair,
    Ponytail,
    Helmet,
    Horns,
    Crest,
    Scarf,
    Cloak,
    Coat,
    Cuirass,
    Pauldron,
    Bracer,
    Greave,
    Sword,
    Spear,
    Axe,
    Hammer,
    Staff,
}

fn one() -> f32 {
    1.0
}

/// A place counted from the middle of the dummy.
fn soft(x: f32, y: f32) -> Dot {
    Dot {
        at: [MIDDLE + x, y],
        sharp: false,
    }
}

fn sharp(x: f32, y: f32) -> Dot {
    Dot {
        at: [MIDDLE + x, y],
        sharp: true,
    }
}

fn spot(x: f32, y: f32) -> Spot {
    [MIDDLE + x, y]
}

impl Kind {
    fn is_weapon(self) -> bool {
        matches!(
            self,
            Self::Sword | Self::Spear | Self::Axe | Self::Hammer | Self::Staff
        )
    }

    fn is_on_limb(self) -> bool {
        matches!(self, Self::Pauldron | Self::Bracer | Self::Greave)
    }
}

/// How the weapon among them is held.
pub fn hold(pieces: &[Piece]) -> Option<Hold> {
    pieces.iter().find_map(|piece| match piece.kind {
        Kind::Sword => Some(Hold::Blade),
        Kind::Spear => Some(Hold::Spear),
        Kind::Axe | Kind::Hammer => Some(Hold::Heavy),
        Kind::Staff => Some(Hold::Staff),
        _ => None,
    })
}

/// All pieces of a figure, in the order in which they lie.
pub fn parts(pieces: &[Piece], sex: Sex) -> Result<Vec<Part>> {
    ensure!(
        pieces.iter().filter(|piece| piece.kind.is_weapon()).count() <= 1,
        "one weapon: the other hand is free"
    );
    let mut all = Vec::new();
    // Eyes look out from under a hood, also when that is named after them.
    let (eyes, others): (Vec<_>, Vec<_>) = pieces
        .iter()
        .enumerate()
        .partition(|(_, piece)| piece.kind == Kind::Eye);
    for (number, piece) in others.into_iter().chain(eyes) {
        ensure!(
            [piece.long, piece.wide]
                .iter()
                .all(|n| (0.3..=3.0).contains(n)),
            "long and wide of a piece are from 0.3 to 3"
        );
        ensure!(
            piece.torn.is_none_or(|n| (0.0..=1.0).contains(&n))
                && piece.curve.is_none_or(|n| (-1.0..=1.0).contains(&n)),
            "torn is from 0 to 1, curve from -1 to 1"
        );
        ensure!(
            piece.side.is_none() || piece.kind.is_on_limb(),
            "side is for pauldron, bracer and greave"
        );
        all.extend(piece.parts(sex, &mut Dice::new(number as u64, 7)));
    }
    Ok(all)
}

impl Piece {
    fn parts(&self, sex: Sex, dice: &mut Dice) -> Vec<Part> {
        match self.kind {
            Kind::Eye => {
                let eye = self.shape(vec![
                    sharp(77.0 - 35.0 * self.long, 84.0),
                    sharp(77.0, 84.0 - 7.0 * self.wide),
                    soft(72.0, 84.0 + 7.0 * self.wide),
                    sharp(77.0 - 19.0 * self.long, 84.0 + 13.0 * self.wide),
                ]);
                // A hood lies over the arm.
                vec![Part {
                    above: Some(Bone::UpperArm),
                    ..self.on(Bone::Head, vec![eye])
                }]
            }
            Kind::Hood => self.hood(dice),
            Kind::Hair => self.hair(dice),
            Kind::Ponytail => self.ponytail(),
            Kind::Helmet => self.helmet(),
            Kind::Horns => self.horns(),
            Kind::Crest => self.crest(),
            Kind::Scarf => self.scarf(dice),
            Kind::Cloak => self.cloak(dice),
            Kind::Coat => self.coat(dice),
            Kind::Cuirass => self.cuirass(sex),
            Kind::Pauldron => self.pauldron(),
            Kind::Bracer => self.bracer(),
            Kind::Greave => self.greave(),
            Kind::Sword => self.sword(),
            Kind::Spear => self.spear(),
            Kind::Axe => self.axe(),
            Kind::Hammer => self.hammer(),
            Kind::Staff => self.staff(),
        }
    }

    fn on(&self, bone: Bone, shapes: Vec<Shape>) -> Part {
        Part {
            name: format!("{:?}", self.kind).to_lowercase(),
            on: bone,
            side: self.side.unwrap_or(Side::Both),
            shapes,
            hang: None,
            cloth: None,
            above: None,
            behind: false,
            ready: true,
        }
    }

    fn shape(&self, points: Vec<Dot>) -> Shape {
        Shape::plain(points, self.of.clone())
    }

    /// Of the edge; of the piece itself when it has none.
    fn bright(&self, points: Vec<Dot>) -> Shape {
        Shape::plain(points, self.edge.as_ref().unwrap_or(&self.of).clone())
    }

    fn hood(&self, dice: &mut Dice) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let cowl = Shape {
            lines: vec![
                // The opening: the face is in its shadow.
                vec![
                    spot(110.0 * w, 74.0),
                    spot(62.0, 62.0),
                    spot(32.0, 98.0),
                    spot(30.0, 150.0),
                    spot(48.0, 196.0),
                ],
                vec![spot(-8.0, 6.0), spot(-46.0, 70.0), spot(-54.0, 160.0)],
            ],
            ..self.shape(vec![
                sharp(118.0 * w, 76.0),
                soft(92.0, 30.0),
                soft(44.0, -8.0),
                soft(-12.0, -16.0),
                soft(-62.0, 6.0),
                soft(-92.0 * l, 48.0),
                sharp(-136.0 * l, 104.0 + 26.0 * (l - 1.0)),
                soft(-92.0, 116.0),
                soft(-82.0, 160.0),
                sharp(-94.0, 216.0),
                soft(0.0, 238.0),
                sharp(62.0, 216.0),
                soft(60.0, 184.0),
                soft(76.0, 150.0),
                soft(84.0, 118.0),
                soft(90.0, 98.0),
            ])
        };
        let mut mantle = vec![
            soft(-66.0, 164.0),
            soft(0.0, 150.0),
            soft(66.0, 166.0),
            soft(112.0 * w, 192.0),
        ];
        mantle.extend(hem(
            [128.0 * w, 268.0],
            [-160.0 * w, 268.0],
            64.0,
            self.torn.unwrap_or(0.6),
            dice,
        ));
        mantle.push(soft(-150.0 * w, 204.0));
        mantle.push(soft(-112.0, 180.0));
        vec![
            Part {
                above: Some(Bone::UpperArm),
                ..self.on(Bone::Chest, vec![self.shape(mantle)])
            },
            Part {
                above: Some(Bone::UpperArm),
                ..self.on(Bone::Head, vec![cowl])
            },
        ]
    }

    /// What lies on the skull.
    fn cap(&self) -> Part {
        let shape = Shape {
            lines: vec![
                vec![spot(60.0, 34.0), spot(24.0, 62.0), spot(-24.0, 128.0)],
                vec![spot(20.0, 20.0), spot(-18.0, 60.0), spot(-44.0, 126.0)],
            ],
            ..self.shape(vec![
                sharp(76.0, 66.0),
                soft(70.0, 30.0),
                soft(42.0, 4.0),
                soft(4.0, -5.0),
                soft(-38.0, 8.0),
                soft(-64.0, 44.0),
                soft(-68.0, 98.0),
                soft(-58.0, 150.0),
                sharp(-30.0, 178.0),
                soft(-20.0, 122.0),
                soft(2.0, 82.0),
                soft(38.0, 56.0),
            ])
        };
        self.on(Bone::Head, vec![shape])
    }

    fn hair(&self, dice: &mut Dice) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let mut points = vec![
            sharp(20.0, 4.0),
            soft(-40.0, 0.0),
            soft(-96.0 * w, 48.0),
            soft(-150.0 * w, 90.0 + 40.0 * l),
        ];
        points.extend(hem(
            [-236.0 * w, 120.0 + 190.0 * l],
            [-48.0, 120.0 + 230.0 * l],
            170.0 * l,
            self.torn.unwrap_or(0.8),
            dice,
        ));
        points.push(soft(-28.0, 200.0));
        points.push(sharp(0.0, 140.0));
        let long = Part {
            behind: true,
            cloth: Some([spot(-30.0, 60.0), spot(-150.0 * w, 120.0 + 200.0 * l)]),
            ..self.on(Bone::Head, vec![self.shape(points)])
        };
        vec![long, self.cap()]
    }

    fn ponytail(&self) -> Vec<Part> {
        let l = self.long;
        let more = 40.0 * (self.wide - 1.0);
        let tail = self.shape(vec![
            sharp(-40.0, 14.0),
            soft(-92.0, -8.0 - more),
            soft(-130.0 - 40.0 * l - more, 30.0 - more * 0.6),
            soft(-150.0 - 66.0 * l - more, 60.0 + 80.0 * l),
            soft(-160.0 - 50.0 * l, 60.0 + 170.0 * l),
            sharp(-120.0 - 100.0 * l, 70.0 + 270.0 * l),
            soft(-110.0 - 40.0 * l, 60.0 + 180.0 * l),
            sharp(-104.0 - 10.0 * l, 80.0 + 190.0 * l),
            soft(-116.0 - 20.0 * l + more * 0.4, 50.0 + 90.0 * l),
            soft(-92.0 + more * 0.4, 64.0),
            sharp(-46.0, 60.0),
        ]);
        let tail = Part {
            behind: true,
            cloth: Some([spot(-50.0, 34.0), spot(-130.0 - 80.0 * l, 70.0 + 250.0 * l)]),
            ..self.on(Bone::Head, vec![tail])
        };
        vec![tail, self.cap()]
    }

    fn helmet(&self) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let shape = Shape {
            lines: vec![
                vec![spot(92.0, 78.0), spot(38.0, 74.0), spot(20.0, 98.0)],
                vec![spot(20.0, 98.0), spot(16.0, 140.0), spot(34.0, 172.0)],
                vec![spot(48.0, 6.0), spot(-10.0, 26.0), spot(-46.0, 92.0)],
            ],
            ..self.shape(vec![
                sharp(100.0 * w, 74.0),
                soft(80.0, 26.0),
                soft(40.0, -8.0),
                soft(-14.0, -10.0),
                soft(-60.0, 22.0),
                soft(-76.0 * w, 84.0),
                soft(-74.0 * w, 136.0),
                sharp(-108.0 * w, 190.0 + 20.0 * (l - 1.0)),
                sharp(-20.0, 190.0),
                sharp(36.0, 176.0),
                sharp(78.0, 160.0 + 20.0 * (l - 1.0)),
                sharp(92.0 * w, 108.0),
                sharp(72.0, 98.0),
            ])
        };
        vec![self.on(Bone::Head, vec![shape])]
    }

    fn horns(&self) -> Vec<Part> {
        let (l, w, bent) = (self.long, self.wide, self.curve.unwrap_or(0.6));
        let near = self.shape(tusk([6.0, 22.0], 118.0, 170.0 * l, 21.0 * w, -120.0 * bent));
        let far = self.shape(tusk([44.0, 18.0], 74.0, 150.0 * l, 18.0 * w, -110.0 * bent));
        vec![
            Part {
                behind: true,
                ..self.on(Bone::Head, vec![far])
            },
            self.on(Bone::Head, vec![near]),
        ]
    }

    fn crest(&self) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let shape = self.shape(vec![
            sharp(44.0, 8.0),
            soft(4.0, -18.0 - 26.0 * w),
            soft(-70.0, -18.0 - 30.0 * w),
            soft(-134.0, -6.0),
            soft(-150.0 - 20.0 * l, 20.0 + 44.0 * l),
            sharp(-150.0 - 28.0 * l, 134.0 * l),
            soft(-138.0, 60.0 + 30.0 * l),
            sharp(-118.0, 114.0 * l),
            soft(-94.0, 62.0),
            soft(-36.0, 32.0),
        ]);
        vec![Part {
            behind: true,
            cloth: Some([spot(-8.0, 10.0), spot(-150.0, 120.0 * l)]),
            ..self.on(Bone::Head, vec![shape])
        }]
    }

    fn scarf(&self, dice: &mut Dice) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let wrap = Shape {
            lines: vec![vec![
                spot(-70.0, 176.0),
                spot(0.0, 186.0),
                spot(66.0, 164.0),
            ]],
            ..self.shape(vec![
                soft(-64.0, 146.0),
                sharp(64.0, 138.0),
                soft(80.0, 172.0),
                soft(44.0, 208.0),
                soft(-44.0, 212.0),
                soft(-86.0, 184.0),
            ])
        };
        let mut tail = vec![sharp(-40.0, 158.0), soft(-150.0, 150.0)];
        tail.extend(
            hem(
                [-330.0 * l, 166.0],
                [-310.0 * l, 166.0 + 70.0 * w],
                90.0,
                0.0,
                dice,
            )
            .into_iter()
            .enumerate()
            .flat_map(|(n, dot)| {
                // Split in two at its end.
                let slit = sharp(-250.0 * l, 166.0 + 40.0 * w);
                [Some(dot), (n == 0).then_some(slit)].into_iter().flatten()
            }),
        );
        tail.push(soft(-150.0, 176.0 + 40.0 * w));
        tail.push(sharp(-40.0, 204.0));
        vec![
            Part {
                behind: true,
                cloth: Some([spot(-50.0, 180.0), spot(-320.0 * l, 200.0)]),
                ..self.on(Bone::Chest, vec![self.shape(tail)])
            },
            Part {
                above: Some(Bone::Head),
                ..self.on(Bone::Chest, vec![wrap])
            },
        ]
    }

    fn cloak(&self, dice: &mut Dice) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let torn = self.torn.unwrap_or(0.7);
        let low = 180.0 + 680.0 * l;
        let at = |share: f32| 180.0 + 680.0 * l * share;
        let mut points = vec![
            sharp(66.0, 176.0),
            soft(56.0, at(0.25)),
            soft(30.0, at(0.6)),
        ];
        points.extend(hem(
            [10.0, low],
            [-330.0 * w, low - 40.0],
            230.0 * l,
            torn,
            dice,
        ));
        points.push(soft(-238.0 * w, at(0.62)));
        points.push(soft(-176.0 * w, at(0.3)));
        points.push(soft(-134.0, 206.0));
        points.push(sharp(-104.0, 178.0));
        let mut shapes = vec![self.shape(points)];
        // Torn through.
        for n in 0..(torn * 3.4) as usize {
            let x = (-120.0 - 62.0 * n as f32 + dice.between(-14.0, 14.0)) * w;
            let y = at(dice.between(0.5, 0.66));
            let long = 90.0 * l * dice.between(0.7, 1.3);
            shapes.push(Shape {
                cut: true,
                ..self.shape(vec![
                    sharp(x, y),
                    soft(x + 9.0, y + long * 0.5),
                    sharp(x - 22.0, y + long),
                    soft(x - 16.0, y + long * 0.45),
                ])
            });
        }
        vec![Part {
            behind: true,
            cloth: Some([spot(-40.0, 188.0), spot(-190.0 * w, low)]),
            ..self.on(Bone::Chest, shapes)
        }]
    }

    fn coat(&self, dice: &mut Dice) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let low = 430.0 + 260.0 * l;
        let mut points = vec![
            sharp(-80.0, 420.0),
            sharp(92.0, 420.0),
            soft(110.0, 500.0),
            soft(118.0 * w, 430.0 + 130.0 * l),
        ];
        points.extend(hem(
            [128.0 * w, low],
            [-150.0 * w, low + 30.0],
            130.0 * l,
            self.torn.unwrap_or(0.5),
            dice,
        ));
        points.push(soft(-126.0 * w, 430.0 + 130.0 * l));
        points.push(soft(-108.0, 500.0));
        let shape = Shape {
            lines: vec![
                vec![spot(-86.0, 448.0), spot(8.0, 460.0), spot(98.0, 444.0)],
                vec![spot(40.0, 470.0), spot(30.0, 560.0), spot(44.0, 640.0)],
            ],
            ..self.shape(points)
        };
        vec![Part {
            above: Some(Bone::Thigh),
            cloth: Some([spot(0.0, 430.0), spot(-10.0, low + 10.0)]),
            ..self.on(Bone::Pelvis, vec![shape])
        }]
    }

    fn cuirass(&self, sex: Sex) -> Vec<Part> {
        let (w, low) = (self.wide, 424.0 + 90.0 * (self.long - 1.0));
        let waist = if sex == Sex::Woman { 0.84 } else { 1.0 };
        let shape = Shape {
            lines: vec![
                vec![
                    spot(52.0, 190.0),
                    spot(92.0, 226.0),
                    spot(96.0, 280.0),
                    spot(82.0, 330.0),
                ],
                vec![spot(82.0, 330.0), spot(20.0, 352.0), spot(-60.0, 330.0)],
                vec![spot(16.0, 214.0), spot(26.0, 280.0), spot(14.0, 350.0)],
            ],
            ..self.shape(vec![
                sharp(48.0, 172.0),
                soft(92.0 * w, 186.0),
                soft(114.0 * w, 226.0),
                soft(112.0 * w, 276.0),
                soft(98.0 * waist, 330.0),
                sharp(90.0 * waist, 372.0),
                sharp(96.0, low),
                soft(8.0, low + 16.0),
                sharp(-88.0, low),
                sharp(-78.0 * waist, 372.0),
                soft(-92.0 * waist, 326.0),
                soft(-116.0 * w, 280.0),
                soft(-138.0 * w, 236.0),
                soft(-138.0 * w, 202.0),
                soft(-104.0, 184.0),
                sharp(-44.0, 170.0),
            ])
        };
        vec![self.on(Bone::Chest, vec![shape])]
    }

    fn pauldron(&self) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let lower = self.shape(vec![
            sharp(-46.0 * w, 268.0),
            soft(-44.0 * w, 226.0),
            soft(48.0 * w, 222.0),
            sharp(54.0 * w, 262.0),
            soft(26.0, 288.0),
            sharp(-4.0, 304.0),
            soft(-26.0, 290.0),
        ]);
        let upper = Shape {
            lines: vec![
                vec![
                    spot(-52.0 * w, 232.0),
                    spot(-44.0 * w, 196.0),
                    spot(0.0, 172.0),
                    spot(44.0 * w, 192.0),
                    spot(60.0 * w, 230.0),
                ],
                vec![
                    spot(-54.0 * w, 240.0),
                    spot(6.0, 254.0),
                    spot(62.0 * w, 236.0),
                ],
            ],
            ..self.shape(vec![
                sharp(-62.0 * w, 246.0),
                soft(-56.0 * w, 200.0),
                soft(-26.0 * w, 166.0),
                soft(18.0 * w, 158.0),
                soft(54.0 * w, 184.0),
                sharp(74.0 * w, 240.0),
                soft(32.0, 258.0),
                soft(-16.0, 262.0),
            ])
        };
        let mut shapes = vec![lower, upper];
        if l > 1.0 {
            // Longer than it has to be: a spike.
            let bent = -50.0 * self.curve.unwrap_or(0.4);
            shapes.insert(
                0,
                self.shape(tusk(
                    [-6.0, 190.0],
                    112.0,
                    130.0 * (l - 0.6),
                    17.0 * w,
                    bent,
                )),
            );
        }
        vec![self.on(Bone::UpperArm, shapes)]
    }

    fn bracer(&self) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let shape = Shape {
            lines: vec![
                vec![
                    spot(-28.0 * w, 416.0),
                    spot(4.0, 424.0),
                    spot(34.0 * w, 412.0),
                ],
                vec![spot(-20.0, 494.0), spot(22.0, 492.0)],
            ],
            ..self.shape(vec![
                sharp(34.0 * w, 394.0),
                soft(38.0 * w, 440.0),
                sharp(22.0, 510.0),
                sharp(-20.0, 512.0),
                soft(-32.0 * w, 446.0),
                sharp(-22.0 - 44.0 * l, 366.0),
                soft(-8.0, 392.0),
            ])
        };
        vec![self.on(Bone::Forearm, vec![shape])]
    }

    fn greave(&self) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let shape = Shape {
            lines: vec![
                vec![
                    spot(-34.0 * w, 772.0),
                    spot(4.0, 786.0),
                    spot(42.0 * w, 766.0),
                ],
                vec![spot(24.0, 800.0), spot(24.0, 870.0), spot(14.0, 930.0)],
            ],
            ..self.shape(vec![
                soft(-38.0 * w, 752.0),
                soft(4.0, 726.0),
                sharp(30.0 + 30.0 * l, 706.0),
                soft(46.0 * w, 772.0),
                soft(40.0 * w, 850.0),
                sharp(28.0, 946.0),
                sharp(-28.0, 946.0),
                soft(-48.0 * w, 856.0),
                soft(-48.0 * w, 806.0),
            ])
        };
        vec![self.on(Bone::Shin, vec![shape])]
    }

    fn held(&self, shapes: Vec<Shape>) -> Vec<Part> {
        vec![self.on(Bone::Weapon, shapes)]
    }

    /// A round bar along the weapon.
    fn bar(&self, from: f32, to: f32, half: f32) -> Shape {
        self.shape(vec![
            sharp(from, GRIP - half),
            sharp(to, GRIP - half),
            sharp(to, GRIP + half),
            sharp(from, GRIP + half),
        ])
    }

    fn sword(&self) -> Vec<Part> {
        let (long, half) = (440.0 * self.long, 15.0 * self.wide);
        let bent = self.curve.unwrap_or(0.0);
        // The middle of the blade: it bows, and the point goes up again.
        let middle = |t: f32| GRIP + long * bent * 0.34 * (t * 0.9 - t * t * 1.25);
        let side = |t: f32, by: f32| {
            let thin = if t > 0.84 {
                (1.0 - t) / 0.16
            } else {
                1.0 - 0.12 * t
            };
            [36.0 + long * t, middle(t) + by * half * thin]
        };
        let run = |by: f32| (0..=8).map(move |n| side(n as f32 / 9.0, by));
        let ring = |up: f32, down: f32| -> Vec<Dot> {
            let tip = side(1.0, 0.0);
            let mut all: Vec<Dot> = run(up).map(|[x, y]| soft(x, y)).collect();
            all.push(sharp(tip[0], tip[1]));
            all.extend(run(down).rev().map(|[x, y]| soft(x, y)));
            let last = all.len() - 1;
            all[0].sharp = true;
            all[last].sharp = true;
            all
        };
        self.held(vec![
            self.shape(ring(-1.0, 1.0)),
            self.bright(ring(0.25, 1.15)),
            self.bar(-56.0, 40.0, 8.0),
            self.shape(vec![
                sharp(-70.0, GRIP - 4.0),
                sharp(-56.0, GRIP - 14.0),
                sharp(-46.0, GRIP),
                sharp(-56.0, GRIP + 14.0),
            ]),
            self.shape(vec![
                sharp(30.0, GRIP - 40.0 * self.wide),
                sharp(48.0, GRIP - 34.0 * self.wide),
                soft(44.0, GRIP),
                sharp(56.0, GRIP + 36.0 * self.wide),
                sharp(36.0, GRIP + 44.0 * self.wide),
                soft(26.0, GRIP),
            ]),
        ])
    }

    fn spear(&self) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let neck = 400.0 * l;
        let head = 120.0 + 50.0 * w;
        self.held(vec![
            self.bar(-230.0 * l, neck + 20.0, 7.5),
            self.shape(vec![
                sharp(-230.0 * l - 46.0, GRIP),
                sharp(-230.0 * l, GRIP - 13.0),
                sharp(-230.0 * l + 16.0, GRIP),
                sharp(-230.0 * l, GRIP + 13.0),
            ]),
            self.bright(vec![
                sharp(neck + 6.0, GRIP - 7.0),
                soft(neck + head * 0.24, GRIP - 27.0 * w),
                soft(neck + head * 0.5, GRIP - 17.0 * w),
                sharp(neck + head, GRIP),
                soft(neck + head * 0.5, GRIP + 17.0 * w),
                soft(neck + head * 0.24, GRIP + 27.0 * w),
                sharp(neck + 6.0, GRIP + 7.0),
            ]),
            // Two barbs hold the blade.
            self.shape(vec![
                sharp(neck - 34.0, GRIP - 12.0),
                soft(neck - 6.0, GRIP - 20.0),
                sharp(neck + 34.0, GRIP - 50.0 * w),
                soft(neck + 14.0, GRIP - 14.0),
                sharp(neck + 30.0, GRIP),
                soft(neck + 14.0, GRIP + 14.0),
                sharp(neck + 22.0, GRIP + 38.0 * w),
                soft(neck - 6.0, GRIP + 20.0),
                sharp(neck - 34.0, GRIP + 12.0),
            ]),
        ])
    }

    fn axe(&self) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let end = 330.0 * l;
        let at = |x: f32, y: f32| [end + x * w, GRIP + y * w];
        let dot = |x: f32, y: f32, corner: bool| Dot {
            at: spot(at(x, y)[0], at(x, y)[1]),
            sharp: corner,
        };
        self.held(vec![
            self.bar(-130.0 * l, end + 20.0, 8.5),
            self.shape(vec![
                dot(-26.0, -10.0, true),
                dot(-40.0, 50.0, false),
                dot(-92.0, 100.0, true),
                dot(-20.0, 138.0, false),
                dot(60.0, 122.0, false),
                dot(112.0, 58.0, true),
                dot(44.0, 36.0, false),
                dot(30.0, -10.0, true),
                dot(18.0, -34.0, false),
                dot(4.0, -84.0, true),
                dot(-12.0, -34.0, false),
            ]),
            self.bright(vec![
                dot(-92.0, 100.0, true),
                dot(-18.0, 120.0, false),
                dot(50.0, 106.0, false),
                dot(112.0, 58.0, true),
                dot(66.0, 130.0, false),
                dot(-20.0, 146.0, false),
            ]),
        ])
    }

    fn hammer(&self) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let end = 330.0 * l;
        let dot = |x: f32, y: f32| sharp(end + x * w, GRIP + y * w);
        self.held(vec![
            self.bar(-130.0 * l, end + 60.0 * w, 9.5),
            self.shape(vec![
                dot(-44.0, -104.0),
                dot(58.0, -112.0),
                dot(50.0, -60.0),
                dot(64.0, 0.0),
                dot(50.0, 60.0),
                dot(58.0, 116.0),
                dot(-44.0, 106.0),
                dot(-34.0, 56.0),
                dot(-46.0, 0.0),
                dot(-34.0, -54.0),
            ]),
            self.bright(vec![
                dot(-34.0, 54.0),
                dot(8.0, 40.0),
                dot(50.0, 58.0),
                dot(56.0, 78.0),
                dot(6.0, 58.0),
                dot(-38.0, 74.0),
            ]),
        ])
    }

    fn staff(&self) -> Vec<Part> {
        let (l, w) = (self.long, self.wide);
        let end = 360.0 * l;
        let dot = |x: f32, y: f32, corner: bool| Dot {
            at: spot(end + x * w, GRIP + y * w),
            sharp: corner,
        };
        self.held(vec![
            self.bar(-515.0, end + 10.0, 7.5),
            // A claw, open to the front, around the gem.
            self.shape(vec![
                dot(-20.0, -10.0, true),
                dot(6.0, -52.0, false),
                dot(60.0, -76.0, false),
                dot(128.0, -50.0, true),
                dot(66.0, -52.0, false),
                dot(28.0, -28.0, false),
                dot(18.0, 0.0, false),
                dot(28.0, 30.0, false),
                dot(58.0, 46.0, false),
                dot(96.0, 40.0, true),
                dot(54.0, 70.0, false),
                dot(6.0, 50.0, false),
                dot(-20.0, 10.0, true),
            ]),
            self.bright(vec![
                dot(40.0, 0.0, true),
                dot(62.0, -24.0, false),
                dot(96.0, -4.0, true),
                dot(62.0, 20.0, false),
            ]),
        ])
    }
}

/// How high a weapon lies on the dummy.
const GRIP: f32 = body::GRIP[1];

/// The lower end of cloth, from one corner to the other: teeth and notches, none like the one before.
fn hem(from: Spot, to: Spot, deep: f32, torn: f32, dice: &mut Dice) -> Vec<Dot> {
    let at = |share: f32, by: f32| {
        let [x, y] = [0, 1].map(|n| from[n] + (to[n] - from[n]) * share);
        sharp(x, y + by)
    };
    let teeth = if torn < 0.05 {
        1
    } else {
        3 + (torn * 3.0).round() as usize
    };
    let mut all = vec![at(0.0, 0.0)];
    for n in 1..teeth {
        let share = |by: f32| (n as f32 + by) / teeth as f32;
        let notch = -deep * torn * dice.between(0.35, 1.0);
        all.push(at(share(dice.between(-0.62, -0.38)), notch));
        all.push(at(
            share(dice.between(-0.15, 0.15)),
            deep * torn * dice.between(-0.35, 0.40),
        ));
    }
    if teeth > 1 {
        let last = 1.0 - 0.5 / teeth as f32;
        all.push(at(last, -deep * torn * dice.between(0.3, 0.7)));
    }
    all.push(at(1.0, 0.0));
    all
}

/// A horn: from a place, in a direction (90 is up, 180 back), thinner to its end, and bent on its way.
fn tusk(from: Spot, degrees: f32, long: f32, half: f32, bent: f32) -> Vec<Dot> {
    const STEPS: usize = 6;
    let [mut x, mut y] = from;
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for n in 0..STEPS {
        let t = n as f32 / STEPS as f32;
        let (sin, cos) = (degrees + bent * t).to_radians().sin_cos();
        let wide = half * (1.0 - t).powf(0.8);
        left.push(soft(x - sin * wide, y - cos * wide));
        right.push(soft(x + sin * wide, y + cos * wide));
        x += cos * long / STEPS as f32;
        y -= sin * long / STEPS as f32;
    }
    left[0].sharp = true;
    right[0].sharp = true;
    left.push(sharp(x, y));
    left.extend(right.into_iter().rev());
    left
}
