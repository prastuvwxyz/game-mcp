//! The play script: whitespace-separated actions such as `press:Enter hold:ArrowRight step:60 shot:run`.

use anyhow::{Context, Result, bail, ensure};

use super::{
    expect::Expect,
    monkey::{Habit, Hands},
};

/// Ten minutes of play at 60 steps a second. A bigger number is almost always a typo.
pub const MAX_STEPS: u32 = 36_000;

/// How well the bot plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skill {
    /// As its code says.
    Skilled,
    /// Reacts late, and goes on with the wrong key now and then.
    Careless,
    /// Presses any of the bot's keys, without looking.
    Hasty,
    /// Presses nothing.
    Idle,
}

/// How the network behaves for the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Net {
    /// This many milliseconds later in each direction. 0 is normal.
    Lag(u32),
    Offline,
}

/// What a button of a gamepad does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pad {
    /// Down for one step.
    Press,
    Down,
    Up,
}

/// The browser's standard gamepad, with the names of an Xbox one.
const BUTTONS: [&str; 17] = [
    "a", "b", "x", "y", "lb", "rb", "lt", "rt", "back", "start", "ls", "rs", "up", "down", "left",
    "right", "home",
];

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// The key goes down for one step.
    Press(String),
    /// The key stays down until released.
    Hold(String),
    Release(String),
    /// A real pointer press and release, in CSS pixels.
    Tap(f64, f64),
    /// Click the button, field or words a person would call this, or `#id`.
    Click(String),
    /// Write into the field that has the cursor, or press the keys when there is none.
    Type(String),
    /// Put this finger down, or move it when it is down already.
    Touch {
        finger: u32,
        at: (f64, f64),
    },
    Lift(u32),
    /// Move the pointer without pressing.
    Move(f64, f64),
    /// Press at the first point, move to the second over ten steps, release.
    Drag((f64, f64), (f64, f64)),
    /// Turn the wheel; a positive number scrolls down.
    Wheel(f64),
    /// A button of the gamepad, by its place in the browser's standard list.
    Pad(usize, Pad),
    /// Move a stick of the gamepad, 0 left and 1 right, and leave it there. Down is positive.
    Stick(usize, (f64, f64)),
    /// Change the size of the screen, in pixels.
    Size(u32, u32),
    /// Advance the game this many fixed steps.
    Step(u32),
    /// Let the bot play until the scene is another one, for at most this many steps.
    Bot {
        code: String,
        steps: u32,
        /// At 60 steps a second of real time, for a game with a server.
        live: bool,
        skill: Skill,
    },
    /// Somebody who does not know the game plays so many steps.
    Monkey {
        hands: Hands,
        steps: u32,
        habit: Habit,
    },
    /// The tab is hidden for this many real milliseconds, and the game stands still.
    Away(u32),
    /// Let real milliseconds pass while the game runs at normal speed: a server does not wait for steps.
    Wait(u32),
    /// Run at normal speed until this holds, for at most ten seconds.
    Until(Expect),
    /// The next actions are this player's; time moves for all of them. Counted from 1.
    Player(usize),
    /// Make the network slow or cut it.
    Net(Net),
    /// Are the buttons, fields and words on the page whole, apart and large enough?
    Layout,
    /// Can the words over the game be read, and does a phone's camera hide none? `except` holds kinds of
    /// findings that are meant so.
    Hud {
        except: Vec<String>,
    },
    /// From here on, pictures are as these eyes see them.
    Sight(Sight),
    /// From here on, look at everything that moves in every step, and with `picture` also for a flash.
    /// What has one of the names in `except` may do as it likes.
    Watch {
        picture: bool,
        except: Vec<String>,
    },
    /// Does the picture look right? `hero` must stand out from the ground; `except` holds kinds of findings
    /// that are meant so.
    Look {
        hero: Option<String>,
        except: Vec<String>,
    },
    /// Pictures of every thing alone and from all sides, or of the one with this name.
    Sheet(Option<String>),
    /// Play the tape to its end, or shortly before the bug with this number. Unless `free`, the game must
    /// be as it was when it was recorded.
    Tape {
        mark: Option<usize>,
        free: bool,
    },
    /// The page is loaded again, as when a person comes back: only what the game saved is still there.
    Reload,
    /// The first time, remember this value; from then on it must stay. With several players, their sum.
    Keep(String),
    /// The game's server crashes, and is started again after this many real milliseconds.
    Restart(u32),
    /// Say what was wrong with the movement. The end of the script does so too.
    WatchEnd,
    /// Take a screenshot under this name.
    Shot(String),
    /// From here on take a video, for people to look at.
    Video(String),
    VideoEnd,
    /// Compare the game with what it should be now.
    Expect(Expect),
}

