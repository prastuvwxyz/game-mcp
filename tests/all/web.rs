//! Drives real games in a real Chrome. Each test owns its browser, so they run in parallel.

use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use game_mcp::{
    adapter::web::WebGame,
    domain::report::{Report, Shot},
    domain::script::parse,
    port::{Game, OpenOptions},
};
use tempfile::TempDir;

const ARENA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/arena");
const RUN: &str = "press:Enter step:1 hold:ArrowRight step:60 release:ArrowRight step:600";

fn play(target: &str, seed: u32, script: &str) -> (Report, Vec<Shot>) {
    let options = OpenOptions {
        seed,
        ..OpenOptions::default()
    };
    WebGame::open(target, &options)
        .unwrap()
        .play(&parse(script).unwrap())
        .unwrap()
}

/// A page with a working hook and `body` as its script.
fn page(body: &str) -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let html = format!(
        "<!doctype html><link rel=icon href='data:,'><script>window.game = {{ scene: 'play', state: {{ n: 0 }}, press() {{}}, hold() {{}}, step(n) {{ this.state.n += n }} }};{body}</script>"
    );
    fs::write(folder.path().join("index.html"), html).unwrap();
    folder
}

fn path(folder: &TempDir) -> &str {
    Path::to_str(folder.path()).unwrap()
}

#[test]
fn the_same_seed_and_script_replay_exactly() {
    let (first, _) = play(ARENA, 7, RUN);
    let (second, _) = play(ARENA, 7, RUN);
    let (other, _) = play(ARENA, 8, RUN);
    assert_eq!(first, second);
    assert_ne!(first.state, other.state);
    assert_eq!(first.scene, "play");
    assert_eq!(first.errors, [""; 0]);
    let x = first.state["hero"]["x"].as_f64().unwrap();
    assert!((x - 6.0).abs() < 1e-6, "one second at speed 6, got {x}");
    assert!(first.state["score"].as_u64().unwrap() > 0);
}

#[test]
fn time_stands_still_between_scripts() {
    let game = WebGame::open(ARENA, &OpenOptions::default()).unwrap();
    let (before, _) = game.play(&parse("press:Enter step:30").unwrap()).unwrap();
    thread::sleep(Duration::from_millis(300));
    assert_eq!(game.play(&[]).unwrap().0, before);
}

#[test]
fn a_tap_is_a_real_pointer_event() {
    let (report, _) = play(ARENA, 1, "tap:640,360 step:1");
    assert_eq!(report.scene, "play");
}

#[test]
fn screenshots_show_the_step_they_were_taken_at() {
    let (_, shots) = play(ARENA, 1, "shot:title press:Enter step:200 shot:play");
    assert_eq!(shots.len(), 2);
    assert!(shots.iter().all(|s| s.bytes.starts_with(b"\x89PNG")));
    assert_ne!(shots[0].bytes, shots[1].bytes);
}

#[test]
fn page_problems_are_reported() {
    let folder = page(
        "console.error('low', 'hp'); game.state.hero = { x: NaN }; setTimeout(() => { throw new Error('late') });
         addEventListener('load', () => document.body.append(Object.assign(new Image(), { src: 'gone.png' })));",
    );
    let game = WebGame::open(path(&folder), &OpenOptions::default()).unwrap();
    thread::sleep(Duration::from_millis(300));
    let (report, _) = game.play(&[]).unwrap();
    assert_eq!(report.nonfinite, ["hero.x"]);
    let errors = report.errors.join("\n");
    for expected in ["low hp", "late", "gone.png"] {
        assert!(
            errors.contains(expected),
            "{expected} missing from: {errors}"
        );
    }
}

#[test]
fn a_throwing_step_is_an_error_and_an_endless_one_ends() {
    let folder = page("game.step = n => { if (n === 1) throw new Error('boom'); for (;;); };");
    let options = OpenOptions {
        call_timeout: Duration::from_secs(1),
        ..OpenOptions::default()
    };
    let game = WebGame::open(path(&folder), &options).unwrap();
    let error = format!("{:#}", game.play(&parse("step:1").unwrap()).unwrap_err());
    assert!(error.contains("boom"), "{error}");
    let error = format!("{:#}", game.play(&parse("step:2").unwrap()).unwrap_err());
    assert!(error.contains("no answer within 1 seconds"), "{error}");
    assert!(game.play(&[]).is_ok(), "the game is still usable");
}

