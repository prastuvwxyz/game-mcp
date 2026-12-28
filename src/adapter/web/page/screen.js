// What a person sees and uses on the page around the canvas: buttons, fields and words.
// Runs inside the function that page.js closes.

const CONTROLS = 'a[href],button,input:not([type=hidden]),select,textarea,summary,[role=button],[role=link],[role=tab],[role=menuitem],[role=checkbox],[role=switch],[onclick]';
/** Smaller than this is hard to hit: WCAG 2.5.8 for a mouse, Apple's guideline for a finger. */
const SMALLEST = { mouse: 24, finger: 44 };
const MOST_FOUND = 20;
/** Where ad networks put their pictures, or a frame marked with data-ad. A thumb that misses a button by less hits the ad. */
const ADS = { places: '[data-ad],ins.adsbygoogle,[id^=google_ads],[id^=banner-container],iframe[src*=googlesyndication],iframe[src*=doubleclick]', apart: 24 };

const tidy = text => (text ?? '').replace(/\s+/g, ' ').trim();
const seen = el => el.checkVisibility({ opacityProperty: true, visibilityProperty: true }) && el.getBoundingClientRect().width > 0 && el.getBoundingClientRect().height > 0;
const related = (a, b) => a === b || a.contains(b) || b.contains(a) || a.closest('label')?.contains(b) || b.closest('label')?.contains(a);

/** The words a person would use for it: what a screen reader says, and what is written on it. */
function namesOf(el) {
  const shown = el.matches('input[type=button],input[type=submit]') ? el.value : el.matches('input,select,textarea') ? '' : el.innerText;
  return [el.getAttribute('aria-label'), shown, el.labels?.[0]?.innerText, el.placeholder, el.title].map(tidy).filter(Boolean);
}
const wordsOf = el => namesOf(el)[0] ?? '';

function called(el) {
  const words = wordsOf(el).slice(0, 40);
  return `${el.tagName.toLowerCase()}${el.id ? `#${el.id}` : ''}${words ? ` "${words}"` : ''}`;
}

/** What a click at this point hits instead of `el`, or null. */
function cover(el, x, y) {
  const hit = document.elementFromPoint(x, y);
  // The button, not the picture in it.
  return !hit || related(el, hit) ? null : hit.closest(CONTROLS) ?? hit;
}

/** Where to click for these words, or for `#id`. Fails where a person would fail too. */
function clickPoint(words) {
  const wanted = tidy(words).toLowerCase();
  let found = [];
  if (wanted.startsWith('#')) {
    found = [document.getElementById(tidy(words).slice(1))].filter(Boolean);
  } else {
    const controls = [...document.querySelectorAll(CONTROLS)].filter(seen);
    const texts = () => [...document.querySelectorAll('body *')].filter(el => seen(el) && ownText(el));
    for (const some of [() => controls, texts]) {
      const list = some();
      found = list.filter(el => namesOf(el).some(name => name.toLowerCase() === wanted));
      if (!found.length) found = list.filter(el => namesOf(el).some(name => name.toLowerCase().includes(wanted)));
      if (found.length) break;
    }
  }
  if (!found.length) {
    const there = [...document.querySelectorAll(CONTROLS)].filter(seen).slice(0, 10).map(called).join(', ');
    throw new Error(`nothing on the page is called "${words}"; ${there ? `there is ${there}` : 'the page has no buttons or fields, so use tap:<x>,<y>'}`);
  }
  if (found.length > 1) throw new Error(`${found.length} things are called "${words}": ${found.slice(0, 5).map(called).join(', ')}; use click:#id or tap:<x>,<y>`);
  const [el] = found;
  if (!seen(el)) throw new Error(`${called(el)} is not visible`);
  if (el.disabled) throw new Error(`${called(el)} is disabled`);
  el.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'instant' });
  const box = el.getBoundingClientRect(), x = box.x + box.width / 2, y = box.y + box.height / 2;
  if (x < 0 || y < 0 || x >= innerWidth || y >= innerHeight) throw new Error(`${called(el)} is outside the screen`);
  const over = cover(el, x, y);
  if (over) throw new Error(`${called(el)} is covered by ${called(over)}`);
  return [x, y];
}

function canType() {
  const el = document.activeElement;
  return !!el && (el.isContentEditable || el.matches('textarea,input:not([type=button],[type=submit],[type=checkbox],[type=radio],[type=range],[type=color])')) && !el.disabled && !el.readOnly;
}

const ownText = el => [...el.childNodes].some(node => node.nodeType === Node.TEXT_NODE && node.data.trim());

/** The box around the words themselves; the element is often much wider. */
function textBox(el) {
  const range = document.createRange();
  range.selectNodeContents(el);
  return range.getBoundingClientRect();
}

const shared = (a, b) => ({ w: Math.min(a.right, b.right) - Math.max(a.left, b.left), h: Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) });

/** Something large on top, such as a dialog: what is behind it is not in use now. */
function behindDialog(el, box) {
  const x = Math.min(Math.max(box.x + box.width / 2, 0), innerWidth - 1), y = Math.min(Math.max(box.y + box.height / 2, 0), innerHeight - 1);
  const over = cover(el, x, y);
  if (!over || over.matches('canvas,html,body')) return false;
  for (let it = over; it && !it.contains(el); it = it.parentElement) {
    const { width, height } = it.getBoundingClientRect();
    if (width * height > innerWidth * innerHeight / 2) return true;
  }
  return false;
}