/// How somebody sees.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sight {
    Usual,
    /// No colours at all: what is told by colour alone is gone.
    Grey,
    /// Red and green alike, by far the most frequent.
    NoGreen,
    NoRed,
    NoBlue,
    Blurred,
}

const SIGHTS: [(&str, Sight); 6] = [
    ("usual", Sight::Usual),
    ("grey", Sight::Grey),
    ("no-green", Sight::NoGreen),
    ("no-red", Sight::NoRed),
    ("no-blue", Sight::NoBlue),
    ("blurred", Sight::Blurred),
];

/// Parses a whole script, so a typo at the end is reported before anything runs.
pub fn parse(script: &str) -> Result<Vec<Action>> {
    parse_with_bot(script, None)
}

/// `bot` is the code that plays at every `bot:<steps>`.
pub fn parse_with_bot(script: &str, bot: Option<&str>) -> Result<Vec<Action>> {
    let actions: Vec<Action> = script
        .split_whitespace()
        .map(|word| parse_action(word, bot).with_context(|| format!("bad action `{word}`")))
        .collect::<Result<_>>()?;
    ensure!(
        bot.is_none() || actions.iter().any(|a| matches!(a, Action::Bot { .. })),
        "a bot was given but never plays; add bot:<steps> to the script"
    );
    let kept = |path: &str| {
        let same = |a: &&Action| matches!(a, Action::Keep(it) if it == path);
        actions.iter().filter(same).count()
    };
    if let Some(Action::Keep(path)) = actions
        .iter()
        .find(|action| matches!(action, Action::Keep(path) if kept(path) == 1))
    {
        bail!(
            "keep:{path} stands there once, so nothing is compared; write it again later in the same script"
        );
    }
    Ok(actions)
}