#[test]
fn code_that_never_answers_ends_as_an_error() {
    let folder = page("");
    let options = OpenOptions {
        call_timeout: Duration::from_secs(1),
        ..OpenOptions::default()
    };
    let game = WebGame::open(path(&folder), &options).unwrap();
    // After an await, Chrome stops the loop but never says so.
    for code in ["await 0; for (;;);", "await new Promise(() => {});"] {
        let started = Instant::now();
        let error = format!("{:#}", game.eval(code).unwrap_err());
        assert!(error.contains("no answer within 1 seconds"), "{error}");
        assert!(started.elapsed().as_secs() < 10, "{code}");
        assert_eq!(game.eval("1 + 1").unwrap(), "2", "the page still answers");
    }
}

/// The coin moves with the seed, so no fixed script gets there.
const COIN: &str = "
const seed = Number(new URLSearchParams(location.search).get('seed')), held = new Set(), hit = new Set();
let scene = 'play', x = 0, jumps = 0, steps = 0;
const coin = seed % 2 ? 40 : -40;
window.game = {
  get scene() { return scene; },
  get state() { return { x, coin, jumps, steps, held: held.size }; },
  press: key => hit.add(key),
  hold: (key, on) => on ? held.add(key) : held.delete(key),
  step(n) { for (; n-- > 0;) { steps++; x += held.has('ArrowRight') - held.has('ArrowLeft'); if (hit.has('Space')) jumps++; hit.clear(); if (x === coin) scene = 'won'; } },
};";
const FINDER: &str = "memory.looks = (memory.looks ?? 0) + 1; state.x = 999; \
    return [coinAt(), memory.looks < 4 && 'Space'].filter(Boolean); \
    function coinAt() { return state.coin > 0 ? 'ArrowRight' : 'ArrowLeft'; } // the end";

fn with_bot(script: &str, bot: &str) -> Vec<game_mcp::domain::script::Action> {
    game_mcp::domain::script::parse_with_bot(script, Some(bot)).unwrap()
}

#[test]
fn a_bot_reacts_and_stops_when_the_scene_changes() {
    let folder = page(COIN);
    let actions = with_bot("bot:600", FINDER);
    let open = |seed| {
        let options = OpenOptions {
            seed,
            ..OpenOptions::default()
        };
        WebGame::open(path(&folder), &options).unwrap()
    };
    for seed in [1, 2] {
        let (report, _) = open(seed).play(&actions).unwrap();
        assert_eq!(report.scene, "won", "{report:?}");
        assert_eq!(report.bot_steps, Some(42), "40 steps, in looks of 6");
        // A key that stays down is pressed once, and all are let go at the end.
        assert_eq!(
            (&report.state["jumps"], &report.state["held"]),
            (&1.into(), &0.into())
        );
    }
    let game = open(1);
    let (report, _) = game
        .play(&with_bot("bot:20 step:5", "return 'ArrowLeft'"))
        .unwrap();
    assert_eq!(
        (report.bot_steps, &report.state["x"]),
        (Some(20), &(-20).into())
    );
    for (bot, is_told) in [
        ("bot = () => ['ArrowLeft']", true),
        ("if (state.x < -99) return 'ArrowLeft'", true),
        ("return []", false),
    ] {
        let (report, _) = open(1).play(&with_bot("bot:12", bot)).unwrap();
        let note = report.note.unwrap_or_default();
        assert_eq!(note.contains("never returned"), is_told, "{bot}: {note}");
    }
    for (bot, expected) in [
        ("throw new Error('oh no')", "oh no"),
        ("return [1]", "must return key codes"),
        ("return state.", "SyntaxError"),
        ("for (;;);", "the bot failed"),
    ] {
        let options = OpenOptions {
            call_timeout: Duration::from_secs(3),
            ..OpenOptions::default()
        };
        let game = WebGame::open(path(&folder), &options).unwrap();
        let error = format!("{:#}", game.play(&with_bot("bot:60", bot)).unwrap_err());
        assert!(error.contains(expected), "{error}");
        let (report, _) = game.play(&[]).unwrap();
        assert_eq!(report.state["held"], 0);
    }
}

