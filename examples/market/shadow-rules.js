// Shadow play: three fights with cards. No picture here; bots play it a thousand times in a test.
import { draw, resolver, roll, shuffle } from './cards.js';

const hit = (amount, to = 'foe') => ({ do: 'hit', to, amount }), guard = amount => ({ do: 'guard', to: 'me', amount }), put = (what, amount, to = 'foe') => ({ do: 'put', to, what, amount });

export const CARDS = {
  strike: { name: 'Strike', cost: 1, effects: [hit(6)] },
  shield: { name: 'Shield', cost: 1, effects: [guard(5)] },
  kick: { name: 'Kick', cost: 2, effects: [hit(11), put('weak', 2)] },
  spin: { name: 'Spin', cost: 1, effects: [hit(3), hit(3), hit(3)] },
  arrow: { name: 'Arrow', cost: 0, effects: [hit(4)] },
  torch: { name: 'Torch', cost: 1, effects: [put('burn', 4)] },
  leap: { name: 'Leap', cost: 1, effects: [guard(6), { do: 'draw', amount: 2 }] },
  mask: { name: 'Mask', cost: 2, effects: [put('strong', 2, 'me')] },
  thorns: { name: 'Thorns', cost: 1, effects: [put('thorns', 3, 'me')] },
  mountain: { name: 'Mountain', cost: 2, effects: [guard(14)] },
  tiger: { name: 'Tiger', cost: 2, effects: [hit(18)] },
  drum: { name: 'Drum', cost: 0, effects: [{ do: 'energy', amount: 1 }, { do: 'draw', amount: 1 }, { do: 'hurt', to: 'me', amount: 1 }] },
};
const STARTS = [...Array(4).fill('strike'), ...Array(4).fill('shield'), 'kick', 'arrow'], PRIZES = Object.keys(CARDS).filter(it => !['strike', 'shield'].includes(it));

/** Each does its turns in this order, over and over. */
export const FOES = [
  { name: 'Monkey', hp: 36, turns: [[hit(7, 'me')], [hit(4, 'me'), hit(4, 'me')], [{ ...guard(6), to: 'foe' }, hit(5, 'me')]] },
  { name: 'Ogre', hp: 64, turns: [[hit(11, 'me')], [put('strong', 2), hit(5, 'me')], [hit(7, 'me'), put('weak', 2, 'me')]] },
  { name: 'Giant', hp: 102, turns: [[{ ...guard(10), to: 'foe' }, put('strong', 2)], [hit(14, 'me')], [hit(4, 'me'), hit(4, 'me'), hit(4, 'me')], [put('burn', 3, 'me'), hit(6, 'me')]] },
];
const body = (hp, most = hp) => ({ hp, most, guard: 0, strong: 0, weak: 0, burn: 0, thorns: 0 });

/** What a hit takes: one place, so the card shows the truth. */
export function amountOf(state, it) {
  const from = state[it.to === 'foe' ? 'me' : 'foe'];
  return Math.max(0, Math.floor((it.amount + (it.isBack ? 0 : from.strong)) * (from.weak && !it.isBack ? 0.75 : 1)));
}
const effects = {
  hit(state, it) {
    const to = state[it.to], amount = amountOf(state, it), kept = Math.min(to.guard, amount);
    to.guard -= kept; to.hp = Math.max(0, to.hp - amount + kept);
    it.took = amount - kept;
    // Thorns answer a blow, never another thorn, or two of them go on for ever.
    if (to.thorns && !it.isBack) return [{ do: 'hit', to: it.to === 'foe' ? 'me' : 'foe', amount: to.thorns, isBack: true }];
  },
  hurt(state, it) { const to = state[it.to]; to.hp = Math.max(0, to.hp - it.amount); it.took = it.amount; },
  guard(state, it) { state[it.to].guard += it.amount; },
  put(state, it) { state[it.to][it.what] += it.amount; },
  draw(state, it) { draw(state, it.amount); },
  energy(state, it) { state.energy += it.amount; },
};
const carryOut = resolver({ effects, over: state => state.me.hp <= 0 || state.foe.hp <= 0 });

