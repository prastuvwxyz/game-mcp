// Guns, spells, steps, creatures and the menu as data, and the cues that play them in time. For sound.js; blows are in blows.js.
// The names are piles of recordings. One that is missing is left out, so begin with a few.

const p = (pile, more = {}) => ({ pile, ...more });
const low = (loud, size = 1) => p('thud', { loud, size }), shell = p('shell', { late: 0.42, loud: 0.16, chance: 0.9 });

/** `gap`: seconds between two shots while the trigger is held. `tail`: the echo of the place, once: the next shot cuts it. `after`: the hand, `late` seconds later. */
export const GUNS = {
  pistol: { shot: [p('pistol', { loud: 1.6 }), shell], tail: [p('pistol-tail', { loud: 0.4 })], gap: 0.2 }, revolver: { shot: [p('revolver', { loud: 1.4 }), low(0.6, 1.15)], gap: 0.35 },
  smg: { shot: [p('smg', { loud: 1.5 }), low(0.35, 0.9), shell], gap: 0.082 }, rifle: { shot: [p('rifle', { loud: 1.6 }), shell], tail: [p('rifle-tail', { loud: 0.5 })], gap: 0.105 },
  sniper: { shot: [p('sniper', { loud: 1.4 })], tail: [p('rifle-tail', { loud: 0.8, size: 1.3 })], after: [0.55, [p('gun-rack', { loud: 0.45 })]], gap: 1.4 }, lever: { shot: [p('lever-gun'), low(0.7, 1.15)], gap: 0.9 }, shotgun: { shot: [p('shotgun')], tail: [p('rifle-tail', { loud: 0.45, size: 1.15 })], after: [0.38, [p('gun-rack', { loud: 0.55 })]], gap: 0.9 },
  silenced: { shot: [p('silenced'), p('gun-click', { loud: 0.45, late: 0.04 }), shell], gap: 0.2 }, cannon: { shot: [p('cannon'), low(0.9, 1.5)], gap: 2 },
  laser: { shot: [p('laser')], gap: 0.16 }, plasma: { shot: [p('plasma'), low(0.35)], gap: 0.3 },
};
/** Out, in, and ready: [second, parts]. */
export const RELOAD = [[0, [p('gun-click', { loud: 0.8 })]], [0.32, [p('gun-rack', { loud: 0.9 })]], [0.92, [p('gun-click', { loud: 0.9 }), p('point', { loud: 0.2 })]]];

/** Three moments each: it is cast, it flies, it hits. The hit is the loudest. A cast swells for 0.28 s and is loudest when it leaves the hand. */
const spell = (name, more = {}) => ({ cast: [p(`${name}-cast`, { loud: 0.4 })], fly: [p(`${name}-fly`, { loud: 0.3 })], hit: [p(`${name}-hit`, { loud: 1.3 }), p(`${name}-more`, { loud: 0.5, late: 0.02, chance: 0.75 })], ...more });
const still = name => spell(name, { fly: [] }); // it appears where it works
export const SPELLS = {
  fire: spell('fire'), ice: spell('ice'), lightning: spell('lightning'), water: spell('water'), wind: spell('wind'), earth: spell('earth'), light: spell('light'), dark: spell('dark'),
  heal: still('heal'), poison: still('poison'), arcane: still('arcane'), barrier: still('barrier'), teleport: still('teleport'), drain: still('drain'),
};

/** What a foot does on each ground: `step`, and `more` that a run or a landing adds. */
export const GROUNDS = {
  grass: { step: [p('step-grass')], more: [p('step-soil', { loud: 0.4 })] }, soil: { step: [p('step-soil')] }, sand: { step: [p('step-sand')] }, snow: { step: [p('step-snow')] }, stone: { step: [p('step-stone')] },
  wood: { step: [p('step-wood')], more: [p('creak', { loud: 0.3, chance: 0.12 })] }, metal: { step: [p('step-metal')] }, mud: { step: [p('mud', { loud: 0.8 })] }, water: { step: [p('step-water')], more: [p('water-more', { loud: 0.35, size: 0.8 })] },
};
/** What moves along with the body. */
export const WEAR = { bare: [], cloth: [p('cloth', { loud: 0.3, late: 0.02 })], leather: [p('leather', { loud: 0.35, late: 0.02 })], armour: [p('chain', { loud: 0.4, late: 0.015 }), p('cloth', { loud: 0.2 })] };

