// The rules of a machine built from parts: each has a weight and wants power; the legs carry so much, the core gives so
// much. No picture here; the page is in bay.js, the machine itself in mechs.js.
//
//     const rig = { head: PARTS.visor, core: …, left: …, right: …, legs: …, back: … };   total(rig, 'armour')
//     refuse(rig, 'right', cannon)   // null, 'weight', 'power' or 'slot'
//
// A part: { id, slot, weight, power (what it uses; the core's is below zero), carry (legs), stats: { armour, damage, speed } }

export const SLOTS = ['head', 'core', 'left', 'right', 'legs', 'back'];
const own = rig => SLOTS.map(it => rig[it]).filter(Boolean);
export const total = (rig, stat) => own(rig).reduce((sum, it) => sum + (it.stats?.[stat] ?? 0), 0);
export const weight = rig => own(rig).reduce((sum, it) => sum + (it.slot === 'legs' ? 0 : it.weight), 0);
export const power = rig => own(rig).reduce((sum, it) => sum + Math.max(0, it.power), 0);
export const gives = rig => -Math.min(0, rig.core?.power ?? 0);
export const carries = rig => rig.legs?.carry ?? 0;
/** An arm fits on both sides. */
export const goes = (part, slot) => part.slot === slot || (part.slot === 'arm' && (slot === 'left' || slot === 'right'));
export const withPart = (rig, slot, part) => ({ ...rig, [slot]: part });

export function refuse(rig, slot, part) {
  if (!goes(part, slot)) return 'slot'; const next = withPart(rig, slot, part);
  return weight(next) > carries(next) ? 'weight' : power(next) > gives(next) ? 'power' : null;
}
export function fit(rig, slot, part) { const why = refuse(rig, slot, part); if (!why) rig[slot] = part; return why; }

/** A light machine is quick, a full one slow: from 1.15 down to 0.8. */
export const pace = rig => 1.15 - 0.35 * Math.min(1, weight(rig) / Math.max(1, carries(rig)));
/** What the change does, the largest first: [{ stat, now, then, by }]. Weight and power are told apart, they are costs. */
export function changes(rig, slot, part, stats = ['armour', 'damage', 'speed', 'range']) {
  const next = withPart(rig, slot, part); return stats.map(stat => ({ stat, now: total(rig, stat), then: total(next, stat) })).map(it => ({ ...it, by: it.then - it.now })).sort((a, b) => Math.abs(b.by) - Math.abs(a.by));
}
