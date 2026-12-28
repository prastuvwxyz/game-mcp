// What hits what, as data: a weapon has a swing and a voice of its own, a material a body and a tail. A new weapon sounds
// on every material at once, and a new material under every weapon. Plays through sound.js. No dependencies.
// The names are piles of recordings; `game-mcp guide sound` says what belongs in each.

const p = (pile, more = {}) => ({ pile, ...more });

/** `way`: a blade cuts, a point stabs, a club is blunt. `size` 1 is a sword. `rings`: a soft body swallows this part. */
export const WEAPONS = {
  sword: { way: 'cut', swing: [p('swish'), p('blade-swing', { loud: 0.55 })], contact: [p('clash', { loud: 0.7, rings: true }), p('slice', { loud: 0.6 })] },
  greatsword: { way: 'cut', size: 1.45, swing: [p('heavy-swing'), p('blade-swing', { loud: 0.5, size: 1.3 })], contact: [p('clash', { loud: 0.8, size: 1.3, rings: true }), p('slice', { loud: 0.6, size: 1.25 })],
    on: { flesh: [p('slice', { loud: 0.75, size: 1.05 }), p('clash', { loud: 0.45, rings: true }), p('bone', { loud: 0.35, chance: 0.5, late: 0.015 })] } },
  dagger: { way: 'stab', size: 0.8, swing: [p('swish', { size: 0.75, loud: 0.7 })], contact: [p('slice', { size: 0.75, loud: 0.75 }), p('point', { size: 0.8, loud: 0.35, rings: true })] },
  spear: { way: 'stab', size: 1.1, swing: [p('stick-swing', { size: 0.85, loud: 0.9 })], contact: [p('point', { loud: 0.6, rings: true }), p('slice', { loud: 0.45 }), p('stick', { loud: 0.3, late: 0.02 })] },
  axe: { way: 'cut', size: 1.4, swing: [p('heavy-swing')], contact: [p('axe', { loud: 0.85 }), p('slice', { size: 1.4, loud: 0.4 })] },
  hammer: { way: 'blunt', size: 1.7, swing: [p('heavy-swing', { size: 1.25 })], contact: [p('hammer', { loud: 0.95 })] },
  staff: { way: 'blunt', swing: [p('stick-swing')], contact: [p('stick', { loud: 0.8 })] },
  bat: { way: 'blunt', size: 1.25, swing: [p('heavy-swing', { size: 0.95 })], contact: [p('wood-crack', { loud: 0.95 }), p('stick', { size: 0.8, loud: 0.4 })] },
  metalBat: { way: 'blunt', size: 1.2, swing: [p('heavy-swing', { size: 0.9 })], contact: [p('pan', { loud: 0.75, size: 0.9 })] },
  whip: { way: 'cut', size: 0.8, swing: [p('whip-swing')], contact: [p('whip')] },
  fist: { way: 'blunt', size: 0.9, swing: [p('swish', { loud: 0.6, size: 1.2 })], contact: [p('punch', { loud: 0.7 })] },
  claw: { way: 'cut', size: 0.85, swing: [p('swish', { size: 0.85 })], contact: [p('claw', { loud: 0.8 })] },
  shield: { way: 'blunt', size: 1.35, swing: [p('heavy-swing', { loud: 0.6 })], contact: [p('shield', { loud: 0.9 })] },
  arrow: { way: 'stab', size: 0.9, swing: [p('bow', { loud: 1.5 }), p('arrow-pass', { late: 0.17, loud: 0.55 })], contact: [p('point', { size: 0.85, loud: 0.3 }), p('stick', { size: 0.75, loud: 0.4 })] },
};

