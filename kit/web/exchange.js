// What players sell to each other: offers, the cheapest first, and what was paid before. The rules, and the page.
import { make } from './screens.js';

export const FEE = 0.05;
export const cheapest = (offers, kind) => offers.filter(it => it.kind === kind).sort((a, b) => a.price - b.price);
const isCount = it => Number.isInteger(it) && it > 0, others = (offers, kind) => cheapest(offers, kind).filter(it => !it.isMine); // nobody buys from himself
/** What so many cost now, taken from the cheapest offers up; null when there are not so many. */
export function quote(offers, kind, many) { if (!isCount(many)) return null; let left = many, sum = 0; for (const it of others(offers, kind)) { const some = Math.min(left, it.count); sum += some * it.price; left -= some; if (!left) return sum; } return null; }
export function buy(market, purse, kind, many) {
  const sum = quote(market.offers, kind, many); if (sum === null) return 'few'; if (sum > purse.money) return 'money'; let left = many;
  for (const it of others(market.offers, kind)) { const some = Math.min(left, it.count); it.count -= some; left -= some; if (!left) break; } market.offers = market.offers.filter(it => it.count > 0);
  purse.money -= sum; purse.goods[kind] = (purse.goods[kind] ?? 0) + many; market.past[kind].push(Math.round(sum / many)); return null;
}
/** Mine goes to the others for a price; the fee is kept at once, so nobody can offer and take back without end. */
export function offer(market, purse, kind, many, price) { if (!isCount(many) || !(price > 0 && Number.isFinite(price))) return 'few'; const fee = Math.ceil(many * price * FEE); if ((purse.goods[kind] ?? 0) < many) return 'few'; if (purse.money < fee) return 'money'; purse.goods[kind] -= many; purse.money -= fee; market.offers.push({ kind, count: many, price, isMine: true }); return null; }
const gone = (market, it) => { const was = market.offers.length; market.offers = market.offers.filter(a => a !== it); return market.offers.length < was; };
/** Mine comes back; the fee does not. */
export function takeBack(market, purse, it) { if (it.isMine && gone(market, it)) purse.goods[it.kind] = (purse.goods[it.kind] ?? 0) + it.count; }
/** Somebody has bought mine. */
export function sold(market, purse, it) { if (it.isMine && gone(market, it)) { purse.money += it.count * it.price; market.past[it.kind].push(it.price); } }

const NS = 'http://www.w3.org/2000/svg';
function line(past, isLarge) { // the way of the price; the last one is named
  const w = 200, h = isLarge ? 90 : 50, low = Math.min(...past), high = Math.max(...past), at = past.map((v, i) => [(i / (past.length - 1)) * w, h - 6 - ((v - low) / (high - low || 1)) * (h - 12)]), svg = document.createElementNS(NS, 'svg'), d = at.map(it => it.map(v => v.toFixed(1)).join(' ')).join('L');
  svg.setAttribute('viewBox', `0 0 ${w} ${h}`); svg.setAttribute('preserveAspectRatio', 'none'); svg.setAttribute('aria-hidden', 'true'); svg.innerHTML = `${isLarge ? `<path class="fill" d="M0 ${h}L${d}L${w} ${h}Z"/>` : ''}<path class="line" vector-effect="non-scaling-stroke" d="M${d}"/>`; return svg;
}
/** `goods`: [{ id, name, picture }]. */
export function exchange({ market, purse, goods, words }) {
  let chosen = goods[0].id, many = 1;
  return (page, screens) => {
    const last = id => market.past[id].at(-1), change = id => { const past = market.past[id], was = past.at(-8) ?? past[0]; return Math.round((past.at(-1) / was - 1) * 100); }, act = done => () => { const why = done(); screens.draw(); if (why) screens.say(words.why[why]); };
    const list = make('div', { className: 'goods' }, ...goods.map(it => { const by = change(it.id), el = make('button', { key: it.id, onclick: () => { chosen = it.id; many = 1; screens.draw(); } }, make('i'), make('b', { textContent: it.name }), line(market.past[it.id].slice(-14)), make('span', { textContent: last(it.id).toLocaleString() }), make('em', { className: by < 0 ? 'down' : 'up', textContent: `${by < 0 ? '▼' : '▲'} ${Math.abs(by)}%` })); el.firstChild.style.backgroundImage = `url(${it.picture})`; el.setAttribute('aria-pressed', it.id === chosen); return el; })); list.dataset.rolls = '';
    const it = goods.find(a => a.id === chosen), offers = cheapest(market.offers, chosen), sum = quote(market.offers, chosen, many), have = purse.goods[chosen] ?? 0, mine = offers.find(o => o.isMine), price = Math.max(1, last(chosen) - 1), step = by => () => { many = Math.max(1, Math.min(99, many + by)); screens.draw(); };
    page.append(list, make('div', { className: 'detail' }, make('h3', { textContent: it.name }), make('div', { className: 'graph' }, line(market.past[chosen], true), make('small', { textContent: words.days })),
      make('ul', { className: 'offers' }, ...offers.slice(0, 3).map(o => make('li', {}, make('span', { textContent: `${o.count} ×` }), make('b', { textContent: `${o.price.toLocaleString()}${o.isMine ? ` · ${words.mine}` : ''}` })))),
      make('div', { className: 'count' }, make('button', { key: 'less', about: words.less, textContent: '−', onclick: step(-1) }), make('b', { textContent: many }), make('button', { key: 'more', about: words.more, textContent: '+', onclick: step(1) }), make('span', { textContent: `${words.have} ${have}` })),
      make('div', { className: 'acts' }, make('button', { className: 'main', key: 'do', disabled: sum === null || sum > purse.money, onclick: act(() => buy(market, purse, chosen, many)) }, `${words.buy} · ${sum === null ? '—' : sum.toLocaleString()}`), mine ? make('button', { key: 'sell', onclick: act(() => { takeBack(market, purse, mine); return null; }) }, `${words.back} · ${mine.count}`) : make('button', { key: 'sell', disabled: have < many, onclick: act(() => offer(market, purse, chosen, many, price)) }, `${words.sell} · ${(many * price).toLocaleString()}`))));
  };
}
