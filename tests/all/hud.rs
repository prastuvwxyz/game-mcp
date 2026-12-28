//! What lies over a game: planted mistakes that `hud` must find, a good one where it stays silent, and the HUD that
//! `game-mcp hud` makes.

use std::{fs, path::Path, process::Command};

use game_mcp::{
    adapter::web::WebGame,
    domain::{
        report::Report,
        script::{parse, parse_with_bot},
    },
    port::{Game, OpenOptions},
};
use serde_json::{Value, json};
use tempfile::TempDir;

/// A bright sky over dark ground, drawn in the canvas, and `body` over it.
fn page(body: &str) -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let html = format!(
        "<!doctype html><meta name=viewport content='width=device-width,viewport-fit=cover'><link rel=icon href='data:,'>
         <style>body{{margin:0;font:700 24px 'Courier New',monospace;color:#fff}}canvas{{position:fixed;inset:0;width:100%;height:100%}}body>:not(canvas){{position:absolute;margin:0}}</style>
         <canvas width=64 height=64></canvas>{body}
         <script>const c = document.querySelector('canvas').getContext('2d'); c.fillStyle = '#fdf6d8'; c.fillRect(0, 0, 64, 32); c.fillStyle = '#152018'; c.fillRect(0, 32, 64, 32);
         window.game = {{ scene: 'play', state: {{}}, press() {{}}, hold() {{}}, step() {{}} }}</script>"
    );
    fs::write(folder.path().join("index.html"), html).unwrap();
    folder
}

fn phone() -> OpenOptions {
    OpenOptions {
        width: 390,
        height: 844,
        touch: true,
        ..OpenOptions::default()
    }
}

fn play(game: &WebGame, script: &str) -> Report {
    game.play(&parse(script).unwrap()).unwrap().0
}

fn on_phone(body: &str) -> Report {
    let folder = page(body);
    let game = WebGame::open(Path::to_str(folder.path()).unwrap(), &phone()).unwrap();
    play(&game, "hud")
}

#[test]
fn a_hud_that_can_be_read_passes() {
    let report = on_phone(
        "<b style='left:20px;top:calc(env(safe-area-inset-top) + 8px);background:#102;padding:4px 10px'>HP 12</b>
         <button style='right:20px;bottom:calc(env(safe-area-inset-bottom) + 20px);width:72px;height:72px;font:inherit;background:#fc4;color:#210'>HIT</button>",
    );
    assert_eq!((report.passed, &report.failed), (1, &vec![]), "{report:?}");
    assert_eq!(report.watched.len(), 1, "{:?}", report.watched);
    assert!(report.watched[0].contains("2 words, 1 buttons"));
}

#[test]
fn every_planted_mistake_of_a_hud_is_found() {
    // All in one page: each has a place of its own, so each is told by its own words.
    let report = on_phone(
        "<b style='left:20px;top:100px;color:#ffe'>SKY</b>
         <b style='left:200px;top:100px;color:#fdf6d8'>GONE</b>
         <b style='left:20px;top:10px;background:#000'>CAMERA</b>
         <b style='left:20px;top:200px;background:#000;font-size:9px'>TINY</b>
         <b style='left:20px;bottom:100px'>BARE</b>
         <b style='left:20px;top:240px;background:#000'>&#x1F5E1; SWORD</b>
         <b style='left:20px;top:280px;background:#000;font-family:Arial'>Score 1</b>
         <i style='left:60px;top:320px;width:270px;height:260px;background:#000'></i>
         <b style='left:20px;bottom:200px;background:#000;animation:blink .2s infinite'>BLINK</b><style>@keyframes blink{50%{opacity:0}}</style>",
    );
    let told = |list: &[String], kind: &str, name: &str| {
        list.iter()
            .any(|it| it.contains(&format!("{kind}: ")) && it.contains(name))
    };
    for (kind, name) in [
        ("contrast", "SKY"),
        ("contrast", "GONE"),
        ("notch", "CAMERA"),
        ("size", "TINY"),
        ("flash", "BLINK"),
    ] {
        assert!(
            told(&report.failed, kind, name),
            "{kind} {name} missing: {:#?}",
            report.failed
        );
    }
    for (kind, name) in [
        ("contrast", "BARE"),
        ("emoji", "SWORD"),
        ("font", "Arial"),
        ("room", "middle"),
        ("taps", "i takes"),
    ] {
        assert!(
            told(&report.watched, kind, name),
            "{kind} {name} missing: {:#?}",
            report.watched
        );
    }
}

#[test]
fn after_a_look_the_page_is_as_before() {
    let folder =
        page("<b id=hp style='left:20px;top:env(safe-area-inset-top);background:#000'>HP</b>");
    let game = WebGame::open(Path::to_str(folder.path()).unwrap(), &phone()).unwrap();
    let shots = game
        .play(&parse("shot:a hud shot:b sight:grey shot:c sight:usual shot:d").unwrap())
        .unwrap()
        .1;
    assert!(shots[0].bytes == shots[1].bytes && shots[0].bytes == shots[3].bytes);
    assert!(
        shots[0].bytes != shots[2].bytes,
        "a world without colour looks different"
    );
    assert_eq!(play(&game, "hud:-font,-digits").failed, [""; 0]);
}

/// `game-mcp hud` with these words, into a new folder.
fn made(words: &[&str]) -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let told = Command::new(env!("CARGO_BIN_EXE_game-mcp"))
        .arg("hud")
        .args(words)
        .arg("--folder")
        .arg(folder.path())
        .output()
        .unwrap();
    assert!(
        told.status.success(),
        "{}",
        String::from_utf8_lossy(&told.stderr)
    );
    folder
}

