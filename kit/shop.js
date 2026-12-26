// A shop as plain data: slots on shelves, a queue, whole coins, the book of the day. No picture. Guide: simulator.
// Because all of it is plain data, a save is JSON.stringify(shop), and a copy is structuredClone(shop).

/** Dice inside the state (Lehmer's), so a loaded game goes on like the first one. `it.dice` is a whole number from 1. */
export function roll(it) { it.dice = it.dice * 48271 % 2147483647; return it.dice / 2147483647; }
export const pick = (it, list) => list[Math.floor(roll(it) * list.length)];

// ---- Shelves: a list of slots { item, count, room }. A slot holds one kind; item null is an empty slot.
const wholeCount = count => { if (!(Number.isInteger(count) && count >= 0)) throw new Error(`${count} is not a count`); };
export const count = (slots, item) => slots.reduce((sum, it) => sum + (it.item === item ? it.count : 0), 0);
/** Room for more of this kind, in its own slots and in empty ones. */
export const space = (slots, item) => slots.reduce((sum, it) => sum + (it.item === item || it.item === null ? it.room - it.count : 0), 0);
/** Fills the slots of this kind first, then empty ones. Gives what did not fit. */
export function put(slots, item, many = 1) {
  wholeCount(many);
  for (const slot of [...slots.filter(it => it.item === item), ...slots.filter(it => it.item === null)]) {
    const fits = Math.min(many, slot.room - slot.count);
    if (fits > 0) { slot.item = item; slot.count += fits; many -= fits; }
  }
  return many;
}
/** Takes from the slot with the least, so slots become free. Gives how many it got. `keep`: an empty slot stays reserved for its kind. */
export function take(slots, item, many = 1, keep = true) {
  wholeCount(many);
  let got = 0;
  for (const slot of slots.filter(it => it.item === item).sort((a, b) => a.count - b.count)) {
    const some = Math.min(many - got, slot.count);
    slot.count -= some; got += some;
    if (!slot.count && !keep) slot.item = null;
  }
  return got;
}

// ---- The queue: a list of people { patience, … }. The place in the list is the place in the queue: no gaps, no two on one spot.
export function join(queue, person, most) { if (queue.length >= most) return false; queue.push(person); return true; }
/** Time passes for all. Those who had enough leave, and are given back. */
export function wait(queue, seconds) {
  for (const it of queue) it.patience -= seconds;
  const gone = queue.filter(it => it.patience <= 0);
  for (const it of gone) queue.splice(queue.indexOf(it), 1);
  return gone;
}

// ---- Money: whole coins only, and every coin has a reason.
const coins = amount => { if (!(Number.isSafeInteger(amount) && amount >= 0)) throw new Error(`${amount} is not an amount of money`); return amount; };
export const newBook = money => ({ money: coins(money), day: 1, lines: {}, past: [] });
export function earn(book, amount, why) { book.money += coins(amount); book.lines[why] = (book.lines[why] ?? 0) + amount; }
/** False, and nothing happens, when there is not enough. */
export function pay(book, amount, why) {
  if (coins(amount) > book.money) return false;
  book.money -= amount; book.lines[why] = (book.lines[why] ?? 0) - amount;
  return true;
}
/** Ends the day: its lines go to `past`, and the next day begins. `keep`: how many days to remember. */
export function closeDay(book, keep = 7) {
  const day = { day: book.day, lines: book.lines, money: book.money };
  book.past = [...book.past, day].slice(-keep); book.lines = {}; book.day++;
  return day;
}
/** The fewest notes that make this amount, large ones first; null when it cannot be made. For money like 1, 2, 5, 10, 20, 50. */
export function notes(amount, values) {
  const list = [];
  for (const value of values.toSorted((a, b) => b - a)) while (amount >= value) { list.push(value); amount -= value; }
  return amount === 0 ? list : null;
}
/** What people hand over: the sum itself, or the next round sum above it. */
export const handed = (total, values) => [total, ...values.toSorted((a, b) => a - b).map(it => Math.ceil(total / it) * it)].filter((it, i, all) => all.indexOf(it) === i);