export function newGame(seed = 1) {
  const state = { seed, scene: 'fight', fight: 0, cards: [...STARTS], me: body(42), foe: null, turn: 0, energy: 0, deck: [], hand: [], used: [], prizes: [] };
  begin(state);
  return state;
}
function begin(state) {
  const { hp } = FOES[state.fight];
  Object.assign(state, { scene: 'fight', turn: 0, foe: body(hp), me: body(state.me.hp, state.me.most), deck: shuffle(state, [...state.cards]), hand: [], used: [], prizes: [] });
  myTurn(state);
}
function myTurn(state) { state.me.guard = 0; state.energy = 3; draw(state, 5); }
/** Both sides burn and grow stronger again at the end of their own turn. */
const endOf = (state, who) => { const it = state[who], log = it.burn ? carryOut(state, [{ do: 'hurt', to: who, amount: it.burn }]) : []; it.burn = Math.max(0, it.burn - 1); it.weak = Math.max(0, it.weak - 1); return log; };
function look(state) {
  if (state.me.hp <= 0) state.scene = 'lost';
  else if (state.foe.hp <= 0) {
    if (state.fight === FOES.length - 1) state.scene = 'won';
    else { state.scene = 'prize'; state.prizes = shuffle(state, [...PRIZES]).slice(0, 3); }
  }
}

export const plan = state => FOES[state.fight].turns[state.turn % FOES[state.fight].turns.length];
export const canPlay = (state, index) => state.scene === 'fight' && CARDS[state.hand[index]]?.cost <= state.energy;
/** Plays a card of the hand. Returns the log for the picture. */
export function play(state, index) {
  if (!canPlay(state, index)) return [];
  const [card] = state.hand.splice(index, 1);
  state.energy -= CARDS[card].cost;
  const log = carryOut(state, CARDS[card].effects);
  state.used.push(card);
  look(state);
  return log;
}
export function endTurn(state) {
  if (state.scene !== 'fight') return [];
  state.used.push(...state.hand.splice(0));
  const log = endOf(state, 'me');
  look(state);
  if (state.scene === 'fight') { state.foe.guard = 0; log.push(...carryOut(state, plan(state))); look(state); }
  if (state.scene === 'fight') { log.push(...endOf(state, 'foe')); look(state); }
  if (state.scene === 'fight') { state.turn++; myTurn(state); }
  return log;
}
/** Takes one of the cards on offer (or none: null), heals a little, and goes to the next fight. */
export function take(state, card) {
  if (state.scene !== 'prize') return;
  if (state.prizes.includes(card)) state.cards.push(card);
  state.me.hp = Math.min(state.me.most, state.me.hp + 12);
  state.fight++;
  begin(state);
}

/** A player for the test and for `?bot`: tries every order of the hand on copies and keeps the best end of the turn. */
export function bestTurn(state) {
  let best = null;
  const seen = new Set(), { fight } = state;
  const rate = it => {
    if (it.scene === 'lost') return -1000;
    if (it.fight !== fight || it.scene !== 'fight') return 1000 + it.me.hp;
    return it.me.hp * 1.2 - it.foe.hp + it.me.strong * 5 + it.me.thorns * 2 + it.foe.burn * (it.foe.burn + 1) / 2 + it.foe.weak * 2 - it.foe.strong * 2;
  };
  const go = (it, order) => {
    const id = [it.hand.toSorted(), it.energy, it.foe.hp, it.foe.guard, it.foe.burn, it.foe.weak, it.me.hp, it.me.guard, it.me.strong, it.me.thorns].join('|');
    if (seen.has(id) || seen.size > 400) return;
    seen.add(id);
    const end = structuredClone(it); endTurn(end);
    const value = rate(end);
    if (!best || value > best.value) best = { value, order };
    if (it.scene === 'fight') new Set(it.hand).forEach(card => { const index = it.hand.indexOf(card); if (canPlay(it, index)) { const next = structuredClone(it); play(next, index); go(next, [...order, index]); } });
  };
  go(structuredClone(state), []);
  return best.order;
}
/** A whole game by the bot; prizes at random, so `worth` can tell which cards help. */
export function playAll(seed) {
  const state = newGame(seed), luck = { seed: seed * 7 + 1 };
  for (let turns = 0; turns < 200 && !['won', 'lost'].includes(state.scene); turns++) {
    if (state.scene === 'prize') { take(state, state.prizes[Math.floor(roll(luck) * 3)]); continue; }
    for (const index of bestTurn(state)) play(state, index);
    endTurn(state);
  }
  return { isWon: state.scene === 'won', cards: [...new Set(state.cards.slice(STARTS.length))], fight: state.fight, hp: state.me.hp };
}