/** A voice for each thing it does; `size` makes a giant out of a wolf. */
const voice = (name, size = 1) => Object.fromEntries(['idle', 'attack', 'hurt', 'death'].map(does => [does, [p(`${name}-${does}`, { size, loud: 0.75 }), ...(does === 'death' ? [p('body-fall', { late: 0.35, size, loud: 0.8 })] : [])]]));
export const CREATURES = { beast: voice('beast'), giant: voice('beast', 1.6), undead: voice('undead'), slime: voice('slime', 1), bug: voice('bug'), man: voice('man'), woman: voice('woman') };

export const MENU = { move: [p('menu-move', { loud: 0.5 })], choose: [p('menu-choose')], back: [p('menu-choose', { size: 1.25, loud: 0.7 })], refuse: [p('menu-refuse')], coin: [p('coin')], level: [p('level-up')] };

/** Shots in a row. `where` is what `heard` in mixer.js gives. Returns { seconds, playing }. */
export function shoot(sounds, gun, { shots = 1, wait = 0.03, ...where } = {}) {
  const it = GUNS[gun] ?? gun;
  const last = wait + (shots - 1) * it.gap, as = `tail of ${gun}`;
  const all = Array.from({ length: shots }, (_, i) => sounds.play(it.shot, { ...where, wait: wait + i * it.gap, force: 0.9 + 0.1 * Math.random() }));
  if (it.tail) { sounds.quiet(as, 0.04); all.push(sounds.play(it.tail, { ...where, wait: last, force: 1, as })); }
  if (it.after) all.push(sounds.play(it.after[1], { ...where, wait: last + it.after[0] }));
  return { seconds: shots * it.gap, playing: Promise.all(all).then(it => it.flat()) };
}
/** `faster` 1.3 for a quick hand. Another weapon in the hand: `sounds.quiet('reload', 0.05)`. Returns the seconds until it can shoot. */
export function reload(sounds, { faster = 1, ...where } = {}) {
  for (const [at, parts] of RELOAD) sounds.play(parts, { as: 'reload', ...where, wait: 0.03 + at / faster });
  return 1.1 / faster;
}
const CAST = 0.28; // where a cast is loudest in its clip; all others at 0.03
/**
 * One moment of a spell: 'cast', 'fly' or 'hit'. `wait` for a cast: seconds until it leaves the hand. `as`: a name for this one;
 * its hit silences what flew. The game says when: a wall may come sooner than the enemy.
 */
export function spellAt(sounds, name, moment, { as, wait = moment === 'cast' ? 0.33 : 0, ...where } = {}) {
  if (moment === 'hit' && as) sounds.quiet(as, 0.05);
  return sounds.play((SPELLS[name] ?? name)[moment], { force: moment === 'hit' ? 1 : 0.8, ...where, wait: moment === 'cast' ? Math.max(0, wait - CAST + 0.03) : wait, ...(moment === 'fly' && { as }) });
}

/** `pace` 0 sneaks, 0.4 walks, 1 runs or lands from a jump. Call it when a foot touches the ground, not on a timer. */
export function footstep(sounds, ground, { pace = 0.4, wear = 'leather', loud = 1, ...where } = {}) {
  const it = GROUNDS[ground] ?? ground, force = 0.15 + 0.75 * pace;
  return sounds.play([...it.step, ...(pace > 0.7 ? it.more ?? [] : []), ...(pace > 0.1 ? WEAR[wear] ?? wear : [])], { wait: 0, force, ...where, loud: 0.8 * loud });
}
export const cry = (sounds, who, does, where = {}) => sounds.play((CREATURES[who] ?? who)[does], { wait: 0.03, ...where });
export const menu = (sounds, what) => sounds.play(MENU[what], { bus: 'menu' });