/** `soft` 0 is stone, 1 mud. The part that is missing (`stab`) is taken from `cut`. */
export const MATERIALS = {
  flesh: { soft: 0.9, cut: [p('flesh-cut'), p('thud', { loud: 0.3, from: 0.5 })], stab: [p('flesh-stab'), p('flesh-cut', { loud: 0.35, size: 0.8 })], blunt: [p('flesh-blunt')], tail: [p('flesh-tail', { late: 0.05, loud: 0.2, chance: 0.7, from: 0.5 })] },
  armour: { cut: [p('armour')], blunt: [p('armour', { size: 1.2 }), p('thud', { loud: 0.6 })], tail: [p('chain', { late: 0.04, loud: 0.28 })] },
  bone: { soft: 0.3, cut: [p('bone', { size: 0.9 })], blunt: [p('bone'), p('thud', { loud: 0.4 })] },
  wood: { soft: 0.35, cut: [p('wood-cut'), p('wood', { loud: 0.5 })], blunt: [p('wood')], tail: [p('splinters', { late: 0.06, loud: 0.25, from: 0.6, chance: 0.7 })] },
  stone: { cut: [p('stone')], blunt: [p('stone', { size: 1.25 }), p('thud', { loud: 0.6 })], tail: [p('rubble', { late: 0.05, loud: 0.3, from: 0.4 })] },
  shield: { cut: [p('block')], blunt: [p('block', { size: 1.15 }), p('thud', { loud: 0.4 })] },
  ice: { cut: [p('ice')], blunt: [p('ice', { size: 1.15 })], tail: [p('ice-shards', { late: 0.05, loud: 0.45 })] },
  glass: { cut: [p('glass')], blunt: [p('glass', { size: 1.1 })], tail: [p('glass-shards', { late: 0.07, loud: 0.5 })] },
  soil: { soft: 0.85, cut: [p('soil', { loud: 0.9 }), p('thud', { loud: 0.5 })], blunt: [p('thud', { size: 1.15 }), p('soil', { size: 1.25, loud: 0.8 })], tail: [p('gravel', { late: 0.06, loud: 0.25 })] },
  mud: { soft: 1, cut: [p('mud')], blunt: [p('mud', { size: 1.15 }), p('thud', { loud: 0.6 })] },
  slime: { soft: 1, cut: [p('slime')], blunt: [p('slime', { size: 1.2 })], tail: [p('bubbles', { late: 0.09, loud: 0.4, chance: 0.8 })] },
};

/** The parts of one blow, for `choose` and `Sounds.play` in sound.js. Takes names or your own data. */
export function blow(weapon, material) {
  const arm = WEAPONS[weapon] ?? weapon, body = MATERIALS[material] ?? material, heavy = arm.size ?? 1, soft = body.soft ?? 0;
  return [
    ...(arm.on?.[material] ?? arm.contact ?? []).map(it => ({ ...it, loud: (it.loud ?? 1) * (it.rings ? 1 - 0.75 * soft : 1) })),
    ...(body[arm.way] ?? body.cut).map(it => ({ ...it, size: (it.size ?? 1) * (0.85 + 0.15 * heavy) })),
    ...(body.tail ?? []),
    ...(heavy > 1.2 ? [p('thud', { loud: 0.35 * heavy, size: heavy, from: 0.5 })] : []),
  ];
}

/**
 * Swing and blow, on time with the animation. `lands`: seconds from now until the blow (`model make` prints it for a clip).
 * `force` 0 to 1, `size` 1.3 a slow swing: `swings` tells both. A swing that hits nothing: leave `material` out. The rest goes
 * to `Sounds.play`, such as what `heard` in mixer.js gives. Returns what was chosen, once it plays.
 */
export function strike(sounds, weapon, material, { lands = 0.16, force = 0.8, size = 1, loud = 1, ...where } = {}) {
  const arm = WEAPONS[weapon] ?? weapon, isShot = arm === WEAPONS.arrow;
  // The swing is loudest just before the blow; a bow, when it lets go.
  const swing = sounds.play(arm.swing.map(it => ({ ...it, size: (it.size ?? 1) * size })), { ...where, wait: isShot ? 0 : Math.max(0, lands - 0.05), force, loud: 0.42 * loud });
  return Promise.all([swing, material ? sounds.play(blow(weapon, material), { ...where, wait: lands, force, loud }) : []]).then(all => all.flat());
}

/**
 * The swings in an animation. `tips`: the end of the weapon in each step, { x, y, z } in metres. Measure once for each clip.
 * Drawing back is a swing too: take the one nearest to the blow. Returns [{ at, force, size }]: the second at which it is fastest, 0 to 1 how hard, and a size for the parts: a slow swing sounds deep.
 */
export function swings(tips, dt, { slow = 5, fast = 40, over = 0.1 } = {}) {
  // A game leaps half a turn in one picture: what counts is the way within a tenth of a second.
  const way = tips.map((it, i) => i ? Math.hypot(it.x - tips[i - 1].x, it.y - tips[i - 1].y, it.z - tips[i - 1].z) : 0), half = Math.max(0, Math.round(over / dt / 2)), found = [];
  const speed = way.map((_, i) => way.slice(Math.max(0, i - half), i + half + 1).reduce((sum, it) => sum + it, 0) / ((2 * half + 1) * dt));
  for (let i = 1; i < speed.length; i++) {
    if (speed[i] < slow) continue;
    const from = i; let top = i; for (; i < speed.length && speed[i] >= slow; i++) if (speed[i] > speed[top]) top = i;
    const force = Math.min(1, (speed[top] - slow) / (fast - slow));
    let quick = from; for (let k = Math.max(from, top - half); k <= Math.min(i - 1, top + half); k++) if (way[k] > way[quick]) quick = k;
    found.push({ at: (quick - 0.5) * dt, force: 0.25 + 0.75 * force, size: 1.3 - 0.45 * force });
  }
  return found;
}