fn parse_action(word: &str, bot: Option<&str>) -> Result<Action> {
    let (verb, value) = word.split_once(':').unwrap_or((word, ""));
    Ok(match verb {
        "press" => Action::Press(key(value)?),
        "hold" => Action::Hold(key(value)?),
        "release" => Action::Release(key(value)?),
        "tap" => {
            let [x, y] = points(value).context("use tap:<x>,<y>")?;
            Action::Tap(x, y)
        }
        "click" => Action::Click(words(value).context("use click:<words on it>, + for a space")?),
        "type" => Action::Type(words(value).context("use type:<text>, + for a space")?),
        "touch" => {
            let (finger, at) = value
                .split_once(',')
                .context("use touch:<finger>,<x>,<y>")?;
            let [x, y] = points(at).context("use touch:<finger>,<x>,<y>")?;
            Action::Touch {
                finger: self::finger(finger)?,
                at: (x, y),
            }
        }
        "lift" => Action::Lift(finger(value)?),
        "move" => {
            let [x, y] = points(value).context("use move:<x>,<y>")?;
            Action::Move(x, y)
        }
        "drag" => {
            let [x1, y1, x2, y2] = points(value).context("use drag:<x1>,<y1>,<x2>,<y2>")?;
            Action::Drag((x1, y1), (x2, y2))
        }
        "wheel" => {
            let turn: f64 = value.parse().context("use wheel:<pixels>")?;
            ensure!(turn.is_finite(), "use wheel:<pixels>");
            Action::Wheel(turn)
        }
        "pad" => pad(value).with_context(|| {
            format!(
                "use pad:<button>, pad:<button>,down or pad:<button>,up; buttons are {}",
                BUTTONS.join(" ")
            )
        })?,
        "stick" => stick(value)
            .context("use stick:left,<x>,<y> or stick:right,…, from -1 to 1; down is positive")?,
        "size" => {
            let sides = value
                .split_once('x')
                .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
            let (width, height) = sides.context("use size:<width>x<height>")?;
            check_size(width, height)?;
            Action::Size(width, height)
        }
        "step" if value.is_empty() => Action::Step(1),
        "step" => Action::Step(steps(value).context("use step:<count>")?),
        "bot" => {
            let (count, live) = match value.strip_suffix(",live") {
                Some(count) => (count, true),
                None => (value, false),
            };
            Action::Bot {
                code: bot
                    .filter(|code| !code.trim().is_empty())
                    .context("give the bot's code too (guide: bot)")?
                    .to_owned(),
                steps: steps(count).context("use bot:<most steps> or bot:<most steps>,live")?,
                live,
                skill: Skill::Skilled,
            }
        }
        "monkey" => {
            let (hands, count) = value.split_once(':').unwrap_or((value, ""));
            let hands = match hands {
                "keys" => Hands::Keys,
                "fingers" => Hands::Fingers,
                "nobody" => Hands::Nobody,
                _ => bail!(
                    "use monkey:keys:<steps>, monkey:fingers:<steps> or monkey:nobody:<steps>"
                ),
            };
            Action::Monkey {
                hands,
                steps: steps(count).context("use monkey:keys:<steps>")?,
                habit: Habit::Free,
            }
        }
        "watch" => match value {
            "end" => Action::WatchEnd,
            _ => watch(value)?,
        },
        "look" => look(value)?,
        "sheet" if value.is_empty() => Action::Sheet(None),
        "sheet" => Action::Sheet(Some(words(value)?)),
        "tape" => tape(value).context("use tape, tape:<number of the bug>, or tape:free")?,
        "reload" => {
            ensure!(value.is_empty(), "reload takes nothing");
            Action::Reload
        }
        "keep" => {
            ensure!(
                !value.is_empty() && !value.contains(['<', '>', '=', '!']),
                "use keep:<path>, such as keep:hero.gold"
            );
            Action::Keep(value.to_owned())
        }
        "restart" if value.is_empty() => Action::Restart(1000),
        "restart" => Action::Restart(milliseconds(value).context("use restart:<milliseconds>")?),
        "wait" => Action::Wait(milliseconds(value).context("use wait:<milliseconds>")?),
        "away" => Action::Away(milliseconds(value).context("use away:<milliseconds>")?),
        "layout" => {
            ensure!(value.is_empty(), "layout takes nothing");
            Action::Layout
        }
        "hud" => hud(value)?,
        "sight" => Action::Sight(
            SIGHTS
                .into_iter()
                .find(|(name, _)| *name == value)
                .map(|(_, sight)| sight)
                .with_context(|| {
                    format!("use sight:<{}>", SIGHTS.map(|(name, _)| name).join(" or "))
                })?,
        ),
        "until" => Action::Until(Expect::parse(value)?),
        "player" => {
            let number: usize = value.parse().context("use player:<number>")?;
            ensure!(number >= 1, "players are counted from 1");
            Action::Player(number)
        }
        "net" => Action::Net(match value {
            "offline" => Net::Offline,
            "online" => Net::Lag(0),
            _ => Net::Lag(
                value
                    .parse()
                    .ok()
                    .filter(|ms| *ms <= 10_000)
                    .context("use net:<ms of lag, up to 10000>, net:offline or net:online")?,
            ),
        }),
        "shot" => Action::Shot(file_name(value).context("use shot:<name>")?),
        "video" => match value {
            "end" => Action::VideoEnd,
            _ => Action::Video(file_name(value).context("use video:<name>, and video:end")?),
        },
        "expect" => Action::Expect(Expect::parse(value)?),
        _ => bail!(
            "unknown action; use press, hold, release, tap, click, type, touch, lift, move, drag, wheel, pad, stick, size, step, bot, monkey, wait, until, away, player, net, reload, keep, restart, layout, hud, sight, watch, look, sheet, tape, shot, video or expect"
        ),
    })
}

fn steps(value: &str) -> Result<u32> {
    let steps = value.parse()?;
    ensure!(
        (1..=MAX_STEPS).contains(&steps),
        "the count must be 1 to {MAX_STEPS}"
    );
    Ok(steps)
}

fn pad(value: &str) -> Option<Action> {
    let (name, how) = value.split_once(',').unwrap_or((value, "press"));
    let how = match how {
        "press" => Pad::Press,
        "down" => Pad::Down,
        "up" => Pad::Up,
        _ => return None,
    };
    let button = BUTTONS.iter().position(|it| *it == name)?;
    Some(Action::Pad(button, how))
}

fn stick(value: &str) -> Result<Action> {
    let (side, at) = value.split_once(',').context("no place")?;
    let side = ["left", "right"].iter().position(|it| *it == side);
    let (x, y) = at.split_once(',').context("two numbers are needed")?;
    let (x, y): (f64, f64) = (x.parse()?, y.parse()?);
    ensure!(
        x.abs() <= 1.0 && y.abs() <= 1.0,
        "a stick goes from -1 to 1"
    );
    Ok(Action::Stick(side.context("no such stick")?, (x, y)))
}

