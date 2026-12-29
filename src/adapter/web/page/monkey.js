// What a monkey can press: words drawn on a canvas, and the buttons of the page.

/** The words of the last frame in which something was written. */
let written = [], writtenIn = -1;
/** Whether the game looked for a seed in its address, so it has something to do with chance. */
let askedSeed = false;
if (isOwn) {
  const { get } = URLSearchParams.prototype;
  URLSearchParams.prototype.get = function (name) { askedSeed ||= name === 'seed'; return get.call(this, name); };
  const pen = CanvasRenderingContext2D.prototype;
  for (const name of ['fillText', 'strokeText']) {
    const draw = pen[name];
    pen[name] = function (text, x, y, ...rest) {
      if (writtenIn !== played) { written = []; writtenIn = played; }
      if (this.canvas.isConnected && written.length < 100) {
        const size = this.measureText(text), align = this.textAlign;
        const left = align === 'center' ? 0 : align === 'right' || align === 'end' ? -size.width / 2 : size.width / 2;
        const at = this.getTransform().transformPoint(new DOMPoint(x + left, y + (size.actualBoundingBoxDescent - size.actualBoundingBoxAscent) / 2));
        written.push({ says: String(text).slice(0, 80), canvas: this.canvas, x: at.x, y: at.y });
      }
      return draw.call(this, text, x, y, ...rest);
    };
  }
}

/** The state as text; empty when it has a circle: then only words count. */
function textOf(state) {
  try { return JSON.stringify(state) ?? ''; } catch { return ''; }
}

/** A number that is another one when anything in the text is. */
function markOf(text) {
  let mark = 0;
  for (const letter of text) mark = Math.imul(mark, 31) + letter.charCodeAt(0) >>> 0;
  return mark;
}

function monkeySees() {
  const isInside = it => it.x >= 0 && it.y >= 0 && it.x < innerWidth && it.y < innerHeight;
  const drawn = written.filter(it => it.canvas.isConnected).map(({ says, canvas, x, y }) => {
    const box = canvas.getBoundingClientRect();
    return { says, x: box.left + x * box.width / canvas.width, y: box.top + y * box.height / canvas.height };
  });
  const buttons = [...document.querySelectorAll('button, a, input, select, [onclick], [role=button]')].slice(0, 100).map(it => {
    const box = it.getBoundingClientRect();
    return { says: (it.innerText || it.value || '').slice(0, 80), x: box.left + box.width / 2, y: box.top + box.height / 2, area: box.width * box.height };
  }).filter(it => it.area > 0);
  const scene = hasHook() ? window.game.scene ?? null : null, state = textOf(hasHook() ? window.game.state : null);
  return {
    scene: scene === null || typeof scene === 'string' ? scene : JSON.stringify(scene),
    spots: [...drawn, ...buttons].filter(isInside).map(({ says, x, y }) => ({ says, x: Math.round(x), y: Math.round(y) })),
    width: innerWidth, height: innerHeight,
    asks: frames.size > 0 || timers.size > 0,
    errors: (window.__gameMcpErrors ?? []).length,
    state: markOf(state),
    // It is sent with every look, so not a very long one.
    whole_state: state.length < 20_000 ? state : '',
    asked_seed: askedSeed,
  };
}