fn opened(folder: &TempDir, width: u32, height: u32) -> WebGame {
    let options = OpenOptions {
        width,
        height,
        touch: width.min(height) < 500,
        ..OpenOptions::default()
    };
    WebGame::open(Path::to_str(folder.path()).unwrap(), &options).unwrap()
}

/// The fullest genres, each in another style, on the screens that are hardest.
#[test]
fn what_is_made_can_be_read_and_reached() {
    for (words, width, height) in [
        (["moba", "--screen", "sideways", "--style", "ink"], 844, 390),
        (
            ["fighting", "--screen", "phone", "--style", "comic"],
            390,
            844,
        ),
        (
            ["survival", "--screen", "wide", "--style", "8-bit"],
            1280,
            720,
        ),
        (
            ["match 3", "--screen", "phone", "--style", "1-bit"],
            390,
            844,
        ),
        // Without frames: the looks that differ most.
        (["moba", "--screen", "phone", "--look", "brawl"], 390, 844),
        (["duel", "--screen", "sideways", "--look", "zero"], 844, 390),
        (
            ["racing", "--screen", "sideways", "--look", "gauge"],
            844,
            390,
        ),
        (
            ["match 3", "--screen", "phone", "--look", "notebook"],
            390,
            844,
        ),
        (
            ["action rpg", "--screen", "wide", "--look", "throne"],
            1280,
            720,
        ),
        (
            ["farming", "--screen", "sideways", "--look", "arcade"],
            844,
            390,
        ),
    ] {
        let folder = made(&words);
        let report = play(
            &opened(&folder, width, height),
            "step:200 hud layout press:Escape step:1 hud layout",
        );
        assert!(report.is_clean(), "{words:?}: {report:?}");
        assert_eq!(report.scene, "settings");
    }
}

#[test]
fn a_thumb_presses_and_a_setting_is_kept() {
    let folder = made(&["duel", "--screen", "sideways", "--language", "id"]);
    let game = opened(&folder, 844, 390);
    let report = play(
        &game,
        "step:90 click:#hud-attack step:1 click:#hud-pause step:1",
    );
    assert_eq!(report.state["pressed"], json!(["attack", "pause"]));
    assert_eq!(report.scene, "settings");
    // A page of the menu, a switch, back; then the page is loaded again.
    play(
        &game,
        "click:Kenyamanan click:Kurangi+gerakan click:Kembali reload",
    );
    let kept = |id: &str| game.eval(&format!("game.settings.get('{id}')")).unwrap();
    assert_eq!(kept("motion"), "true");
    assert_eq!(
        game.eval("document.documentElement.dataset.motion")
            .unwrap(),
        "\"less\""
    );
    let report = play(&game, "expect:scene=play step:5 hud");
    assert!(report.is_clean(), "{report:?}");
}

