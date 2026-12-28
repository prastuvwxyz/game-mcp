// What lies over the picture of the game: words, buttons, panels. What it says is judged in Rust, with two pictures:
// one with the words and one without. Uses what screen.js declares.

const EMOJI = /\p{Extended_Pictographic}(?!\uFE0E)/u;
/** The font of a browser, or the one that is on every second page. */
const PLAIN_FONTS = /^(-apple-system|blinkmacsystemfont|system-ui|ui-sans-serif|sans-serif|serif|inter|roboto|arial|helvetica|helvetica neue|segoe ui|times|times new roman)$/i;
const MOST_WORDS = 80;

const alphaOf = colour => { const parts = /rgba?\(([^)]+)\)/.exec(colour)?.[1].split(/[\s,/]+/).filter(Boolean); return !parts ? 1 : parts.length > 3 ? parseFloat(parts[3]) : 1; };
const paints = style => alphaOf(style.backgroundColor) > 0.05 || style.backgroundImage !== 'none' || style.borderImageSource !== 'none' || parseFloat(style.borderTopWidth) > 0;
const boxOf = box => [box.left, box.top, box.width, box.height].map(Math.round);

/** Words without a panel, an outline or a shadow stand right on the picture, which changes. */
function isBare(el) {
  const own = getComputedStyle(el);
  if (own.textShadow !== 'none' || parseFloat(own.webkitTextStrokeWidth) > 0) return false;
  for (let it = el; it && it !== document.body; it = it.parentElement) {
    const style = getComputedStyle(it);
    if (alphaOf(style.backgroundColor) > 0.6 || style.backgroundImage !== 'none' || style.borderImageSource !== 'none') return false;
  }
  return !!document.querySelector('canvas');
}