#[test]
fn a_bot_plays_a_game_without_a_hook_with_real_keys() {
    let folder = page(
        "delete window.game; document.write('<p>'); const at = document.querySelector('p'); let x = 0, by = 0;
         addEventListener('keydown', e => { by = e.code === 'ArrowRight' ? 1 : 0; });
         addEventListener('keyup', () => { by = 0; });
         requestAnimationFrame(function loop() { x += by; at.textContent = `x${x}`; requestAnimationFrame(loop); });",
    );
    let game = WebGame::open(path(&folder), &OpenOptions::default()).unwrap();
    let bot = "return +state.text.slice(1) < 24 ? 'ArrowRight' : []";
    let (report, _) = game.play(&with_bot("step:2 bot:120", bot)).unwrap();
    assert_eq!(report.state["text"], "x24");
}

#[test]
fn a_sweep_counts_how_the_games_ended() {
    let folder = page(COIN);
    let sweep = game_mcp::usecase::sweep::run(
        |options| Ok(Box::new(WebGame::open(path(&folder), options)?)),
        4,
        &with_bot("bot:300", "return 'ArrowRight'"),
        &OpenOptions::default(),
        5,
    )
    .unwrap();
    assert_eq!(sweep.scenes["won"].seeds, [1, 3, 5]);
    assert_eq!(sweep.scenes["play"].seeds, [2, 4]);
    assert_eq!(sweep.scenes["play"].seconds.as_ref().unwrap().max, 5.0);
}

#[test]
fn the_arena_can_be_lost_and_started_again() {
    let (report, _) = play(ARENA, 7, "press:Enter step:7200");
    assert_eq!(report.scene, "over");
    let (report, _) = play(ARENA, 7, "press:Enter step:7200 press:Enter step:1");
    assert_eq!(report.scene, "play");
}

#[test]
fn a_game_that_leaves_localhost_is_refused() {
    let folder = page("game.step = () => { location.href = 'about:blank' };");
    let game = WebGame::open(path(&folder), &OpenOptions::default()).unwrap();
    let _ = game.play(&parse("step:1").unwrap());
    thread::sleep(Duration::from_millis(500));
    let error = format!("{:#}", game.play(&parse("shot:a").unwrap()).unwrap_err());
    assert!(error.contains("left localhost"), "{error}");
    assert!(!error.contains("about:"), "{error}");
}

#[test]
fn a_noisy_page_cannot_flood_the_report() {
    let folder = page(
        "game.scene = 'x'.repeat(1e6); window.__gameMcpErrors = Array(1e4).fill('y'.repeat(1e3));",
    );
    let (report, _) = play(path(&folder), 1, "");
    assert!(serde_json::to_string(&report).unwrap().len() < 50_000);
}

#[test]
fn a_page_that_leaves_while_opening_is_refused() {
    let folder = page("delete window.game; location.href = 'about:blank';");
    let error = WebGame::open(path(&folder), &OpenOptions::default())
        .err()
        .expect("a page outside localhost must not open");
    let error = format!("{error:#}");
    assert!(error.contains("left localhost"), "{error}");
    assert!(!error.contains("Page errors"), "{error}");
}

#[test]
fn an_expect_looks_at_its_own_moment() {
    let folder = page("");
    let script = "expect:n=0 step:5 expect:n=5 expect:n>5 expect:nn!=1 step:1 expect:scene=play";
    let (report, _) = play(path(&folder), 1, script);
    assert_eq!(report.state["n"], 6);
    assert_eq!(report.failed, ["n>5: n is 5", "nn!=1: there is no nn"]);
    assert!(!report.is_clean());
}

#[test]
fn an_expect_sees_a_state_too_big_to_report() {
    let folder = page("window.game.state.big = 'x'.repeat(30000); window.game.state.last = 9;");
    let (report, _) = play(path(&folder), 1, "expect:last=9");
    assert_eq!(report.state["truncated"], true);
    assert_eq!(report.failed, [""; 0]);
}

/// Won by jumping over what comes; the good player sees it in time.
const JUMPER: &str = "game.state = { at: 0, air: 0, next: 60 + Number(new URLSearchParams(location.search).get('seed')) }; let jump = false;
    game.press = () => { jump = true; };
    game.step = function (n) { for (; n--;) { const s = this.state; if (this.scene !== 'play') return;
        s.at++; if (jump && !s.air) s.air = 20; jump = false; if (s.air) s.air--;
        if (s.at === s.next) { if (!s.air && !window.harmless) this.scene = 'lost'; else s.next += 60; }
        if (s.at === 600) this.scene = 'won'; } };";
const JUMPS: &str = "return state.next - state.at < 12 ? ['Space'] : []";