#[test]
fn the_tap_that_opens_the_menu_chooses_nothing_in_it() {
    // The pause of a duel lies where the menu has its tabs.
    let folder = made(&["duel", "--screen", "sideways"]);
    let game = opened(&folder, 844, 390);
    play(&game, "step:90 tap:422,34 step:5");
    assert_eq!(game.eval("game.scene").unwrap(), "\"settings\"");
    assert_eq!(
        game.eval("game.menu.group === game.menu.groups[0]")
            .unwrap(),
        "true"
    );
}

#[test]
fn the_largest_text_still_fits() {
    let folder = made(&["farming", "--screen", "phone"]);
    let game = opened(&folder, 390, 844);
    for largest in [
        "game.settings.set('text-size', 200)",
        "game.settings.set('contrast', true)",
    ] {
        game.eval(largest).unwrap();
        let report = play(
            &game,
            "step:60 hud layout press:Escape step:1 hud layout press:Escape",
        );
        assert!(report.is_clean(), "{largest}: {report:?}");
    }
}

#[test]
fn a_plan_changed_by_hand_is_kept_and_looked_at() {
    let folder = made(&["racing"]);
    let file = folder.path().join("plan.json");
    let mut plan: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    plan["elements"][0]["place"] = json!("mc");
    fs::write(&file, plan.to_string()).unwrap();
    let run = |words: &[&str]| {
        let told = Command::new(env!("CARGO_BIN_EXE_game-mcp"))
            .arg("hud")
            .args(words)
            .output()
            .unwrap();
        (told.status.code(), String::from_utf8(told.stdout).unwrap())
    };
    let path = Path::to_str(folder.path()).unwrap();
    let (code, told) = run(&["racing", "--style", "comic", "--folder", path]);
    assert_eq!(code, Some(3));
    assert!(told.contains("position lies in the middle"), "{told}");
    assert_eq!(run(&["--check", Path::to_str(&file).unwrap()]).0, Some(3));
    assert_eq!(run(&["golf with dragons"]).0, Some(1));
    assert_eq!(
        run(&["racing", "--look", "grey", "--folder", path]).0,
        Some(1)
    );
}

#[test]
fn all_looks_lie_beside_each_other() {
    let folder = made(&["racing", "--look", "all"]);
    let page = fs::read_to_string(folder.path().join("index.html")).unwrap();
    assert!(page.matches("<iframe").count() >= 30);
    // One that suits the genre comes first.
    let first = page.split("<iframe data-src='").nth(1).unwrap();
    assert!(first.starts_with("asphalt/"), "{}", &first[..40]);
    assert!(folder.path().join("neon/font-licence.txt").is_file());
}

#[test]
fn a_hud_comes_in_and_coins_reach_their_number() {
    let folder = made(&["platformer", "--screen", "sideways", "--look", "candy"]);
    let game = opened(&folder, 844, 390);
    let left = "document.querySelector('.hud>.top.l').getBoundingClientRect().left";
    let at = |what: &str| game.eval(what).unwrap().parse::<f64>().unwrap();
    assert!(at(left) < -40.0, "it begins outside");
    play(&game, "step:90");
    assert!(at(left) >= 0.0, "and stands inside, never beyond the edge");
    play(&game, "step:15");
    assert!(at("document.querySelectorAll('.coin').length") > 0.0);
    play(&game, "step:60");
    assert_eq!(at("document.querySelectorAll('.coin').length"), 0.0);
    // Who wants less motion gets none of it.
    game.eval("game.settings.set('motion', true)").unwrap();
    play(&game, "step:200");
    assert_eq!(at("document.querySelectorAll('.coin').length"), 0.0);
}

