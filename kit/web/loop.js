// The heart of a game: its rules go in steps of 1/60 second, whatever the screen shows, 60, 90 or 144 pictures a second.
//
//     loop(steps => game.step(steps));      // 1 for each picture on most screens; 0 or 1 on a quick one, 2 on a slow one
//
// One step for each picture instead makes a game twice as fast on a phone with 120 Hz.

/** Counts the steps that are due. `most`: after a pause the game goes on, it does not run after the clock. */
export function due(most = 4) {
  let last = null, late = 0;
  return now => {
    const gone = last === null ? 1 / 60 : (now - last) / 1000; last = now;
    late += Math.abs(gone - 1 / 60) < 0.002 ? 1 / 60 : gone; // a screen of 60 Hz trembles a little: still one step each
    const steps = Math.floor(late * 60 + 1e-6); late = steps > most ? 0 : late - steps / 60; return Math.min(most, steps);
  };
}

export function loop(step) {
  const count = due(); requestAnimationFrame(function next(now) { const steps = count(now); if (steps) step(steps); requestAnimationFrame(next); });
}
