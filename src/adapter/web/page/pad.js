// The gamepad: one that a script or a tape holds, or a person's, which is looked at once a frame.
// Runs inside the function that page.js closes.

const NO_PADS = [null, null, null, null];

function newPads() {
  const real = navigator.getGamepads?.bind(navigator) ?? (() => []);
  /** What the game sees. `null`: nobody has touched it, and the browser answers. */
  let seen = null, last = '[]';
  const pressed = new Set();
  const button = value => ({ pressed: value > 0.5, touched: value > 0, value });

  /** `list`: for each gamepad `{ index, buttons: [0 to 1], axes: [-1 to 1] }`. */
  function set(list) {
    const before = seen ?? NO_PADS;
    seen = NO_PADS.map((none, index) => {
      const pad = list.find(it => it.index === index);
      return pad ? { id: 'Standard gamepad (STANDARD GAMEPAD)', index, connected: true, mapping: 'standard', timestamp: performance.now(), buttons: pad.buttons.map(button), axes: [...pad.axes] } : none;
    });
    navigator.getGamepads = () => seen;
    seen.forEach((pad, i) => {
      if (Boolean(pad) !== Boolean(before[i])) dispatchEvent(Object.assign(new Event(pad ? 'gamepadconnected' : 'gamepaddisconnected'), { gamepad: pad ?? before[i] }));
    });
  }
  /** Changes the first gamepad, which is plugged in when it is needed first. */
  function change(run) {
    const now = seen?.[0], pad = { index: 0, buttons: now?.buttons.map(it => it.value) ?? Array(17).fill(0), axes: now?.axes ?? [0, 0, 0, 0] };
    run(pad);
    set([pad]);
  }
  const hold = (index, on) => change(pad => { pad.buttons[index] = on ? 1 : 0; });

  return {
    set,
    hold,
    press(index) { hold(index, true); pressed.add(index); },
    stick: (side, x, y) => change(pad => pad.axes.splice(side * 2, 2, x, y)),
    isPressed: () => pressed.size > 0,
    /** After one step what was only pressed goes up again. */
    release() { for (const index of pressed) hold(index, false); pressed.clear(); },
    /** While recording: what a person's gamepads say, when it is not what they said before. The game sees the same, rounded, for the whole frame. */
    look() {
      const round = value => Math.round(value * 100) / 100;
      const list = [...real()].filter(Boolean).map(pad => ({ index: pad.index, buttons: pad.buttons.map(it => round(it.value)), axes: pad.axes.map(round) }));
      const text = JSON.stringify(list);
      if (text === last) return null;
      last = text;
      set(list);
      return list;
    },
  };
}