/// The small game with a bag, skills, quests and a shop: played with keys only, as with a gamepad.
#[test]
fn a_deep_game_is_played_through_its_screens() {
    let folder = made(&["action rpg", "--screen", "wide", "--look", "throne"]);
    let game = opened(&folder, 1280, 720);
    let at = |what: &str| game.eval(what).unwrap();
    // Wears the first thing of the bag, which is better, and learns the second skill.
    let report = play(
        &game,
        "step:60 press:KeyI step:1 hud layout press:Enter step:1",
    );
    assert_eq!(report.scene, "bag");
    let before: f64 = at("document.querySelectorAll('.sums b')[1].textContent")
        .parse::<String>()
        .unwrap()
        .trim_matches('"')
        .parse()
        .unwrap();
    at("document.querySelector('[data-key=do]').click()");
    let after: f64 = at("document.querySelectorAll('.sums b')[1].textContent")
        .trim_matches('"')
        .parse()
        .unwrap();
    assert!(after > before, "{before} and {after}");
    // A click beside everything must not take the keys away.
    at("document.activeElement.blur()");
    assert_eq!(
        at("document.activeElement.closest('.screens') !== null"),
        "true"
    );
    let report = play(
        &game,
        "press:KeyE step:1 hud layout press:ArrowLeft press:Enter step:1",
    );
    assert_eq!(report.state["screen"], "skills");
    at("document.querySelector('[data-key=do]').click()");
    assert_eq!(play(&game, "step:1").state["hero"]["points"], 1);
    // The world stood still meanwhile, and goes on afterwards, in a fight with another HUD than in town.
    // The styles of the screens must not reach the HUD: all that is planned is there, and not hidden by them.
    let hidden = "[...document.querySelectorAll('.hud .thing')].filter(it => !it.matches('[data-gone],[data-off]') && getComputedStyle(it).display === 'none').map(it => it.id).join()";
    assert_eq!(at(hidden), "\"\"");
    assert_eq!(
        at("document.querySelector('#hud-health').matches('[data-gone],[data-off]')"),
        "false"
    );
    let still = play(&game, "step:60").state["time"].clone();
    let report = play(&game, "press:Escape step:1");
    assert_eq!(report.scene, "play");
    assert!(report.state["time"].as_f64().unwrap() - still.as_f64().unwrap() < 0.1);
    let off = "document.querySelector('#hud-skills').hasAttribute('data-off')";
    assert_eq!(
        (report.state["mode"].as_str(), at(off).as_str()),
        (Some("town"), "true")
    );
    let report = play(&game, "hold:KeyD step:240 hold:KeyJ step:40 hud layout");
    assert_eq!(
        (report.state["mode"].as_str(), at(off).as_str()),
        (Some("fight"), "false")
    );
    assert!(report.is_clean(), "{report:?}");
}

#[test]
fn its_screens_can_be_read_in_every_kind_of_look() {
    for (look, screen, width, height) in [
        ("arcade", "sideways", 844, 390),
        ("cream", "phone", 390, 844),
        ("hexa", "sideways", 844, 390),
        ("brawl", "phone", 390, 844),
        ("neon", "phone", 390, 844),
    ] {
        let folder = made(&[
            "action rpg",
            "--screen",
            screen,
            "--look",
            look,
            "--language",
            "id",
        ]);
        let script = "step:60 hud layout press:KeyI step:1 press:Enter step:1 hud layout press:KeyE step:1 hud layout press:KeyE step:1 hud layout press:KeyE step:1 hud layout";
        let report = play(&opened(&folder, width, height), script);
        assert!(report.is_clean(), "{look}: {:?}", report.failed);
    }
}

#[test]
fn nothing_of_somebody_else_is_written_over() {
    for (genre, file, more) in [
        ("racing", "index.html", "all"),
        ("racing", "skin.css", "glass"),
        ("action rpg", "place.js", "neon"),
        ("action rpg", "place.css", "neon"),
    ] {
        let folder = TempDir::new().unwrap();
        fs::write(folder.path().join(file), "mine").unwrap();
        let said = Command::new(env!("CARGO_BIN_EXE_game-mcp"))
            .args(["hud", genre, "--look", more, "--folder"])
            .arg(folder.path())
            .output()
            .unwrap();
        assert!(!said.status.success(), "{file}");
        assert_eq!(
            fs::read_to_string(folder.path().join(file)).unwrap(),
            "mine"
        );
    }
}