fn balance(body: &str) -> game_mcp::usecase::sweep::Balance {
    let folder = page(body);
    game_mcp::usecase::sweep::balance(
        |options| Ok(Box::new(WebGame::open(path(&folder), options)?)),
        4,
        &with_bot("bot:900", JUMPS),
        &OpenOptions::default(),
        8,
        "won",
    )
    .unwrap()
}

#[test]
fn a_game_that_asks_for_skill_is_clean() {
    let good = balance(JUMPER);
    assert_eq!((good.skilled.won, good.idle.won), (8, 0));
    assert!(good.careless.won < 4, "careless won {}", good.careless.won);
    assert!(good.hasty.won < 4, "hasty won {}", good.hasty.won);
    assert!(good.is_clean() && good.notes.is_empty(), "{:?}", good.notes);
}

#[test]
fn a_game_that_wins_itself_is_told() {
    let easy = balance(&format!("window.harmless = true; {JUMPER}"));
    assert_eq!(easy.problems, ["doing nothing wins 8 of 8"]);
    assert_eq!(easy.notes.len(), 1);
}

/// Any press in time is right here: only who does nothing loses.
#[test]
fn a_game_won_without_looking_is_told() {
    let mash = balance("game.state = { left: 90, all: 0, at: 0, next: 0 }; game.press = () => { game.state.left = 90; };
        game.step = function (n) { for (; n--;) { if (this.scene !== 'play') return; this.state.next = this.state.all % 30 < 6 ? 0 : 99;
            if (!--this.state.left) this.scene = 'lost'; else if (++this.state.all === 600) this.scene = 'won'; } };");
    assert_eq!((mash.idle.won, mash.hasty.won), (0, 8));
    assert!(
        mash.problems[0].starts_with("pressing any key without looking wins 8 of 8"),
        "{:?}",
        mash.problems
    );
}

/// Two doors. Behind them is the same, or behind one always more, or it depends on the evening.
#[test]
fn a_choice_that_changes_nothing_is_told() {
    let findings = |left: &str| {
        let folder = page(&format!(
            "game.state = {{ coins: 0, n: 0 }}; const evening = Number(new URLSearchParams(location.search).get('seed')) % 3;
             game.press = code => {{ game.state.coins = code === 'ArrowLeft' ? {left} : 50; game.scene = 'won'; }};"
        ));
        let bot = "return [CHOICE === 'left' ? 'ArrowLeft' : 'ArrowRight']";
        let compared = game_mcp::usecase::choices::compare(
            |options| Ok(Box::new(WebGame::open(path(&folder), options)?)),
            4,
            &with_bot("bot:60", bot),
            &OpenOptions::default(),
            6,
            &["left".to_owned(), "right".to_owned()],
            "coins",
        );
        compared.unwrap().findings
    };
    assert!(findings("52")[0].starts_with("the choice changes nothing"));
    assert!(findings("90")[0].starts_with("left is best with 6 of 6 seeds"));
    assert_eq!(findings("evening === 1 ? 10 : 90"), [""; 0]);
}

/// The second screen draws a guest who comes only in the next step. Its hook draws after the steps, so `play`
/// sees nothing; a person's browser draws in between, and the loop dies.
#[test]
fn a_check_finds_what_a_hook_hides() {
    let game = |guest: &str| {
        page(&format!(
            "document.documentElement.append(Object.assign(document.createElement('canvas'), {{ width: 390, height: 600 }}));
             const pen = document.querySelector('canvas').getContext('2d'), manual = new URLSearchParams(location.search).has('manual');
             let scene = 'title', guest = {guest}, asked = false;
             const update = () => {{ if (asked) {{ asked = false; scene = 'shop'; return; }} if (scene === 'shop') guest = {{ name: 'Ann' }}; }};
             const draw = () => {{ pen.clearRect(0, 0, 390, 600); pen.fillText(scene === 'title' ? 'Start (Q)' : guest.name, 100, 300); }};
             addEventListener('pointerdown', () => {{ asked = true; }});
             addEventListener('keydown', event => {{ if (event.code === 'KeyQ') asked = true; }});
             window.game = {{ get scene() {{ return scene; }}, state: {{}}, press(code) {{ asked = code === 'KeyQ'; }}, hold() {{}}, step(n) {{ while (n--) update(); draw(); }} }};
             const loop = () => {{ update(); draw(); requestAnimationFrame(loop); }};
             if (!manual) requestAnimationFrame(loop);"
        ))
    };
    let broken = game("null");
    let (report, _) = WebGame::open(path(&broken), &OpenOptions::default())
        .unwrap()
        .play(&game_mcp::domain::script::parse("press:KeyQ step:60").unwrap())
        .unwrap();
    assert!(report.is_clean() && report.scene == "shop", "{report:?}");
    let check = |folder: &TempDir| {
        game_mcp::usecase::check::check(
            |options| Ok(Box::new(WebGame::open(path(folder), options)?)),
            4,
            &OpenOptions::default(),
            &game_mcp::usecase::check::Try {
                steps: 600,
                seeds: 2,
                win: None,
            },
        )
        .unwrap()
    };
    let checked = check(&broken);
    assert_eq!(checked.problems.len(), 1, "{checked:?}");
    assert!(
        checked.problems[0].contains("the game stands still"),
        "{checked:?}"
    );
    let sound = check(&game("{ name: 'nobody' }"));
    assert_eq!(sound.problems, [""; 0]);
    assert!(
        sound.scenes.values().all(|it| it.contains("shop")),
        "{sound:?}"
    );
}

/// A game of ten guests, then a wait of sixteen seconds, and "again" with the seed of the first game.
#[test]
fn a_check_finds_the_same_game_again_and_a_long_wait() {
    let game = |next: &str, wait: u32| {
        page(&format!(
            "document.documentElement.append(Object.assign(document.createElement('canvas'), {{ width: 390, height: 600 }}));
             const pen = document.querySelector('canvas').getContext('2d'), params = new URLSearchParams(location.search);
             let seed = Number(params.get('seed') ?? Date.now()), scene = 'title', time = 0, asked = false;
             const guest = i => Math.imul(seed + i, 0x9e3779b1) >>> 20;
             const update = () => {{
               time++;
               if (scene === 'shop' && time > 600 + {wait}) {{ scene = 'over'; time = 0; }}
               if (asked && scene !== 'shop') {{ if (scene === 'over') {next}; scene = scene === 'over' ? 'title' : 'shop'; time = 0; }}
               asked = false;
             }};
             const words = () => scene === 'title' ? 'Start (Q)' : scene === 'over' ? 'Again (Q)' : time < 600 ? 'Guest ' + guest(Math.floor(time / 60)) : 'Closed ' + time;
             addEventListener('pointerdown', () => {{ asked = true; }});
             addEventListener('keydown', event => {{ if (event.code === 'KeyQ') asked = true; }});
             window.game = {{ get scene() {{ return scene; }}, get state() {{ return {{ time, seed }}; }}, press() {{}}, hold() {{}}, step() {{}} }};
             const loop = () => {{ update(); pen.clearRect(0, 0, 390, 600); pen.fillText(words(), 100, 300); requestAnimationFrame(loop); }};
             requestAnimationFrame(loop);"
        ))
    };
    let notes = |next: &str, wait: u32| {
        let folder = game(next, wait);
        game_mcp::usecase::check::check(
            |options| Ok(Box::new(WebGame::open(path(&folder), options)?)),
            4,
            &OpenOptions::default(),
            &game_mcp::usecase::check::Try {
                steps: 1700,
                seeds: 1,
                win: None,
            },
        )
        .unwrap()
        .notes
        .join("\n")
    };
    let (dull, good) = std::thread::scope(|both| {
        let good = both.spawn(|| notes("seed++", 0));
        (notes("time = 0", 960), good.join().unwrap())
    });
    assert!(
        dull.contains("the game after the end is the first one again"),
        "{dull}"
    );
    assert!(dull.contains("in `shop` keys changed nothing"), "{dull}");
    assert!(
        !good.contains("first one again") && !good.contains("changed nothing"),
        "{good}"
    );
}

/// Chrome on Linux goes back a page when a finger moves to the right.
#[test]
fn there_is_no_page_before_the_game() {
    let folder =
        page("window.game = { scene: 'play', state: {}, press() {}, hold() {}, step() {} };");
    for own_loop in [false, true] {
        let options = OpenOptions {
            own_loop,
            ..OpenOptions::default()
        };
        let game = WebGame::open(path(&folder), &options).unwrap();
        assert_eq!(game.eval("return history.length").unwrap(), "1");
    }
}

/// Ten seconds at the grill, ten at the till. `hands_on` is what the till gets from the grill.
fn notes_of_two_activities(hands_on: &str) -> String {
    let folder = page(&format!(
        "document.documentElement.append(Object.assign(document.createElement('canvas'), {{ width: 390, height: 600 }}));
         const pen = document.querySelector('canvas').getContext('2d');
         let scene = 'title', time = 0, coins = 0, stock = 0, here = 0;
         const goes = to => {{ if (to === 'till') stock = {hands_on}; scene = to; time = here = 0; }};
         addEventListener('pointerdown', () => {{ if (scene === 'title') goes('grill'); else {{ here++; coins++; }} }});
         addEventListener('keydown', () => dispatchEvent(new Event('pointerdown')));
         window.game = {{ get scene() {{ return scene; }}, get state() {{ return {{ scene, time, coins, stock }}; }}, press() {{}}, hold() {{}}, step() {{}} }};
         const loop = () => {{
           if (scene !== 'title' && ++time === 600) goes({{ grill: 'till', till: 'over' }}[scene] ?? 'title');
           pen.clearRect(0, 0, 390, 600); pen.fillText(scene === 'title' ? 'Start' : scene, 180, 300);
           requestAnimationFrame(loop);
         }};
         requestAnimationFrame(loop);"
    ));
    let checked = game_mcp::usecase::check::check(
        |options| Ok(Box::new(WebGame::open(path(&folder), options)?)),
        4,
        &OpenOptions::default(),
        &game_mcp::usecase::check::Try {
            steps: 1500,
            seeds: 1,
            win: None,
        },
    );
    checked.unwrap().notes.join("\n")
}

#[test]
fn activities_that_only_share_a_score_are_found() {
    let alone = notes_of_two_activities("3");
    assert!(alone.contains("do not matter for each other"), "{alone}");
}

#[test]
fn an_activity_that_hands_something_on_is_left_alone() {
    let linked = notes_of_two_activities("here");
    assert!(!linked.contains("do not matter for each other"), "{linked}");
}

/// Twelve guests pay with a coin, and taking it is always right.
fn till() -> TempDir {
    page(
        "document.documentElement.append(Object.assign(document.createElement('canvas'), { width: 390, height: 600 }));
         const pen = document.querySelector('canvas').getContext('2d');
         let scene = 'title', guest = 0, coins = 0;
         const pays = { take: 5, refuse: 1 };
         const goes = which => { coins += pays[which]; if (++guest === 12) scene = 'over'; };
         addEventListener('pointerdown', event => {
           if (scene === 'title') scene = 'till';
           else if (scene === 'till' && Math.abs(event.clientY - 300) < 30) goes(event.clientX < 195 ? 'take' : 'refuse');
         });
         window.game = { get scene() { return scene; }, get state() { return { coins, guest }; }, press() {}, hold() {}, step() {} };
         const loop = () => {
           pen.clearRect(0, 0, 390, 600);
           if (scene === 'title') pen.fillText('Start', 180, 300);
           else { pen.fillText('Till', 180, 50); pen.fillText('Twelve guests pay with a coin, and some of the coins are false, so look at each of them before you take it into your hand.', 5, 400); pen.fillText('Guest ' + 'abcdefghijklm'[guest], 180, 100); pen.fillText('Take (T)', 80, 300); pen.fillText('Refuse (R)', 280, 300); }
           requestAnimationFrame(loop);
         };
         requestAnimationFrame(loop);"
    )
}

const TWELVE_GUESTS: game_mcp::usecase::check::Try = game_mcp::usecase::check::Try {
    steps: 900,
    seeds: 3,
    win: None,
};

#[test]
fn a_check_names_the_buttons_between_which_a_player_chooses() {
    let folder = till();
    let checked = game_mcp::usecase::check::check(
        |options| Ok(Box::new(WebGame::open(path(&folder), options)?)),
        4,
        &OpenOptions::default(),
        &TWELVE_GUESTS,
    )
    .unwrap();
    assert!(
        checked.choices.len() == 1
            && checked.choices[0].contains("--choices \"Refuse,Take\" --score coins"),
        "{checked:?}"
    );
    let is_cut =
        |note: &String| note.contains("run off the side") && note.contains("Twelve guests");
    assert!(checked.notes.iter().any(is_cut), "{checked:?}");
    assert!(!checked.not_checked.is_empty());
}

#[test]
fn a_choice_with_one_answer_is_found_without_a_bot() {
    let folder = till();
    let compared = game_mcp::usecase::choices::compare_buttons(
        |options| Ok(Box::new(WebGame::open(path(&folder), options)?)),
        4,
        &OpenOptions::default(),
        &TWELVE_GUESTS,
        &["Take", "Refuse"].map(str::to_owned),
        "coins",
    )
    .unwrap();
    assert!(
        compared.findings.len() == 1
            && compared.findings[0].starts_with("always Take, without looking"),
        "{compared:?}"
    );
}

#[cfg(unix)]
#[test]
fn chrome_and_the_server_end_when_game_mcp_is_killed() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("index.html"), "<p>Hello</p>").unwrap();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let program = env!("CARGO_BIN_EXE_game-mcp");
    let server = format!(
        "'{program}' serve '{}' --port {port}",
        folder.path().display()
    );
    let mut game = Command::new(program)
        .args(["play", &format!("http://127.0.0.1:{port}/"), "wait:30000"])
        .args(["--server", &server])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let run = |name: &str, args: &[&str]| Command::new(name).args(args).output().unwrap();
    let within = |what: &str, holds: &dyn Fn() -> bool| {
        let begun = Instant::now();
        while !holds() {
            assert!(begun.elapsed().as_secs() < 15, "{what}");
            thread::sleep(Duration::from_millis(100));
        }
    };
    let id = game.id().to_string();
    let children = || String::from_utf8(run("pgrep", &["-P", &id]).stdout).unwrap();
    // The server, Chrome, and a leash for each.
    within("it did not start", &|| children().lines().count() >= 4);
    let started = children();

    game.kill().unwrap();
    game.wait().unwrap();

    within("something is left behind", &|| {
        started
            .lines()
            .all(|child| !run("kill", &["-0", child]).status.success())
    });
}

