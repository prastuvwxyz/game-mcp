/**
 * What the player wants ("jump"), from keys, a gamepad and buttons on the screen.
 *
 *     const input = new Input({ left: ['ArrowLeft', 'KeyA', 'pad:left'], jump: ['Space', 'pad:a'] });
 *     addEventListener('keydown', e => { if (!e.repeat) input.key(e.code, true); });
 *     addEventListener('keyup', e => input.key(e.code, false));
 *     addEventListener('blur', () => input.clear());
 *     // in every step of the rules:
 *     input.read();
 *     const { x, y } = input.stick('left');
 *     if (input.pressed('jump')) …          // went down since the last step
 *     if (input.held('jump')) …
 *     input.end();
 *
 * Buttons have the names of an Xbox gamepad; `pad:a` is always the lowest of the four, whatever is printed on it.
 */
export const BUTTONS = ['a', 'b', 'x', 'y', 'lb', 'rb', 'lt', 'rt', 'back', 'start', 'ls', 'rs', 'up', 'down', 'left', 'right', 'home'];

export class Input {
  down = new Set();
  hit = new Set();
  /** 'keys' or 'pad': what was used last, so the screen can say "Space" or "A". */
  used = 'keys';
  #axes = [0, 0, 0, 0];

  /** `dead`: so far from the middle a stick says nothing; an old one never rests at 0. */
  constructor(actions, { dead = 0.2 } = {}) { this.actions = structuredClone(actions); this.dead = dead; }

  /** Any code: a key's, or a name of your own for a button on the screen. */
  key(code, on) {
    if (!on) { this.down.delete(code); return; }
    this.down.add(code); this.hit.add(code); this.used = 'keys';
  }

  /** Once in every step, before anything asks: the gamepad tells nothing by itself. */
  read() {
    const pad = [...(navigator.getGamepads?.() ?? [])].find(it => it?.connected && it.mapping === 'standard');
    this.#axes = pad ? [...pad.axes] : [0, 0, 0, 0];
    BUTTONS.forEach((name, i) => {
      const code = `pad:${name}`, on = (pad?.buttons[i]?.value ?? 0) > 0.5;
      if (on && !this.down.has(code)) { this.hit.add(code); this.used = 'pad'; }
      if (on) this.down.add(code); else this.down.delete(code);
    });
    if (this.#far(0) || this.#far(1)) this.used = 'pad';
  }

  held(action) { return this.actions[action].some(code => this.down.has(code)); }
  pressed(action) { return this.actions[action].some(code => this.hit.has(code)); }

  /** `left` or `right`: `{ x, y }`, down is positive, never longer than 1. From the edge of the dead middle it begins at 0, so slow walking works. */
  stick(side) {
    const at = side === 'left' ? 0 : 1, far = this.#far(at);
    if (!far) return { x: 0, y: 0 };
    const scale = Math.min(1, (far - this.dead) / (0.95 - this.dead)) / far;
    return { x: this.#axes[at * 2] * scale, y: this.#axes[at * 2 + 1] * scale };
  }
  #far(at) { const far = Math.hypot(this.#axes[at * 2], this.#axes[at * 2 + 1]); return far > this.dead ? far : 0; }

  /** After every step. */
  end() { this.hit.clear(); }
  /** The window lost the player: nothing is held any more. */
  clear() { this.down.clear(); this.hit.clear(); }

  /** The player chooses another key. It is taken from the action that had it. Save `actions` to keep it. */
  bind(action, codes) {
    for (const name of Object.keys(this.actions)) this.actions[name] = this.actions[name].filter(code => !codes.includes(code));
    this.actions[action] = [...codes];
  }
}
