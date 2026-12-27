// What a blow shows, by its weight, on any 2D canvas. The rules of the fight are in kit/web/fight.js; nothing here changes them.
// Times in seconds, lengths in pixels of a figure 230 high; pass `size` to draw larger. All start in the same step as the blow.

/**
 * One line for each level of kit/web/fight.js: light, middle, heavy, the last of a combo. Two to four things are read at once, so a
 * light blow has few, and the large ones stay rare. `squash` is how much wider the victim gets, `split` how far its colours part.
 */
export const WEIGHTS = [
  { shiver: 3, white: 0.05, squash: 0.10, cut: 110, sparks: 8, ring: 0, focus: 0, split: 0, zoom: 0.015, shake: 0.2, dim: 0 },
  { shiver: 4, white: 0.07, squash: 0.16, cut: 130, sparks: 12, ring: 64, focus: 0, split: 0, zoom: 0.03, shake: 0.3, dim: 0 },
  { shiver: 5, white: 0.1, squash: 0.22, cut: 150, sparks: 16, ring: 90, focus: 14, split: 8, zoom: 0.06, shake: 0.5, dim: 0 },
  { shiver: 6, white: 0.1, squash: 0.3, cut: 190, sparks: 24, ring: 126, focus: 14, split: 12, zoom: 0.1, shake: 0.6, dim: 0.55 },
];

/** At most three bright flashes in one second: more can harm people. Ask before the whole screen changes. `on = false` for those who want none. */
export class Flashes {
  on = true; #at = [];
  ask(now) {
    this.#at = this.#at.filter(t => now - t < 1);
    if (!this.on || this.#at.length >= 3) return false;
    this.#at.push(now);
    return true;
  }
}

/** Size of a damage number: 0.4, over 1.35, to 1. Gone after 0.73. */
export const pop = age => (age < 0.08 ? 0.4 + 0.95 * (age / 0.08) : age < 0.2 ? 1.35 - 0.35 * ((age - 0.08) / 0.12) : 1);

/** Quick in, slow out: strength of anything with a life, from 1 to 0. */
export const fade = (age, life, hold = 0.2) => Math.max(0, Math.min(1, (1 - age / life) / (1 - hold)));

/** Sign of a blow on the ground, `share` 0 to 1 of the time that is left to leave: it fills up, its edge blinks faster, and is still just before it lands. */
export function warn(g, x, y, wide, share, colour = '255,80,40') {
  const flat = wide * 0.2, still = share > 0.86, on = still || Math.sin(share * share * 60) > -0.2;
  g.save(); g.translate(x, y);
  g.fillStyle = `rgba(${colour},.16)`; g.beginPath(); g.ellipse(0, 0, wide, flat, 0, 0, 7); g.fill();
  g.fillStyle = `rgba(${colour},.34)`; g.beginPath(); g.ellipse(0, 0, wide * share, flat * share, 0, 0, 7); g.fill();
  if (on) { g.strokeStyle = `rgba(${colour},${still ? 1 : 0.8})`; g.lineWidth = still ? 5 : 3; g.beginPath(); g.ellipse(0, 0, wide, flat, 0, 0, 7); g.stroke(); }
  g.restore();
}