#[test]
fn a_window_over_all_does_not_hide_what_sticks_out_of_the_screen() {
    let folder = page(
        "<div style='inset:0;overflow:hidden'><button style='position:absolute;left:40px;top:850px;width:120px;height:48px'>Reset</button></div>",
    );
    let game = WebGame::open(Path::to_str(folder.path()).unwrap(), &phone()).unwrap();
    let report = play(&game, "layout");
    assert!(
        report
            .failed
            .iter()
            .any(|it| it.contains("Reset") && it.contains("outside the screen")),
        "{report:?}"
    );
}

#[test]
fn a_mistake_in_the_name_of_the_hero_costs_nothing_and_an_own_place_stays() {
    let folder = TempDir::new().unwrap();
    let run = |more: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_game-mcp"))
            .args(["hud", "action rpg", "--look", "neon", "--folder"])
            .arg(folder.path())
            .args(more)
            .output()
            .unwrap()
    };
    assert!(!run(&["--hero", "nope.png"]).status.success());
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
    assert!(run(&[]).status.success());
    let place = folder.path().join("place.js");
    assert!(fs::read_to_string(&place).unwrap().contains("hangar"));
    assert!(run(&["--place", "sketch"]).status.success());
    assert!(fs::read_to_string(&place).unwrap().contains("sketch"));
    assert!(folder.path().join("desk.js").exists());
    fs::write(&place, "// mine").unwrap();
    let told = run(&[]);
    assert!(String::from_utf8_lossy(&told.stdout).contains("place.js"));
    assert_eq!(fs::read_to_string(&place).unwrap(), "// mine");
}

/// What a kit has to bear in a game that is not ours.
#[test]
fn the_place_lives_once_and_two_windows_do_not_fight() {
    let folder = made(&["action rpg", "--look", "neon"]);
    let game = opened(&folder, 1280, 720);
    let still = "document.querySelector('.screens canvas').toDataURL()";
    let moves = |game: &WebGame| {
        let before = game.eval(still).unwrap();
        play(game, "step:20");
        before != game.eval(still).unwrap()
    };
    play(&game, "step:10 press:KeyI step:120");
    assert!(moves(&game), "the place stands still");
    let calm = opened(&folder, 1280, 720);
    calm.eval("localStorage.setItem('hud-preview', '{\"motion\": true}')")
        .unwrap();
    play(&calm, "reload step:10 press:KeyI step:120");
    assert!(!moves(&calm), "less movement, and it moves");
    play(&game, "press:Escape step:2");
    // One loop however often it is opened, none while it has no size, and the focus goes to the window opened last.
    let told = game
        .eval(
            "(async () => {
              const { Screens } = await import('./screens.js'), { SettingsMenu } = await import('./menu.js'), { Settings } = await import('./settings.js');
              let paints = 0; const box = document.body.appendChild(document.createElement('div'));
              const place = { views: {}, paint: () => { paints++; } }, tabs = [{ id: 'a', name: 'A', icon: 'bag', draw: page => page.append(document.createElement('button')) }];
              const it = new Screens(box, { tabs, place }), frame = () => new Promise(done => requestAnimationFrame(done));
              it.open(); it.open(); it.open(); it.shut(); it.open(); it.shut(); it.open(); await frame(); await frame(); paints = 0; for (let i = 0; i < 5; i++) await frame();
              const many = paints; it.root.style.display = 'none'; await frame(); paints = 0; await frame(); await frame(); const folded = paints;
              it.root.style.display = ''; await frame(); await frame(); const again = paints > 0;
              const menu = new SettingsMenu(box, new Settings([{ id: 'x', group: 'g', name: 'X', form: 'switch', value: true }], { store: null, page: null })); menu.open(); await new Promise(done => queueMicrotask(done));
              const isThere = menu.root.contains(document.activeElement); menu.remove(); it.remove(); box.remove();
              return [many, folded, again, isThere].join();
            })()",
        )
        .unwrap();
    assert_eq!(told.trim_matches('"'), "5,0,true,true");
}

