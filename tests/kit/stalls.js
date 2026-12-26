// The four stalls of examples/market without their pictures: is every room solvable, are the cards fair, does the money hold?
import { LEVELS, Room } from './crates-rules.js';
import { playAll } from './shadow-rules.js';
import { forEconomy } from './satay-rules.js';
import { END, LANES, notes } from './gong-rules.js';
import { worth } from './cards.js';
import { economy } from './economy.js';

const KEYS = { left: 'ArrowLeft', right: 'ArrowRight', up: 'ArrowUp', down: 'ArrowDown' };
/** A script that presses each note `late` seconds after its time, in steps of a sixtieth. */
function played(late) {
  let now = 0;
  return notes(1).map(({ time, lane }) => { const at = Math.round((time + late) * 60), wait = at - now; now = at; return `step:${wait} press:${['KeyD', 'KeyF', 'KeyJ', 'KeyK'][lane]}`; }).join(' ');
}
export function stalls() {
  const rooms = LEVELS.map(text => new Room(text).solve());
  const games = Array.from({ length: 300 }, (_, i) => playAll(i + 1)), cards = worth(games);
  const songs = Array.from({ length: 30 }, (_, i) => notes(i + 1));
  return {
    rooms: rooms.map(it => it.way?.length ?? null),
    keys: rooms.map(it => it.way.map(name => `press:${KEYS[name]}`).join(' ')),
    wins: games.filter(it => it.isWon).length / games.length,
    unfair: cards.filter(it => it.isSure && Math.abs(it.gain) > 0.25).map(it => `${it.name} ${it.gain.toFixed(2)}`), cards: cards.length,
    money: economy(forEconomy, { days: 3, most: 1e300 }),
    onTime: played(0), late: played(0.07),
    // Two hands: never two notes at once, nor closer than a tenth of a second.
    songs: songs.every(list => list.length > 80 && list.every((it, i) => it.time < END && it.lane >= 0 && it.lane < LANES && (!i || it.time - list[i - 1].time > 0.1))),
  };
}
