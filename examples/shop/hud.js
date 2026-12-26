// Everything that is text: the head line, what the first one wants, the buttons, the evening. It draws only what changed.
import { count } from './shop.js';
import { DAY, GOODS, IDS, NOTES, UPGRADES, canOrder, first, has, missing, pack, rent, total } from './rules.js';

export const rp = n => `Rp ${String(Math.abs(n)).replace(/\B(?=(\d{3})+$)/g, '.')}`;
const short = n => (n >= 1000 ? `${n / 1000}k` : String(n)), star = part => `<i class="star" style="--part:${Math.round(part * 100)}%"></i>`;
const clock = time => { const minute = Math.floor(7 * 60 + time / DAY * 14 * 60); return `${String(Math.floor(minute / 60)).padStart(2, '0')}:${String(Math.floor(minute % 60 / 10) * 10).padStart(2, '0')}`; };

export class Hud {
  #shown = new Map();
  /** `icons`: id → picture. `on(what)`: a button was pressed. */
  constructor(root, icons, on) {
    this.root = root; this.icons = icons;
    root.innerHTML = '<div id="head"></div><div id="bubble" hidden></div><div id="desk"></div><div id="sheet" hidden></div><div id="floats"></div>';
    for (const id of ['head', 'bubble', 'desk', 'sheet', 'floats']) this[id] = root.querySelector(`#${id}`);
    root.addEventListener('click', event => { const what = event.target.closest('button')?.dataset.do; if (what) on(what); });
  }
  /** New text only when it is another one: a button that is replaced under the finger is never clicked. */
  #put(element, html) {
    if (this.#shown.get(element) === html) return;
    this.#shown.set(element, html);
    const held = element.contains(document.activeElement) ? document.activeElement.dataset.do : null;
    element.innerHTML = html;
    if (held) element.querySelector(`[data-do="${held}"]`)?.focus();
  }
  /** Pixels the shop must not use. */
  get free() {
    const isLow = innerHeight < 480;
    return { top: isLow ? 8 : innerWidth < 700 ? 140 : 66, bottom: this.desk.offsetHeight + (isLow ? 0 : 14), left: 10, right: 10 };
  }
  #goods(shop) {
    const person = first(shop), wanted = person ? missing(person) : [], byPhone = has(shop, 'scooter');
    return `<div class="row goods">${IDS.map((id, i) => {
      const there = count(shop.slots, id), coming = shop.coming.filter(it => it.id === id).length;
      return `<div class="good${wanted.includes(id) ? ' wanted' : ''}${there ? '' : ' none'}"><button data-do="good:${id}" aria-label="${GOODS[id].name}, ${there} left"><img src="${this.icons[id]}" alt=""><b>${GOODS[id].name}</b><span>${there ? `${there} left` : 'none left'}</span><kbd>${i + 1}</kbd></button>${byPhone ? `<button class="more" data-do="order:${id}" ${canOrder(shop, id) ? '' : 'disabled'}>${coming ? 'on its way' : `order ${pack(shop, id) || ''}`}</button>` : ''}</div>`;
    }).join('')}</div>`;
  }
  #desk(shop) {
    const person = first(shop);
    if (person?.stage === 'change') return `<div class="till"><p><span>Total</span><b>${rp(total(person.bag))}</b></p><p><span>${person.name} gives</span><b>${rp(person.paid)}</b></p><p class="given"><span>Your change</span><b>${rp(person.given)}</b></p></div>
      <div class="row notes">${NOTES.filter(it => it < person.paid).map(it => `<button class="note" data-do="note:${it}" style="--hue:${NOTES.indexOf(it) * 47 + 20}">${short(it)}</button>`).join('')}<button class="pill" data-do="back" ${person.given ? '' : 'disabled'}>Take back <kbd>Backspace</kbd></button><button class="pill go" data-do="give" ${person.given ? '' : 'disabled'}>Give change <kbd>Enter</kbd></button></div>`;
    if (person?.stage === 'lend') return `<div class="ask"><p>&ldquo;${person.look % 2 ? 'I left my money at home.' : 'Payday is on Friday.'} Can I pay the ${rp(total(person.bag))} later?&rdquo;</p><div class="row"><button class="pill" data-do="no">Sorry, no <kbd>N</kbd></button><button class="pill go" data-do="yes">Write it down <kbd>Y</kbd></button></div></div>`;
    const isShort = person && missing(person).some(id => !count(shop.slots, id));
    return `${this.#goods(shop)}<div class="row"><button class="pill${isShort ? ' go' : ''}" data-do="sorry" ${person ? '' : 'disabled'}>That is all I have <kbd>Space</kbd></button></div>`;
  }
  #evening(shop) {
    const { lines, money } = shop.book, next = rent(shop.book.day + 1), { served, lost } = shop.today, owed = shop.debts.reduce((sum, it) => sum + it.sum, 0);
    return `<header><h2>Evening, day ${shop.book.day}</h2><p>${served} served${lost ? `, ${lost} left without buying` : ', nobody left angry'}</p></header>
      ${shop.late ? `<p class="alarm">The rent could not be paid. If that happens again tomorrow, the shop closes.</p>` : ''}
      <section class="book"><h3>The book</h3><dl>${Object.entries(lines).map(([why, sum]) => `<dt>${why}</dt><dd class="${sum < 0 ? 'out' : ''}">${sum < 0 ? '&minus;' : '+'}${rp(sum)}</dd>`).join('')}<dt class="sum">In the till</dt><dd class="sum">${rp(money)}</dd></dl><p class="hint">Rent tomorrow: ${rp(next)}${owed ? `<br>Neighbours owe you ${rp(owed)}` : ''}</p></section>
      <section><h3>Fill the shelves</h3><div class="orders">${IDS.map((id, i) => { const slot = shop.slots.find(it => it.item === id), many = pack(shop, id); return `<button data-do="order:${id}" ${canOrder(shop, id) ? '' : 'disabled'}><img src="${this.icons[id]}" alt=""><b>${GOODS[id].name}</b><span class="fill"><i style="width:${slot.count / slot.room * 100}%"></i></span><span>${slot.count} of ${slot.room}</span><em>${many ? `+${many}: ${rp(GOODS[id].cost * many)}` : 'full'}</em><kbd>${i + 1}</kbd></button>`; }).join('')}</div></section>
      <section><h3>For the shop</h3><div class="wishes">${Object.entries(UPGRADES).map(([id, it]) => `<button data-do="buy:${id}" class="${has(shop, id) ? 'owned' : ''}" ${has(shop, id) || money < it.price ? 'disabled' : ''}><b>${it.name}</b><span>${it.does}</span><em>${has(shop, id) ? 'yours' : rp(it.price)}</em></button>`).join('')}</div></section>
      <footer><button class="pill go" data-do="open">Open the shop, day ${shop.book.day + 1} <kbd>Enter</kbd></button></footer>`;
  }
  draw(shop, scene) {
    const { stars, book } = shop, isOpen = scene === 'open';
    this.root.dataset.scene = scene;
    this.#put(this.head, `<p class="money"><b>${rp(book.money)}</b></p><p class="day">Day ${book.day}<span>${shop.scene === 'open' ? clock(shop.time) : 'closed'}</span></p><p class="stars" aria-label="${stars} stars">${[0, 1, 2, 3, 4].map(i => star(Math.max(0, Math.min(1, stars - i)))).join('')}</p>`);
    this.#put(this.desk, isOpen ? this.#desk(shop) : '');
    this.sheet.hidden = isOpen;
    if (!isOpen) this.#put(this.sheet, scene === 'title' ? `<div class="card"><h1>Corner Shop</h1><p>People come in, you fill their bag and give change.<br>In the evening the rent is due.</p><button class="pill go" data-do="begin">${book.day > 1 || shop.time > 1 ? `Go on with day ${book.day}` : 'Open the shop'} <kbd>Enter</kbd></button>${book.day > 1 ? '<button class="pill" data-do="again">Start again</button>' : ''}</div>`
      : scene === 'over' ? `<div class="card"><h1>The shop closes</h1><p>Two evenings without rent, after ${book.day} days.<br>${shop.unpaid ? `Neighbours never paid back ${rp(shop.unpaid)}.` : 'Order less of what people do not ask for.'}</p><button class="pill go" data-do="again">Try again <kbd>Enter</kbd></button></div>`
        : `<div class="evening">${this.#evening(shop)}</div>`);
  }
  /** What the first one wants, over their head. After the camera has moved. */
  point(shop, scene, headOf) {
    const person = scene === 'open' ? first(shop) : null, at = person && person.stage !== 'lend' ? headOf(person.id) : null;
    this.bubble.hidden = !at;
    if (!at) return;
    this.#put(this.bubble, `<b>${person.name}</b><div>${Object.entries(person.wants).map(([id, many]) => { const got = person.bag[id] ?? 0; return `<span class="${got >= many ? 'done' : count(shop.slots, id) ? '' : 'none'}"><img src="${this.icons[id]}" alt="${GOODS[id].name}">${got >= many ? '&#10003;' : `&times;${many - got}`}</span>`; }).join('')}</div><i class="patience${person.patience < 14 ? ' low' : ''}"><u style="width:${Math.max(0, Math.round(person.patience / 42 * 40) * 2.5)}%"></u></i>`);
    const wide = this.bubble.offsetWidth / 2 + 8;
    this.bubble.style.transform = `translate(${Math.max(wide, Math.min(innerWidth - wide, at.x))}px, ${Math.max(this.bubble.offsetHeight + 8, at.y - 12)}px) translate(-50%, -100%)`;
  }
  /** A word that rises; it lives in the time of the game. */
  float(text, kind, at) {
    const it = document.createElement('span'); it.className = kind; it.textContent = text;
    it.style.left = `${Math.max(90, Math.min(innerWidth - 90, at?.x ?? innerWidth / 2))}px`; it.style.top = `${Math.max(90, at?.y ?? innerHeight * 0.4)}px`; it.age = 0;
    while (this.floats.children.length > 3) this.floats.firstChild.remove();
    this.floats.append(it);
  }
  step(dt) { for (const it of [...this.floats.children]) { it.age += dt; if (it.age > 1.7) it.remove(); else { it.style.transform = `translate(-50%, ${-38 * (1 - (1 - it.age / 1.7) ** 3)}px)`; it.style.opacity = Math.min(1, (1.7 - it.age) * 2.5); } } }
}