function hudNow() {
  const canvas = document.querySelector('canvas');
  const all = [...document.querySelectorAll('body *')].filter(el => seen(el) && !el.matches('script,style,option,canvas') && !el.closest('[aria-hidden=true][data-away]'));
  const inFront = el => { const box = el.getBoundingClientRect(); return !rolledAway(el, box) && !behindDialog(el, box); };
  // Half a line at the end of a list is not there to be read.
  const isWhole = el => { const box = textBox(el); return visible(el, box).height > box.height * 0.9; };
  const written = all.filter(el => ownText(el) && inFront(el) && isWhole(el));
  const words = written.slice(0, MOST_WORDS).map(el => {
    const style = getComputedStyle(el), text = tidy(el.textContent).slice(0, 40), family = style.fontFamily.split(',')[0].trim().replace(/["']/g, '');
    return {
      name: called(el), box: boxOf(visible(el, textBox(el))), px: parseFloat(style.fontSize), bold: +style.fontWeight >= 700, bare: isBare(el),
      emoji: EMOJI.test(text), plain: PLAIN_FONTS.test(family) ? family : null,
      jitters: /\d/.test(text) && !/tabular-nums/.test(style.fontVariantNumeric) && !/"tnum"/.test(style.fontFeatureSettings) && !/mono/i.test(style.fontFamily) && wobbles(style),
    };
  });
  const area = innerWidth * innerHeight;
  // A menu may cover the game; what is said about a HUD does not count for it.
  const inMenu = all.some(el => { const { width, height } = el.getBoundingClientRect(); return width * height > area * 0.9 && alphaOf(getComputedStyle(el).backgroundColor) > 0.3 && inFront(el); });
  const panels = all.filter(el => { const { width, height } = el.getBoundingClientRect(); return width * height < area * 0.9 && (paints(getComputedStyle(el)) || el.matches('img,svg')) && inFront(el); }).map(el => {
    const style = getComputedStyle(el), alpha = alphaOf(style.backgroundColor), colour = style.backgroundColor.match(/[\d.]+/g)?.slice(0, 3).map(Number) ?? [255, 255, 255];
    return { name: called(el), box: boxOf(el.getBoundingClientRect()), card: parseFloat(style.borderTopLeftRadius) >= 6 && parseFloat(style.borderTopLeftRadius) < el.offsetHeight * 0.45 && alpha > 0.05 && alpha < 0.95 && Math.max(...colour) < 90, blurs: style.backdropFilter !== 'none' };
  });
  // Only frames around something: a bar and its own ground are one thing.
  const frames = all.filter(el => paints(getComputedStyle(el)) && inFront(el) && el.textContent.trim()).filter(el => { const { width, height } = el.getBoundingClientRect(); return width * height < area * 0.5; });
  const overlaps = frames.flatMap((a, i) => frames.slice(i + 1).filter(b => { if (related(a, b)) return false; const x = a.getBoundingClientRect(), y = b.getBoundingClientRect(), { w, h } = shared(x, y); return w > 2 && h > 2 && w * h > Math.min(x.width * x.height, y.width * y.height) * 0.05; }).map(b => `${called(a)} and ${called(b)}`)).slice(0, 10);
  const controls = all.filter(el => el.matches(CONTROLS) && inFront(el)).map(el => ({ name: called(el), box: boxOf(visible(el, el.getBoundingClientRect())) }));
  // Something that is no button, and still takes the finger away from the game.
  const takes = canvas && !inMenu ? all.filter(el => { const box = el.getBoundingClientRect(); return !el.closest(`${CONTROLS},[data-control]`) && box.width * box.height > area * 0.03 && box.width * box.height < area * 0.9 && !el.querySelector(CONTROLS) && document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2) === el; }).map(called) : [];
  const flashes = document.getAnimations().filter(it => { const time = it.effect?.getComputedTiming(); return it.playState === 'running' && time?.iterations > 3 && time.duration < 333 && it.effect.getKeyframes?.().some(frame => 'opacity' in frame || 'visibility' in frame || 'backgroundColor' in frame); }).map(it => called(it.effect.target));
  return { width: innerWidth, height: innerHeight, finger: navigator.maxTouchPoints > 0, covers: /viewport-fit\s*=\s*cover/.test(document.querySelector('meta[name=viewport]')?.content ?? ''), over_game: !!canvas && !inMenu, words, panels, controls, takes: [...new Set(takes)], overlaps, flashes: [...new Set(flashes)] };
}

/** Is a 1 narrower than an 8 in this font? Then a number that counts trembles. */
function wobbles(style) {
  const pen = wobbles.pen ??= document.createElement('canvas').getContext('2d');
  pen.font = `${style.fontWeight} 40px ${style.fontFamily}`;
  return Math.abs(pen.measureText('1').width - pen.measureText('8').width) > 1;
}

/** Between the two pictures nothing else may change: a background that moves by itself waits, too. */
let stood = [], held = null;
async function hold() {
  const { requestAnimationFrame: ask, cancelAnimationFrame: cancel } = window, waiting = new Map(); let last = 0;
  held = { ask, cancel, waiting };
  window.requestAnimationFrame = run => { waiting.set(--last, run); return last; }; // below zero: never the number of a real one
  window.cancelAnimationFrame = id => { if (!waiting.delete(id)) cancel.call(window, id); };
  for (let i = 0; i < 2; i++) await new Promise(real.frame); // what was asked for before
}
function letGo() {
  if (!held) return;
  const { ask, cancel, waiting } = held; held = null;
  window.requestAnimationFrame = ask; window.cancelAnimationFrame = cancel;
  for (const run of waiting.values()) ask.call(window, run);
}
async function hudWords(shown) {
  document.getElementById('__game-mcp-words')?.remove();
  if (shown) { letGo(); for (const it of stood) it.play(); stood = []; return; }
  stood = document.getAnimations().filter(it => it.playState === 'running');
  for (const it of stood) it.pause();
  await hold();
}
function hudWithoutWords() {
  const style = document.createElement('style');
  style.id = '__game-mcp-words';
  style.textContent = '*,*::before,*::after{-webkit-text-fill-color:transparent!important;caret-color:transparent!important;transition:none!important}svg text{fill:transparent!important}';
  document.head.append(style);
}