/// `picture`, and `-name` for what may jump.
fn watch(value: &str) -> Result<Action> {
    let (mut picture, mut except) = (false, Vec::new());
    for part in value.split(',').filter(|part| !part.is_empty()) {
        match part.strip_prefix('-') {
            Some(name) if !name.is_empty() => except.push(words(name)?),
            None if part == "picture" => picture = true,
            _ => bail!("use watch, watch:picture, watch:-name for what may jump, or watch:end"),
        }
    }
    Ok(Action::Watch { picture, except })
}

/// The name becomes a file name, so it must not be able to leave the output folder.
pub(crate) fn file_name(value: &str) -> Result<String> {
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    ensure!(
        !value.is_empty() && value.chars().all(allowed),
        "a name has letters, digits, - or _"
    );
    Ok(value.to_owned())
}

/// The name of the hero, and `-kind` for what is meant so.
fn look(value: &str) -> Result<Action> {
    let (mut hero, mut except) = (None, Vec::new());
    for part in value.split(',').filter(|part| !part.is_empty()) {
        match part.strip_prefix('-') {
            Some(kind) if !kind.is_empty() => except.push(kind.to_owned()),
            None if hero.is_none() => hero = Some(words(part)?),
            _ => bail!("use look, look:<name of the hero>, or look:-<kind> for what is meant so"),
        }
    }
    Ok(Action::Look { hero, except })
}

fn hud(value: &str) -> Result<Action> {
    let except = value
        .split(',')
        .filter(|part| !part.is_empty())
        .map(|part| {
            part.strip_prefix('-')
                .filter(|kind| !kind.is_empty())
                .map(str::to_owned)
                .context("use hud, or hud:-<kind> for what is meant so")
        })
        .collect::<Result<_>>()?;
    Ok(Action::Hud { except })
}

fn tape(value: &str) -> Result<Action> {
    let (mut mark, mut free) = (None, false);
    for part in value.split(',').filter(|part| !part.is_empty()) {
        match part {
            "free" => free = true,
            _ => mark = Some(part.parse()?),
        }
    }
    Ok(Action::Tape { mark, free })
}

fn milliseconds(value: &str) -> Result<u32> {
    let time = value.parse()?;
    ensure!((1..=60_000).contains(&time), "at most 60000 ms at a time");
    Ok(time)
}

fn finger(value: &str) -> Result<u32> {
    value
        .parse()
        .ok()
        .filter(|finger| (1..=10).contains(finger))
        .context("fingers are counted from 1 to 10")
}

/// A script is cut at spaces, so words are written as in a web address: `+` is a space, `%2B` a plus.
fn words(value: &str) -> Result<String> {
    let words: String =
        url::form_urlencoded::parse(format!("={value}").replace('&', "%26").as_bytes())
            .map(|(_, text)| text.into_owned())
            .collect();
    ensure!(!words.trim().is_empty(), "words are missing");
    Ok(words)
}

fn points<const N: usize>(value: &str) -> Result<[f64; N]> {
    let numbers: Vec<f64> = value.split(',').map(str::parse).collect::<Result<_, _>>()?;
    ensure!(
        numbers.iter().all(|n| n.is_finite() && *n >= 0.0),
        "coordinates must be zero or more"
    );
    numbers
        .try_into()
        .map_err(|_| anyhow::anyhow!("{N} numbers are needed"))
}

pub(crate) fn check_size(width: u32, height: u32) -> Result<()> {
    ensure!(
        (64..=4096).contains(&width) && (64..=4096).contains(&height),
        "width and height must be 64 to 4096"
    );
    Ok(())
}

