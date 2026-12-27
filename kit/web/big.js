// Numbers without a top for idle games, prices that grow, and how to write them. Guide: idle.
// A plain number does until 1e308, and counts single coins until 9e15. Take this only when the game goes further.

const DIGITS = 17, NAMES = ['', 'K', 'M', 'B', 'T'];

/** `m` times ten to the power of `e`, with 1 <= |m| < 10. Never changes; every sum gives a new one. */
export class Big {
  constructor(m, e) { this.m = m; this.e = e; Object.freeze(this); }

  /** From a number, a Big, or text such as '1.5e400' (that is also how it is saved in JSON). */
  static of(value) {
    if (value instanceof Big) return value;
    const [, m, e = '0'] = /^(-?[\d.]+)(?:e([+-]?\d+))?$/.exec(typeof value === 'number' ? value.toExponential() : value) ?? [];
    if (!Number.isFinite(Number(m ?? NaN))) throw new Error(`not a number: ${value}`);
    return Big.#tidy(Number(m), Number(e));
  }
  static #tidy(m, e) {
    if (!Number.isFinite(m) || !Number.isFinite(e)) throw new Error(`not a number: ${m}e${e}`);
    if (m === 0) return ZERO;
    const by = Math.floor(Math.log10(Math.abs(m)));
    if (by) { m = by > 0 ? m / 10 ** by : m * 10 ** -by; e += by; }
    if (Math.abs(m) >= 10) { m /= 10; e++; } else if (Math.abs(m) < 1) { m *= 10; e--; } // log10 rounds
    return new Big(m, e);
  }

  plus(other) {
    const b = Big.of(other), [high, low] = this.m === 0 || (b.m !== 0 && b.e > this.e) ? [b, this] : [this, b];
    return low.m === 0 || high.e - low.e > DIGITS ? high : Big.#tidy(high.m + low.m / 10 ** (high.e - low.e), high.e);
  }
  minus(other) { return this.plus(Big.of(other).times(-1)); }
  times(other) { const b = Big.of(other); return Big.#tidy(this.m * b.m, this.e + b.e); }
  over(other) { const b = Big.of(other); return Big.#tidy(this.m / b.m, this.e - b.e); }
  /** Only for numbers above 0. */
  power(n) {
    if (n === 0) return Big.of(1);
    if (this.m === 0 && n > 0) return ZERO;
    if (this.m <= 0) throw new Error('a power needs a number above 0');
    const log = this.log10() * n, e = Math.floor(log);
    return Big.#tidy(10 ** (log - e), e);
  }
  log10() { return Math.log10(this.m) + this.e; }
  floor() { return this.e >= 16 ? this : Big.of(Math.floor(this.number())); }

  /** Below, equal, above: -1, 0, 1. */
  compare(other) {
    const b = Big.of(other), sign = Math.sign(this.m);
    if (sign !== Math.sign(b.m)) return Math.sign(sign - Math.sign(b.m));
    return this.e === b.e || sign === 0 ? Math.sign(this.m - b.m) : sign * Math.sign(this.e - b.e);
  }
  isAtLeast(other) { return this.compare(other) >= 0; }

  /** A plain number; Infinity above 1.8e308. */
  number() { return Number(`${this.m}e${this.e}`); }
  toJSON() { return `${this.m}e${this.e}`; }

  /** 950, 1.23K, 45.6M, then aa, ab, ... Cuts and does not round: nobody sees a price as reached that is not. */
  toString() {
    if (this.m < 0) return `-${this.times(-1)}`;
    if (this.e < 3) return String(Math.floor(this.number() * 100 + 1e-6) / 100);
    const step = Math.floor(this.e / 3), left = this.e % 3, cut = 10 ** (2 - left), shown = Math.floor(this.m * 10 ** left * cut + 1e-9) / cut;
    return shown.toFixed(2 - left) + (NAMES[step] ?? letters(step - NAMES.length));
  }
}
const ZERO = new Big(0, 0);

/** 0 is aa, 25 az, 26 ba, 676 aaa. */
function letters(index) {
  let size = 2, all = 26 ** 2;
  while (index >= all) { index -= all; size++; all *= 26; }
  return Array.from({ length: size }, (_, i) => String.fromCharCode(97 + Math.floor(index / 26 ** (size - 1 - i)) % 26)).join('');
}

/** What `count` more cost, when the first costs `base` and each one `growth` times the one before (1.07 to 1.15 is usual). */
export function price({ base, growth }, owned, count = 1) {
  const next = Big.of(growth).power(owned).times(base);
  if (count === 1) return next; // exactly, without the rounding below
  return growth === 1 ? next.times(count) : next.times(Big.of(growth).power(count).minus(1)).over(growth - 1);
}
/** How many of them the money pays: for the button "buy all". */
export function affordable(money, { base, growth }, owned) {
  const have = Big.of(money), next = price({ base, growth }, owned);
  if (!have.isAtLeast(next)) return 0;
  const ratio = have.over(next);
  if (growth === 1) return Math.floor(ratio.number());
  let count = Math.floor(ratio.times(growth - 1).plus(1).log10() / Math.log10(growth));
  // The logarithm may be off by one at the border.
  while (have.isAtLeast(price({ base, growth }, owned, count + 1))) count++;
  while (count > 0 && !have.isAtLeast(price({ base, growth }, owned, count))) count--;
  return count;
}
