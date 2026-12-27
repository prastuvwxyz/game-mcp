// Online movement that feels instant, with a server that decides.

/** Your own hero: moves at once, and is corrected when the server disagrees. `apply(state, input)` is the same function the server runs. */
export class Predict {
  #waiting = [];
  #seq = 0;
  #ack = 0;
  constructor(state, apply) { Object.assign(this, { state, apply }); }
  /** Returns the message for the server. */
  input(input) {
    const message = { seq: ++this.#seq, input };
    this.#waiting.push(message);
    this.state = this.apply(this.state, input);
    return message;
  }
  /** The server's state, and the last seq it had seen: start from there, and do again what it has not seen. */
  correct(state, ack) {
    if (ack < this.#ack) return; // an old message that came late
    this.#ack = ack;
    this.#waiting = this.#waiting.filter(message => message.seq > ack);
    this.state = this.#waiting.reduce((now, message) => this.apply(now, message.input), state);
  }
  get unseen() { return this.#waiting.length; }
}

/** Everyone else: drawn a little in the past, between two states that really came. `delay` about two to three server messages. */
export class Others {
  #states = [];
  constructor(delay = 0.1) { this.delay = delay; }
  add(time, state) {
    if (time > (this.#states.at(-1)?.time ?? -Infinity)) this.#states.push({ time, state });
    if (this.#states.length > 60) this.#states.shift();
  }
  /** Numbers in the state are mixed; a jump farther than `teleport` is not slid across. */
  at(now, teleport = 5) {
    const time = now - this.delay, next = this.#states.findIndex(s => s.time >= time);
    if (next === -1) return this.#states.at(-1)?.state ?? null;
    if (next === 0) return this.#states[0].state;
    const a = this.#states[next - 1], b = this.#states[next], t = (time - a.time) / (b.time - a.time);
    return Object.fromEntries(Object.entries(b.state).map(([key, to]) => {
      const from = a.state[key];
      const mix = typeof to === 'number' && typeof from === 'number' && Math.abs(to - from) <= teleport;
      return [key, mix ? from + (to - from) * t : to];
    }));
  }
}

/** What to send: only the fields that changed since the last time. null when nothing did. */
export function changed(before, after) {
  const entries = Object.entries(after).filter(([key, value]) => JSON.stringify(value) !== JSON.stringify(before?.[key]));
  return entries.length ? Object.fromEntries(entries) : null;
}

/** At most `rate` messages a second, with a small reserve: for chat, shots, and anything a cheat would repeat. */
export function limit(rate, reserve = rate) {
  let have = reserve, last = 0;
  return now => {
    have = Math.min(reserve, have + Math.max(0, now - last) * rate);
    last = now;
    if (have < 1) return false;
    have--;
    return true;
  };
}
