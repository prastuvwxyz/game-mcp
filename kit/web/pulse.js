// How the hero is, as a heart on a monitor: for kit/web/hud.js (`draw: { health: pulse() }`) and for a page of your own.
// No number and no bar: calm and green, quick and yellow, wild and red. The word is there for who cannot tell the colours.
export const STATES = [{ from: 0.67, beat: 1.1, high: 0.55, colour: '#62e08a' }, { from: 0.34, beat: 1.7, high: 0.8, colour: '#f2c14b' }, { from: 0, beat: 2.7, high: 1, colour: '#ff5a5f' }];
export const stateOf = share => STATES.findIndex(it => share >= it.from);

/** One beat, t from 0 to 1: a small wave, the blow, a small wave. */
export const wave = t => 0.14 * Math.exp(-(((t - 0.18) / 0.035) ** 2)) - 0.2 * Math.exp(-(((t - 0.27) / 0.012) ** 2)) + Math.exp(-(((t - 0.3) / 0.014) ** 2)) - 0.34 * Math.exp(-(((t - 0.335) / 0.014) ** 2)) + 0.22 * Math.exp(-(((t - 0.52) / 0.05) ** 2));

export function trace(canvas, share, time) {
  const wide = canvas.width, high = canvas.height, pen = canvas.getContext('2d'), { beat, high: much, colour } = STATES[stateOf(share)], head = (time * 0.42) % 1;
  pen.clearRect(0, 0, wide, high); pen.strokeStyle = colour; pen.lineWidth = high / 22; pen.lineJoin = 'round';
  for (let i = 1; i < 90; i++) { // the light runs from left to right, and what is old goes dark
    const a = (i - 1) / 90, b = i / 90, old = (head - b + 1) % 1, y = t => high * (0.62 - 0.5 * (share > 0 ? much * wave(((time - ((head - t + 1) % 1) / 0.42) * beat % 1 + 1) % 1) : 0));
    pen.globalAlpha = Math.max(0.12, 1 - old * 1.1); if (old > 0.985) continue; pen.beginPath(); pen.moveTo(a * wide, y(a)); pen.lineTo(b * wide, y(b)); pen.stroke();
  }
  pen.globalAlpha = 1;
}

/** `value`: { now, most }. `words`: what the three states are called. */
export const pulse = ({ words = ['Fine', 'Hurt', 'Danger'], clock = () => performance.now() / 1000 } = {}) => (el, { now, most }) => {
  if (!el.monitor) { el.replaceChildren(); el.classList.add('monitor'); el.monitor = el.appendChild(document.createElement('canvas')); Object.assign(el.monitor, { width: 300, height: 88 }); el.word = el.appendChild(document.createElement('b')); }
  const share = Math.max(0, now / most), state = stateOf(share); trace(el.monitor, share, clock());
  if (el.word.textContent !== words[state]) { el.word.textContent = words[state]; el.word.style.color = STATES[state].colour; el.setAttribute('aria-label', words[state]); }
};
