// Looking around with the mouse: a click on the picture keeps it inside, a menu lets it go, and Escape opens the menu.
//
//     const mouse = new Mouse(canvas, { move: (dx, dy) => { … }, isPlaying: () => game.scene === 'play', lost: () => open('settings') });
//     mouse.free();     // when a menu opens: or its cursor stays hidden and no button can be clicked
//     mouse.again();    // when it is shut
//     mouse.isIn        // a click now is a shot; otherwise it calls mouse.keep()

export class Mouse {
  #was = false;

  constructor(canvas, { move, isPlaying, lost = () => {} }) {
    this.canvas = canvas;
    document.addEventListener('mousemove', e => { if (this.isIn && isPlaying()) move(e.movementX, e.movementY); });
    // The first Escape only lets the mouse go: no key arrives. Another window in front does the same.
    document.addEventListener('pointerlockchange', () => { if (!this.isIn && isPlaying()) { this.#was = true; lost(); } });
  }
  get isIn() { return document.pointerLockElement === this.canvas; }
  /** A browser may say no, and some give no promise. */
  keep() { this.canvas.requestPointerLock?.()?.catch?.(() => {}); }
  free() { if (!this.isIn) return; this.#was = true; document.exitPointerLock(); }
  again() { if (this.#was) this.keep(); this.#was = false; }
}