/// The length of an animated WebP in milliseconds, and how many different pictures it has.
fn video(webp: &[u8]) -> (u32, usize) {
    assert!(webp.starts_with(b"RIFF") && &webp[8..12] == b"WEBP");
    let (mut rest, mut length, mut pictures) = (&webp[12..], 0, std::collections::BTreeSet::new());
    while let Some((head, after)) = rest.split_at_checked(8) {
        let size = u32::from_le_bytes(head[4..].try_into().unwrap()) as usize;
        if &head[..4] == b"ANMF" {
            length += u32::from_le_bytes([after[12], after[13], after[14], 0]);
            pictures.insert(&after[16..size]);
        }
        rest = &after[size + size % 2..];
    }
    (length, pictures.len())
}

#[test]
fn a_video_shows_the_same_play_and_does_not_change_it() {
    let bot = include_str!("../../examples/bots/arena.js");
    let play = |script: &str| {
        let script = game_mcp::domain::script::parse_with_bot(script, Some(bot)).unwrap();
        let options = OpenOptions {
            width: 320,
            height: 240,
            ..OpenOptions::default()
        };
        let arena = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/arena");
        let game = WebGame::open(arena, &options).unwrap();
        game.play(&script).unwrap()
    };
    // Without video:end it ends with the script.
    let (plain, _) = play("press:Enter step:10 bot:61 step:20");
    let (filmed, shots) = play("press:Enter step:10 video:run bot:61 step:20");
    assert_eq!(plain.state, filmed.state);
    let (length, pictures) = video(&shots[0].bytes);
    assert!(
        (1250..1450).contains(&length),
        "81 steps are 1.35 s, not {length} ms"
    );
    assert!(pictures > 15, "only {pictures} different pictures");
}

/// Building its first picture keeps the browser busy, with only short breaks. That is no game without a hook.
#[test]
fn a_game_that_starts_slowly_is_waited_for() {
    let folder = tempfile::tempdir().unwrap();
    let html = "<!doctype html><link rel=icon href='data:,'><script type=module>
        for (let i = 0; i < 6; i++) { const start = performance.now(); while (performance.now() - start < 300); await new Promise(done => setTimeout(done)); }
        window.game = { scene: 'play', state: { n: 0 }, press() {}, hold() {}, step(n) { this.state.n += n; } };
        </script>";
    fs::write(folder.path().join("index.html"), html).unwrap();
    let game = WebGame::open(path(&folder), &OpenOptions::default()).unwrap();
    let (report, _) = game.play(&parse("step:3").unwrap()).unwrap();
    assert_eq!((report.note, &report.state["n"]), (None, &3.into()));
}