fn key(value: &str) -> Result<String> {
    ensure!(
        !value.is_empty() && value.chars().all(|c| c.is_ascii_alphanumeric()),
        "use a KeyboardEvent.code such as ArrowRight or Space"
    );
    Ok(value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_action() {
        assert_eq!(
            parse("press:Enter hold:ArrowRight step:60 release:ArrowRight\n tap:12,34.5 step shot:end-1").unwrap(),
            [
                Action::Press("Enter".into()),
                Action::Hold("ArrowRight".into()),
                Action::Step(60),
                Action::Release("ArrowRight".into()),
                Action::Tap(12.0, 34.5),
                Action::Step(1),
                Action::Shot("end-1".into()),
            ]
        );
        assert_eq!(
            parse("move:1,2 drag:1,2,3,4 wheel:-120 size:390x844").unwrap(),
            [
                Action::Move(1.0, 2.0),
                Action::Drag((1.0, 2.0), (3.0, 4.0)),
                Action::Wheel(-120.0),
                Action::Size(390, 844),
            ]
        );
        assert_eq!(
            parse("player:2 wait:500 net:200 net:offline net:online").unwrap(),
            [
                Action::Player(2),
                Action::Wait(500),
                Action::Net(Net::Lag(200)),
                Action::Net(Net::Offline),
                Action::Net(Net::Lag(0)),
            ]
        );
        assert_eq!(
            parse(
                "click:Masuk+ke+desa click:#go type:a%2Bb&c=d touch:2,3,4 lift:2 away:800 layout watch watch:picture,-arrow watch:end tape tape:2,free restart restart:50 keep:hero.gold reload keep:hero.gold look look:Kelinci,-exposure"
            )
            .unwrap(),
            [
                Action::Click("Masuk ke desa".into()),
                Action::Click("#go".into()),
                Action::Type("a+b&c=d".into()),
                Action::Touch {
                    finger: 2,
                    at: (3.0, 4.0)
                },
                Action::Lift(2),
                Action::Away(800),
                Action::Layout,
                Action::Watch { picture: false, except: vec![] },
                Action::Watch { picture: true, except: vec!["arrow".into()] },
                Action::WatchEnd,
                Action::Tape { mark: None, free: false },
                Action::Tape { mark: Some(2), free: true },
                Action::Restart(1000),
                Action::Restart(50),
                Action::Keep("hero.gold".into()),
                Action::Reload,
                Action::Keep("hero.gold".into()),
                Action::Look { hero: None, except: vec![] },
                Action::Look { hero: Some("Kelinci".into()), except: vec!["exposure".into()] },
            ]
        );
        assert_eq!(
            parse("hud hud:-font,-emoji sight:no-green").unwrap(),
            [
                Action::Hud { except: vec![] },
                Action::Hud {
                    except: vec!["font".into(), "emoji".into()]
                },
                Action::Sight(Sight::NoGreen),
            ]
        );
        assert_eq!(parse("  ").unwrap(), []);
    }

    #[test]
    fn a_bot_needs_code_and_a_turn() {
        let bot = |script| parse_with_bot(script, Some("return []"));
        assert_eq!(
            bot("step:1 bot:600").unwrap()[1],
            Action::Bot {
                code: "return []".into(),
                steps: 600,
                live: false,
                skill: Skill::Skilled,
            }
        );
        assert!(matches!(
            bot("bot:600,live").unwrap()[0],
            Action::Bot { live: true, .. }
        ));
        assert!(parse("bot:600").is_err());
        assert!(bot("step:1").is_err());
        assert!(parse("keep:gold reload keep:god").is_err());
        assert!(bot("bot").is_err() && bot("bot:0").is_err());
    }

    #[test]
    fn rejects_bad_actions() {
        for bad in [
            "jump",
            "press",
            "press:a'b",
            "step:0",
            "step:-1",
            "step:36001",
            "tap:1",
            "tap:NaN,1",
            "tap:-1,1",
            "shot",
            "shot:../x",
            "video",
            "video:a/b",
            "pad:q",
            "pad:a,hold",
            "stick:left",
            "stick:middle,0,0",
            "stick:left,2,0",
            "shot:a/b",
            "expect:score",
            "drag:1,2,3",
            "move:1",
            "wheel:x",
            "size:390",
            "size:10x10",
            "wait:0",
            "wait:60001",
            "until:x",
            "player:0",
            "net:slow",
            "click",
            "type:+",
            "touch:1,2",
            "touch:0,2,3",
            "touch:11,2,3",
            "lift",
            "away:0",
            "layout:x",
            "hud:font",
            "hud:-",
            "sight",
            "sight:red",
            "watch:x",
            "watch:-",
            "tape:x",
            "restart:0",
        ] {
            assert!(parse(bad).is_err(), "{bad} should be rejected");
        }
    }

    #[test]
    fn names_the_bad_action() {
        let error = format!("{:#}", parse("step:1 fly:3").unwrap_err());
        assert!(error.contains("fly:3"), "{error}");
    }
}
