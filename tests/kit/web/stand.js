// A lemonade stand for kit/web/days.js: sound, or with one fault. Rules.cs has the same one in C#.
import { days } from './days.js';
import { roll } from './shop.js';

export const FAULTS = ['sound', 'debt', 'clock', 'stuck', 'error', 'poor', 'broken', 'free'];
export function stand(fault) {
  const outside = { dice: 77 };
  const sells = s => (s.waiting > 0 && s.cups > 0) || fault === 'error';
  return {
    start: seed => ({ dice: seed + 1, day: 1, time: 0, money: 20, cups: 4, waiting: 0, isOver: false }),
    step(s, seconds) {
      if (s.time >= 60) return;
      s.time += seconds;
      if (roll(fault === 'clock' ? outside : s) < seconds / 5) s.waiting++;
      if (fault === 'free' && s.time >= 60) s.money += 500;
      if (s.time < 60) return;
      const rent = fault === 'poor' ? 500 : 10;
      if (s.money >= rent || fault === 'debt') s.money -= rent; else s.isOver = true;
      s.waiting = 0;
    },
    choices(s) {
      const buy = s.money >= 5 && s.cups < 20 ? [{ id: 'buy', worth: s.cups < 5 ? 3 : 0 }] : [];
      if (s.time >= 60) return fault === 'stuck' && s.day === 3 ? [] : [...buy, { id: 'next', worth: 1, must: true }];
      return [...(sells(s) ? [{ id: 'sell', worth: 2 }] : []), ...buy];
    },
    act(s, id) {
      if (id === 'buy') { s.money -= 5; s.cups += 5; }
      if (id === 'sell') { if (!s.waiting) throw new Error('nobody there'); s.cups--; s.waiting--; s.money += 3; }
      if (id === 'next') { s.day++; s.time = 0; }
    },
    day: s => s.day, money: s => s.money, isOver: s => s.isOver, save: JSON.stringify, load: JSON.parse,
    check: s => (fault === 'broken' && s.cups > 8 ? ['too many cups'] : []),
  };
}
export const runs = () => FAULTS.map(fault => ({ fault, ...days(stand(fault), { days: 10, seed: 4, dayLong: 200 }) }));