/** A box as large as the screen that hides what sticks out: nobody can roll that, so what is outside is lost. */
const isScreen = (overflow, view) => !/auto|scroll/.test(overflow) && view.left <= 0 && view.top <= 0 && view.right >= innerWidth && view.bottom >= innerHeight;

/** Rolled out of a list: it is there, and nobody sees it now. */
function rolledAway(el, box) {
  const x = box.x + box.width / 2, y = box.y + box.height / 2;
  for (let it = el.parentElement; it && it !== document.body; it = it.parentElement) {
    const view = it.getBoundingClientRect(), { overflow } = getComputedStyle(it);
    if (overflow === 'visible' || isScreen(overflow, view)) continue;
    if (x < view.left || x > view.right || y < view.top || y > view.bottom) return true;
  }
  return false;
}

/** The part that is not rolled out of a list. */
function visible(el, { left, top, right, bottom }) {
  for (let it = el.parentElement; it && it !== document.body; it = it.parentElement) {
    const view = it.getBoundingClientRect(), { overflow } = getComputedStyle(it);
    if (overflow === 'visible' || isScreen(overflow, view)) continue;
    [left, top, right, bottom] = [Math.max(left, view.left), Math.max(top, view.top), Math.min(right, view.right), Math.min(bottom, view.bottom)];
  }
  return { left, top, right, bottom, width: Math.max(0, right - left), height: Math.max(0, bottom - top) };
}

/** What is wrong with the buttons, fields and words at this screen size. */
function layout() {
  const finger = navigator.maxTouchPoints > 0, smallest = finger ? SMALLEST.finger : SMALLEST.mouse;
  const controls = [...document.querySelectorAll(CONTROLS)].filter(el => seen(el) && getComputedStyle(el).pointerEvents !== 'none' && !el.closest('[inert],[aria-hidden=true]'));
  const texts = [...document.querySelectorAll('body *')].filter(el => seen(el) && ownText(el) && !el.matches('script,style,option') && !controls.some(it => it.contains(el)));
  if (!controls.length && !texts.length) throw new Error('the page has no buttons, fields or words: what a game draws inside its canvas cannot be checked, look at a shot');
  const all = [...controls.map(el => ({ el, box: el.getBoundingClientRect(), control: true })), ...texts.map(el => ({ el, box: textBox(el), control: false }))]
    .filter(({ el, box }) => box.width > 0 && box.height > 0 && !rolledAway(el, box) && !behindDialog(el, box));
  const scrolls = el => { for (let it = el.parentElement; it; it = it.parentElement) if (/auto|scroll/.test(getComputedStyle(it).overflow)) return true; return false; };
  const out = [];
  for (const { el, box, control } of all) {
    const over = [box.left < -1 && 'left', box.right > innerWidth + 1 && 'right', box.top < -1 && 'top', box.bottom > innerHeight + 1 && 'bottom'].filter(Boolean);
    const gone = box.right <= 0 || box.left >= innerWidth || box.bottom <= 0 || box.top >= innerHeight;
    if (over.length && !scrolls(el) && (control || !gone)) { out.push(`${called(el)} is ${gone ? 'outside the screen' : 'cut off'} at the ${over.join(' and ')}`); continue; }
    if (gone) continue;
    if (control) {
      const by = cover(el, box.x + box.width / 2, box.y + box.height / 2);
      if (by) out.push(`${called(el)} is covered by ${called(by)}`);
      if (Math.min(box.width, box.height) < smallest) out.push(`${called(el)} is ${Math.round(box.width)}x${Math.round(box.height)}: at least ${smallest} px is needed for a ${finger ? 'finger' : 'mouse'}`);
    }
    const style = getComputedStyle(el);
    if (!el.matches('input,select,textarea') && /hidden|clip/.test(style.overflow) && ownText(el) && (el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1)) out.push(`the words of ${called(el)} do not fit in it`);
  }
  all.forEach((a, i) => all.slice(i + 1).forEach(b => {
    if (related(a.el, b.el)) return;
    const { w, h } = shared(visible(a.el, a.box), visible(b.el, b.box)), small = Math.min(a.box.width * a.box.height, b.box.width * b.box.height);
    if (w > 2 && h > 2 && w * h > small * 0.1) out.push(`${called(a.el)} and ${called(b.el)} lie on top of each other`);
  }));
  for (const ad of [...document.querySelectorAll(ADS.places)].filter(seen)) for (const { el, box, control } of all) {
    if (!control || related(ad, el)) continue;
    const { w, h } = shared(ad.getBoundingClientRect(), box), apart = Math.round(Math.hypot(Math.min(0, w), Math.min(0, h)));
    if (apart < ADS.apart) out.push(`an ad is ${apart} px from ${called(el)}: people press it by mistake, and ad networks ban for that; leave ${ADS.apart} px`);
  }
  const found = [...new Set(out)];
  return found.length > MOST_FOUND ? [...found.slice(0, MOST_FOUND), `and ${found.length - MOST_FOUND} more`] : found;
}

/** As when a person looks at another tab. The browser's own switch is not there without a window. */
function hide(away) {
  if (away) {
    Object.defineProperty(document, 'hidden', { configurable: true, get: () => true });
    Object.defineProperty(document, 'visibilityState', { configurable: true, get: () => 'hidden' });
    window.dispatchEvent(new Event('blur'));
  } else {
    delete document.hidden;
    delete document.visibilityState;
  }
  document.dispatchEvent(new Event('visibilitychange', { bubbles: true }));
  if (!away) window.dispatchEvent(new Event('focus'));
}
