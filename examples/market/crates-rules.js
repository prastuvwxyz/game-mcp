// The warehouse: push every crate onto a mark. No picture here; a test proves every level.
import { prove } from './prove.js';

/** '#' wall, '.' mark, '$' crate, '*' crate on a mark, '@' you. */
export const LEVELS = [`
#######
##  @ #
#   $ #
#     #
#.  # #
#######`, `
########
#     .#
#   $@ #
#  ##$##
#     .#
########`, `
########
#   .  #
# #    #
# $  #.#
#   $  #
#@  ####
########`, `
#########
#   .  ##
#  ##   #
#  $ @ .#
# $$    #
###    .#
#########`, `
#########
#    . ##
#  .#   #
##.##   #
# $$   @#
#  $    #
# #    ##
#########`];

const WAYS = { left: [-1, 0], right: [1, 0], up: [0, -1], down: [0, 1] };
const has = (list, x, y) => list.some(it => it[0] === x && it[1] === y);

export class Room {
  constructor(text) {
    this.rows = text.trim().split('\n').map(row => row.trim());
    const all = signs => this.rows.flatMap((row, y) => [...row].flatMap((it, x) => (signs.includes(it) ? [[x, y]] : [])));
    this.width = this.rows[0].length; this.height = this.rows.length;
    this.marks = all('.*'); this.start = { me: all('@')[0], crates: all('$*') };
  }
  isWall(x, y) { return (this.rows[y]?.[x] ?? '#') === '#'; }
  isDone(state) { return state.crates.every(([x, y]) => has(this.marks, x, y)); }
  /** A crate in a corner without a mark never comes out again. */
  isLost(state) { return state.crates.some(([x, y]) => !has(this.marks, x, y) && (this.isWall(x - 1, y) || this.isWall(x + 1, y)) && (this.isWall(x, y - 1) || this.isWall(x, y + 1))); }
  /** The state after a step, or null when the way is blocked. */
  step(state, name) {
    const [dx, dy] = WAYS[name], [x, y] = [state.me[0] + dx, state.me[1] + dy];
    if (this.isWall(x, y)) return null;
    if (!has(state.crates, x, y)) return { me: [x, y], crates: state.crates };
    if (this.isWall(x + dx, y + dy) || has(state.crates, x + dx, y + dy)) return null;
    return { me: [x, y], crates: state.crates.map(it => (it[0] === x && it[1] === y ? [x + dx, y + dy] : it)) };
  }
  /** The shortest way from here: { way, isSure, states }. The hint shows its first step. */
  solve(start = this.start) {
    return prove({
      start, won: it => this.isDone(it), lost: it => this.isLost(it),
      same: it => `${it.me}|${it.crates.map(String).sort().join('|')}`,
      moves: it => Object.keys(WAYS).flatMap(name => { const state = this.step(it, name); return state ? [{ name, state }] : []; }),
    });
  }
}
