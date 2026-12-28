// How much the police want you: 0 to 5 stars. The rules only; the stars on the HUD are `stars` below.
//
//     const heat = new Heat();  heat.crime(1.2);  heat.step(dt, isSeen);   heat.stars, heat.isHidden, heat.calm (0 to 1)
//
// Seen, it stays. Out of sight it waits, then goes away star by star, and all at once when the search is given up.
const STEPS = [0, 1, 2.4, 4.4, 7, 10];

export class Heat {
  points = 0; unseen = 0; #late = 0; #last = 0;
  get stars() { return STEPS.findLastIndex(it => this.points >= it); }
  /** How long they look for you: longer with each star. */
  get search() { return 6 + this.stars * 3; }
  get isHidden() { return this.stars > 0 && this.unseen > 0.6; }
  get calm() { return this.stars ? Math.min(1, this.unseen / this.search) : 0; }

  /** A dent 0.3, a car taken 1, a police car rammed 1.5. Again and again within a second it counts once, as the worst of them. */
  crime(much, isWitnessed = true) { const more = much - (this.#late > 0 ? this.#last : 0); if (!isWitnessed || more <= 0) return; this.#late = 0.9; this.#last = much; this.points = Math.min(STEPS.at(-1), Math.max(this.points, much >= 1 && !this.stars ? 1 : 0) + more); this.unseen = 0; }
  step(dt, isSeen) {
    this.#late = Math.max(0, this.#late - dt); if (!this.stars) { this.points = Math.max(0, this.points - dt * 0.05); this.unseen = 0; return; }
    this.unseen = isSeen ? 0 : this.unseen + dt; if (this.unseen >= this.search) { this.points = 0; this.unseen = 0; }
  }
}

/** For kit/web/hud.js: `draw: { wanted: stars() }`, value { now, isHidden, calm }. Full: told by form, not by colour alone. Hidden, they go dark one by one. */
export const stars = (most = 5) => (el, { now, isHidden, calm }) => {
  if (!el.stars) { el.replaceChildren(); el.classList.add('widget', 'stars'); el.stars = Array.from({ length: most }, () => el.appendChild(document.createElement('i'))); el.setAttribute('role', 'img'); }
  const left = isHidden ? Math.ceil(now * (1 - calm)) : now; el.stars.forEach((it, i) => { it.className = i < left ? 'on' : i < now ? 'going' : ''; }); el.classList.toggle('hidden', isHidden); el.setAttribute('aria-label', `${now} / ${most}`);
};