#[test]
fn a_background_that_moves_is_no_mistake_and_goes_on_after_the_look() {
    let folder = page(
        "<b style='left:40px;top:320px;width:300px;font:16px sans-serif'>Score&emsp;&emsp;&emsp;&emsp;&emsp;&emsp;12</b>
         <script>let turn = 0; const pen = document.querySelector('canvas').getContext('2d');
         (function draw() { window.seen = ++turn; pen.fillStyle = `rgb(${[0, 1, 2].map(() => (turn % 7) * 16)})`; pen.fillRect(0, 0, 64, 64); requestAnimationFrame(draw); })();</script>",
    );
    let game = WebGame::open(Path::to_str(folder.path()).unwrap(), &phone()).unwrap();
    let report = play(&game, "hud");
    assert!(report.is_clean(), "{:?}", report.failed);
    let goes = "(async () => { const was = window.seen; for (let i = 0; i < 3; i++) await new Promise(requestAnimationFrame); return was !== window.seen; })()";
    assert_eq!(game.eval(goes).unwrap(), "true");
}

/// Games with a world and screens of their own, that must be read on a phone held both ways; the bots below play on a
/// wide screen. One test for each, because pictures in 3D take long without a graphics card.
fn reads_well(genre: &str, look: &str, is_upright: bool, walk: &str) {
    let (screen, width, height) = if is_upright {
        ("phone", 390, 844)
    } else {
        ("sideways", 844, 390)
    };
    let folder = made(&[
        genre,
        "--screen",
        screen,
        "--look",
        look,
        "--language",
        "id",
    ]);
    let report = play(&opened(&folder, width, height), walk);
    assert!(report.is_clean(), "{:?} {:?}", report.failed, report.errors);
}

const FEAR: &str = "step:90 hud layout press:KeyI step:1 press:ArrowRight press:Enter step:1 wait:200 hud layout press:KeyE step:1 wait:200 hud layout press:Escape step:1 press:KeyE step:2 wait:200 hud layout";
const CRIME: &str = "step:90 hud layout press:KeyI step:1 wait:200 hud layout press:Enter step:1 wait:200 hud layout press:Escape step:1 press:ArrowDown step:1 press:Enter step:1 wait:200 hud layout";
const WAR: &str = "step:90 hud layout press:KeyI step:1 wait:200 hud layout press:KeyE step:1 wait:900 hud layout press:KeyE step:1 wait:900 hud layout";

#[test]
fn a_game_of_fear_can_be_read_upright() {
    reads_well("horror", "ash", true, FEAR);
}

#[test]
fn a_game_of_fear_can_be_read_sideways() {
    reads_well("horror", "ash", false, FEAR);
}

#[test]
fn a_game_of_crime_can_be_read_upright() {
    reads_well("gta", "neon", true, CRIME);
}

#[test]
fn a_game_of_crime_can_be_read_sideways() {
    reads_well("gta", "neon", false, CRIME);
}

#[test]
fn a_game_of_war_can_be_read_upright() {
    reads_well("rf online", "tactical", true, WAR);
}

#[test]
fn a_game_of_war_can_be_read_sideways() {
    reads_well("rf online", "tactical", false, WAR);
}

fn played(genre: &str, script: &str, bot: &str) -> Report {
    let folder = made(&[genre]);
    let game = opened(&folder, 1280, 720);
    let script = parse_with_bot(script, Some(bot)).unwrap();
    game.play(&script).unwrap().0
}

#[test]
fn the_house_has_a_way_out() {
    let report = played(
        "horror",
        "step:20 bot:9000",
        include_str!("../kit/bots/fright.js"),
    );
    assert_eq!(
        (&report.state["end"], report.errors.len()),
        (&"out".into(), 0),
        "{}",
        report.state
    );
}

#[test]
fn a_parcel_can_be_brought_in_time() {
    let script = "step:20 press:KeyI step:1 press:Enter step:1 press:ArrowDown step:1 press:Enter step:1 press:Escape step:1 press:Escape step:1 bot:3600";
    let report = played(
        "open world crime",
        script,
        include_str!("../kit/bots/joyride.js"),
    );
    assert!(
        report.state["money"].as_u64().unwrap() >= 1600,
        "{}",
        report.state
    );
}

#[test]
fn a_hero_or_a_place_is_refused_where_there_is_no_bag() {
    let folder = TempDir::new().unwrap();
    let said = Command::new(env!("CARGO_BIN_EXE_game-mcp"))
        .args(["hud", "horror", "--place", "camp", "--folder"])
        .arg(folder.path())
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&said.stderr).contains("a game with a bag"));
}
