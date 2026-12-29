// What a monkey can press: words drawn on a canvas, and the buttons of the page.

/** The words of the last frame in which something was written. */
let written = [], writtenIn = -1;
/** A number for all that was drawn in the last frame, as not everything is in the state or in words. */
let picture = 0, pictureIn = -1;
/** Whether the game looked for a seed in its address, so it has something to do with chance. */
let askedSeed = false;
if (isOwn) {
  const { get } = URLSearchParams.prototype;
  URLSearchParams.prototype.get = function (name) { askedSeed ||= name === 'seed'; return get.call(this, name); };
  const pen = CanvasRenderingContext2D.prototype;
  for (const name of ['fillRect', 'arc', 'moveTo', 'lineTo', 'drawImage', 'rect', 'ellipse', 'translate']) {
    const draw = pen[name];
    pen[name] = function (...args) {
      if (pictureIn !== played) { picture = 0; pictureIn = played; }
      for (const it of args) if (typeof it === 'number') picture = Math.imul(picture, 31) + Math.round(it * 8) | 0;
      return draw.apply(this, args);
    };
  }
  for (const name of ['fillText', 'strokeText']) {
    const draw = pen[name];
    pen[name] = function (text, x, y, ...rest) {
      if (writtenIn !== played) { written = []; writtenIn = played; }
      if (this.canvas.isConnected && written.length < 100) {
        const size = this.measureText(text), align = this.textAlign;
        const left = align === 'center' ? 0 : align === 'right' || align === 'end' ? -size.width / 2 : size.width / 2;
        const at = this.getTransform().transformPoint(new DOMPoint(x + left, y + (size.actualBoundingBoxDescent - size.actualBoundingBoxAscent) / 2));
        const scale = Math.hypot(this.getTransform().a, this.getTransform().b), wide = Math.min(size.width, rest[0] ?? Infinity);
        written.push({ says: String(text).slice(0, 80), canvas: this.canvas, x: at.x, y: at.y, wide: wide * scale });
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

/** Words that run off the side of the screen. */
function cutOff(words) {
  const edge = 3, isOn = it => it.x > 0 && it.x < innerWidth && it.y > 0 && it.y < innerHeight;
  return words.filter(it => isOn(it) && (it.x - it.wide / 2 < -edge || it.x + it.wide / 2 > innerWidth + edge)).slice(0, 10).map(it => it.says);
}

function monkeySees() {
  const isInside = it => it.x >= 0 && it.y >= 0 && it.x < innerWidth && it.y < innerHeight;
  const drawn = written.filter(it => it.canvas.isConnected).map(({ says, canvas, x, y, wide }) => {
    const box = canvas.getBoundingClientRect(), [toX, toY] = [box.width / canvas.width, box.height / canvas.height];
    return { says, x: box.left + x * toX, y: box.top + y * toY, wide: wide * toX };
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
    picture: picture >>> 0,
    cut: cutOff(drawn),
  };
}
