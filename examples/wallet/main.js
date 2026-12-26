// The page only asks and shows. What a thing costs and who owns it is known by the server alone.
import { fox, picture, wood } from './fox.js';

const PACKS = { pouch: ['Pouch', 100, 15000], chest: ['Chest', 500, 65000], cart: ['Cart', 1000, 119000] };
const THINGS = { scarf: ['Scarf', 60], hat: ['Star hat', 120], lantern: ['Lantern', 250], wings: ['Moth wings', 600] };
const WORDS = { Purchase: 'Bought gems', AdReward: 'Watched an ad', Spend: 'Spent', Refund: 'Money back', Quest: 'Quest' };
const $ = id => document.getElementById(id), rp = n => `Rp\u00a0${String(n).replace(/\B(?=(\d{3})+$)/g, '.')}`;
const kept = (name, make) => { let it = localStorage.getItem(name); if (!it) localStorage.setItem(name, it = make()); return it; };
const player = kept('fox-player', () => crypto.randomUUID());

/** Wishes without an answer yet: { [what]: key }. The key is made once and lives through a lost line and a reload. */
const wishes = JSON.parse(kept('fox-wishes', () => '{}'));
const remember = () => localStorage.setItem('fox-wishes', JSON.stringify(wishes));
let me = null, bill = null, words = '';

class Refused extends Error {}
/** An answer, a refusal by the server, or no answer at all: three different things. */
async function ask(path, body = {}) {
  const answer = await fetch(path, { method: 'POST', headers: { 'x-player': player }, body: JSON.stringify(body) });
  const it = await answer.json();
  if (!answer.ok) throw new Refused(it.error);
  return it;
}
async function refresh() { me = await ask('/api/me'); draw(); }

async function fulfil(what) {
  const [kind, name] = what.split(':');
  try {
    if (kind === 'buy') { await ask('/api/buy', { thing: name, id: wishes[what] }); words = `The fox wears the ${THINGS[name][0].toLowerCase()}.`; }
    if (kind === 'pay') { await ask('/api/order', { pack: name, id: wishes[what] }); bill = { what, id: wishes[what], pack: name }; draw(); return; }
    if (kind === 'ad') { await ask('/bank/ad', { id: wishes[what] }); words = 'Thank you for watching: 10 gems.'; }
  } catch (error) {
    if (!(error instanceof Refused)) { words = 'No connection. It will be tried again.'; draw(); return; } // the wish stays
    words = error.message[0].toUpperCase() + error.message.slice(1) + '.';
  }
  delete wishes[what]; remember();
  await refresh();
}
function wish(what) { wishes[what] ??= crypto.randomUUID(); remember(); return fulfil(what); }
const again = () => Object.keys(wishes).filter(what => !what.startsWith('pay')).forEach(fulfil);

async function settle(isPaid) {
  const { what, id, pack } = bill;
  try { if (isPaid) await ask('/bank/pay', { id }); } catch (error) { words = error instanceof Refused ? `${error.message}.` : 'No connection. Press Pay again: you pay once.'; draw(); return; }
  words = isPaid ? `${PACKS[pack][1]} gems are yours.` : 'Nothing was paid.';
  bill = null; delete wishes[what]; remember();
  await refresh();
}
const ACTS = {
  buy: thing => wish(`buy:${thing}`), pay: pack => wish(`pay:${pack}`), ad: () => wish('ad:view'),
  settle: how => settle(how === 'yes'),
  refund: async id => { await ask('/bank/refund', { id }); words = 'The money went back, and the gems with it.'; await refresh(); },
};
document.addEventListener('click', event => {
  const [name, about] = (event.target.closest('button')?.dataset.do ?? '').split(' ');
  ACTS[name]?.(about)?.catch(() => { words = 'No connection.'; draw(); });
});

const put = (id, html) => { if ($(id).dataset.is !== html) { $(id).innerHTML = html; $(id).dataset.is = html; } };
const gem = '<svg class="gem" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3h12l5 7-11 12L1 10z" fill="#4fd1c5"/><path d="M6 3l3 7h6l3-7M9 10l3 12 3-12M1 10h22" fill="none" stroke="#14746b" stroke-width="1.4"/></svg>';
function draw() {
  if (!me) return;
  const all = me.paid + me.free, refunded = new Set(me.book.filter(it => it.reason === 'Refund').map(it => it.for));
  put('fox', fox(me.owned));
  put('purse', `${gem}<b>${all}</b>${me.paid < 0 ? '<span>a refund is open</span>' : ''}`);
  $('told').textContent = words;
  put('things', Object.entries(THINGS).map(([id, [name, price]]) => `<button data-do="buy ${id}" ${me.owned.includes(id) ? 'disabled' : ''}>${picture(id)}<b>${name}</b><span>${me.owned.includes(id) ? 'yours' : `${gem}${price}`}</span></button>`).join(''));
  put('packs', Object.entries(PACKS).map(([id, [name, gems, price]]) => `<button data-do="pay ${id}"><b>${name}</b><span>${gem}${gems}</span><em>${rp(price)}</em></button>`).join(''));
  put('book', me.book.length ? me.book.map(it => `<li><span>${WORDS[it.reason]}${it.reason === 'Spend' ? `: ${THINGS[it.for][0]}${it.paid ? '' : ', free gems'}` : ''}</span>${it.reason === 'Purchase' && !refunded.has(it.for) ? `<button data-do="refund ${it.for}">Ask money back</button>` : ''}<b class="${it.amount < 0 ? 'out' : ''}">${it.amount < 0 ? '&minus;' : '+'}${Math.abs(it.amount)}</b></li>`).join('') : '<li>Nothing yet. The first ten gems are one advertisement away.</li>');
  $('bank').hidden = !bill;
  if (bill) put('bill', `<h2>Pretend bank</h2><p>${PACKS[bill.pack][1]} gems for <b>${rp(PACKS[bill.pack][2])}</b>.<br>No real money moves. The bank tells the server twice.</p><div><button data-do="settle no">Not now</button><button class="go" data-do="settle yes">Pay ${rp(PACKS[bill.pack][2])}</button></div>`);
}
put('wood', wood);
addEventListener('online', again);
setInterval(() => { if (Object.keys(wishes).some(it => !it.startsWith('pay'))) again(); }, 3000);
window.game = {
  get scene() { return !me ? 'loading' : bill ? 'bank' : 'shop'; },
  get state() { return me && { paid: me.paid, free: me.free, owned: me.owned, lines: me.book.length, waiting: Object.keys(wishes).length, told: words }; },
  press() {}, hold() {}, step() {},
};
refresh().then(again).catch(() => { $('told').textContent = 'The shop does not answer. Is the server running?'; });
