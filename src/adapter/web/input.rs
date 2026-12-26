//! Fingers, mouse and keys, as Chrome sends them.

use anyhow::{Context, Result};
use headless_chrome::protocol::cdp::{Emulation, Input};
use serde_json::json;

pub(super) use Input::{
    DispatchMouseEventTypeOption as Mouse, DispatchTouchEventTypeOption as Touch,
};

use super::WebGame;
use super::keys::{self, Key};

/// How many steps a drag takes, so the game sees the pointer travel.
const DRAG_STEPS: u32 = 10;

impl WebGame {
    /// With a finger on a touch screen, else with the mouse.
    pub(super) fn tap(&self, at: (f64, f64)) -> Result<()> {
        if !self.touch.get() {
            for (what, down) in [
                (Mouse::MouseMoved, false),
                (Mouse::MousePressed, true),
                (Mouse::MouseReleased, false),
            ] {
                self.pointer(what, at, down, 0.0)?;
            }
            return Ok(());
        }
        // A number no script can use, so a finger that holds a stick stays where it is.
        const TAPPING: u32 = 11;
        self.fingers.borrow_mut().insert(TAPPING, at);
        self.fingers_changed(Touch::TouchStart)?;
        self.lift(TAPPING)
    }

    pub(super) fn lift(&self, finger: u32) -> Result<()> {
        let at = self.fingers.borrow_mut().remove(&finger).with_context(|| {
            format!("finger {finger} is not down; use touch:{finger},<x>,<y> first")
        })?;
        // Its documentation says otherwise, but Chrome lifts the fingers that are named here.
        self.send_touch(Touch::TouchEnd, &[(finger, at)])
    }

    pub(super) fn fingers_changed(&self, what: Touch) -> Result<()> {
        let fingers: Vec<_> = self
            .fingers
            .borrow()
            .iter()
            .map(|(finger, at)| (*finger, *at))
            .collect();
        self.send_touch(what, &fingers)
    }

    pub(super) fn send_touch(&self, what: Touch, fingers: &[(u32, (f64, f64))]) -> Result<()> {
        let touch_points = fingers
            .iter()
            .map(|(finger, (x, y))| Input::TouchPoint {
                x: *x,
                y: *y,
                id: Some(f64::from(*finger)),
                radius_x: None,
                radius_y: None,
                rotation_angle: None,
                force: None,
                tangential_pressure: None,
                tilt_x: None,
                tilt_y: None,
                twist: None,
            })
            .collect();
        let kind = match what {
            Touch::TouchStart => "touchstart",
            Touch::TouchMove => "touchmove",
            Touch::TouchEnd => "touchend",
            Touch::TouchCancel => "touchcancel",
        };
        self.until_seen(kind, || {
            self.page.call(Input::DispatchTouchEvent {
                Type: what,
                touch_points,
                modifiers: None,
                timestamp: None,
            })?;
            Ok(())
        })
    }

    /// Sends something, and waits until the page has got the event `kind` of it.
    pub(super) fn until_seen(&self, kind: &str, send: impl FnOnce() -> Result<()>) -> Result<()> {
        self.evaluate(&format!("__gameMcp.expectInput('{kind}')"))?;
        send()?;
        self.evaluate("__gameMcp.inputSeen()")?;
        Ok(())
    }

    pub(super) fn touch_screen(&self) -> Result<()> {
        if !self.touch.replace(true) {
            self.page.call(Emulation::SetTouchEmulationEnabled {
                enabled: true,
                max_touch_points: Some(5),
            })?;
        }
        Ok(())
    }

    pub(super) fn write(&self, text: &str) -> Result<()> {
        if self.evaluate("__gameMcp.canType()")? == true {
            self.page.call(Input::InsertText {
                text: text.to_owned(),
            })?;
            return Ok(());
        }
        text.chars().try_for_each(|letter| {
            let key = keys::writes(letter).with_context(|| {
                format!(
                    "no field has the cursor, and no key writes {letter:?}; click a field first"
                )
            })?;
            self.key(&key, true)?;
            self.key(&key, false)
        })
    }

    pub(super) fn press(&self, code: &str) -> Result<()> {
        if self.hooked()? {
            return self.hook(&format!("press({})", json!(code)));
        }
        let key = keys::find(code)?;
        self.key(&key, true)?;
        self.pressed.borrow_mut().push(key);
        Ok(())
    }

    pub(super) fn hold(&self, code: &str, down: bool) -> Result<()> {
        if self.hooked()? {
            return self.hook(&format!("hold({}, {down})", json!(code)));
        }
        self.key(&keys::find(code)?, down)
    }

    pub(super) fn change_keys(&self, before: &[Key], after: &[Key]) -> Result<()> {
        let missing = |from: &[Key], key: &Key| !from.iter().any(|it| it.code == key.code);
        for key in before.iter().filter(|key| missing(after, key)) {
            self.key(key, false)?;
        }
        for key in after.iter().filter(|key| missing(before, key)) {
            self.key(key, true)?;
        }
        Ok(())
    }

    pub(super) fn drag(&self, from: (f64, f64), to: (f64, f64)) -> Result<()> {
        self.pointer(Mouse::MouseMoved, from, false, 0.0)?;
        self.pointer(Mouse::MousePressed, from, true, 0.0)?;
        for i in 1..=DRAG_STEPS {
            let part = f64::from(i) / f64::from(DRAG_STEPS);
            let at = (
                from.0 + (to.0 - from.0) * part,
                from.1 + (to.1 - from.1) * part,
            );
            self.pointer(Mouse::MouseMoved, at, true, 0.0)?;
            self.step(1)?;
        }
        self.pointer(Mouse::MouseReleased, to, false, 0.0)
    }

    pub(super) fn key(&self, key: &Key, down: bool) -> Result<()> {
        // A key that writes a character needs its text, or a text field ignores it.
        let text = (down && key.key.chars().count() == 1).then(|| key.key.clone());
        self.page.call(Input::DispatchKeyEvent {
            Type: match (down, &text) {
                (false, _) => Input::DispatchKeyEventTypeOption::KeyUp,
                (true, Some(_)) => Input::DispatchKeyEventTypeOption::KeyDown,
                (true, None) => Input::DispatchKeyEventTypeOption::RawKeyDown,
            },
            code: Some(key.code.clone()),
            key: Some(key.key.clone()),
            windows_virtual_key_code: Some(key.number),
            native_virtual_key_code: Some(key.number),
            unmodified_text: text.clone(),
            text,
            modifiers: None,
            timestamp: None,
            key_identifier: None,
            auto_repeat: None,
            is_keypad: None,
            is_system_key: None,
            location: None,
            commands: None,
        })?;
        Ok(())
    }

    pub(super) fn pointer(&self, what: Mouse, at: (f64, f64), down: bool, turn: f64) -> Result<()> {
        let button = match what {
            Mouse::MousePressed | Mouse::MouseReleased => Input::MouseButton::Left,
            _ if down => Input::MouseButton::Left,
            _ => Input::MouseButton::None,
        };
        self.page.call(Input::DispatchMouseEvent {
            Type: what,
            x: at.0,
            y: at.1,
            button: Some(button),
            buttons: Some(u32::from(down)),
            click_count: Some(1),
            delta_x: Some(0.0),
            delta_y: Some(turn),
            modifiers: None,
            timestamp: None,
            force: None,
            tangential_pressure: None,
            tilt_x: None,
            tilt_y: None,
            twist: None,
            pointer_Type: None,
        })?;
        Ok(())
    }
}
