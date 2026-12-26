import { THINGS, buy, cost, load, most, newStand, pass, rate, sauceFor, save, sell, skewer as aSkewer, startOver } from './satay-rules.js';
import { Floats } from './floats.js';
import { skewer } from './pictures.js';

const PLACE = 'night-market-satay';
const long = seconds => (seconds >= 3600 ? `${Math.floor(seconds / 3600)} h ${Math.floor(seconds % 3600 / 60)} min` : seconds >= 60 ? `${Math.floor(seconds / 60)} min` : `${Math.max(1, Math.ceil(seconds))} s`);

export class Satay {
  constructor(box, { isManual }) {
    this.box = box; this.time = 0; this.written = 0; this.heat = 0; this.floats = new Floats(); this.isManual = isManual; this.stand = newStand();
    let note = '';
    try {
      const old = isManual ? null : localStorage.getItem(PLACE);
      if (old) { const back = load(old, Date.now()); this.stand = back.stand; if (back.seconds > 60 && back.earned.compare(0)) note = `While you were away for ${long(back.seconds)}: ${back.earned}`; }
    } catch { /* a broken or forbidden save: begin again */ }
    box.innerHTML = `<div class="satay"><div class="cook"><div><div class="money"></div><div class="rate"></div></div><button class="fire" aria-label="Sell a skewer"><svg viewBox="0 0 400 260" preserveAspectRatio="xMidYMid meet"><defs><linearGradient id="ember" x2="0" y2="1"><stop stop-color="#ffdf7a"/><stop offset=".45" stop-color="#ff7a2a"/><stop offset="1" stop-color="#8a1f16"/></linearGradient><radialGradient id="warm"><stop stop-color="#ff8a3a" stop-opacity=".55"/><stop offset="1" stop-color="#ff8a3a" stop-opacity="0"/></radialGradient></defs><ellipse class="heat" cx="200" cy="165" rx="200" ry="95" fill="url(#warm)"/><path d="M48 158H352L334 214H66Z" fill="#23201f"/><path d="M62 150H338V172H62Z" fill="url(#ember)"/>${Array.from({ length: 15 }, (_, i) => `<ellipse cx="${72 + i * 18.4}" cy="${163 + i % 3 * 3}" rx="11" ry="7" fill="${['#3a2420', '#5c2a1e', '#2a1c1a'][i % 3]}"/>`).join('')}<g class="sticks"></g><path d="M48 158H352" stroke="#4a4543" stroke-width="6" stroke-linecap="round"/><path d="M84 214 72 250M316 214l12 36" stroke="#23201f" stroke-width="9" stroke-linecap="round"/><g class="smoke"></g></svg></button></div><div class="shop"><div class="note" ${note ? '' : 'hidden'}>${note}</div>${THINGS.map((it, i) => `<button class="thing" data-id="${it.id}"><b>${i + 1}&ensp;${it.name}</b><span class="count"></span><small></small><span class="price"></span><div class="bar"><i></i></div></button>`).join('')}<button class="pill go sauce" hidden></button></div></div>`;
    this.things = THINGS.map((it, i) => ({ it, button: box.querySelectorAll('.thing')[i] }));
    box.querySelector('.fire').addEventListener('pointerdown', event => this.sell(event));
    box.querySelector('.shop').addEventListener('click', event => { const id = event.target.closest('.thing')?.dataset.id; if (id) this.buy(id, event.shiftKey); if (event.target.closest('.sauce')) this.key('KeyS'); });
    this.keep = () => { if (!isManual) try { localStorage.setItem(PLACE, save(this.stand, Date.now())); } catch { /* full or forbidden */ } };
    addEventListener('pagehide', this.keep);
  }
  close() { this.keep(); removeEventListener('pagehide', this.keep); }
  get scene() { return 'play'; }
  get state() { const { stand } = this; return { money: String(stand.money), rate: String(rate(stand)), owned: { ...stand.owned }, skewers: stand.skewers, sauce: stand.sauce, nextSauce: sauceFor(stand) }; }

  sell(event) {
    const got = sell(this.stand); this.heat = 1;
    const cook = this.box.querySelector('.cook'), { left, top } = cook.getBoundingClientRect();
    this.floats.add(cook, `+${got}`, 'coin', `left:${event ? event.clientX - left - 15 : cook.clientWidth / 2 + (this.stand.skewers * 2 % 5 - 2) * 62}px;top:${event ? event.clientY - top - 40 : cook.clientHeight * 0.55}px`);
    this.written = 0;
  }
  buy(id, isAll) { const it = THINGS.find(thing => thing.id === id); if (buy(this.stand, id, isAll ? most(this.stand, it) : 1)) this.written = 0; }
  key(code) {
    if (code === 'Space') this.sell();
    const it = THINGS[Number(code.replace('Digit', '')) - 1]; if (it) this.buy(it.id);
    if (code === 'KeyS' && startOver(this.stand)) this.written = 0;
  }
  step(dt) { this.floats.step(dt); pass(this.stand, dt); this.time += dt; this.heat = Math.max(0, this.heat - dt * 3); this.written -= dt; if (this.time % 10 < dt) this.keep(); }
  draw() {
    this.floats.draw();
    const grills = Math.min(9, 3 + Math.floor(Math.log2(1 + this.stand.owned.nephew + this.stand.owned.grill * 3))), turn = this.time * 1.5;
    this.box.querySelector('.sticks').innerHTML = Array.from({ length: grills }, (_, i) => skewer(200 + (i - (grills - 1) / 2) * 31, 118 - this.heat * 5 * (i % 2 ? 1 : 0.4), Math.sin(turn + i * 1.7) * 3, Math.floor((turn / 4 + i * 0.37) % 2))).join('');
    this.box.querySelector('.smoke').innerHTML = Array.from({ length: 6 }, (_, i) => { const t = (this.time * 0.35 + i / 6) % 1; return `<circle cx="${110 + i * 36 + Math.sin(t * 5 + i) * 13}" cy="${90 - t * 85}" r="${7 + t * 16}" fill="#fff" opacity="${0.13 * (1 - t) + this.heat * 0.08 * (1 - t)}"/>`; }).join('');
    this.box.querySelector('.heat').setAttribute('opacity', 0.6 + Math.sin(this.time * 5) * 0.1 + this.heat * 0.4);
    if (this.written > 0) return;
    this.written = 0.1; // ten times a second is enough for the eye
    const { stand } = this, each = rate(stand), text = (at, value) => { if (at.textContent !== value) at.textContent = value; };
    text(this.box.querySelector('.money'), String(stand.money.e >= 3 ? stand.money : stand.money.floor())); text(this.box.querySelector('.rate'), `${each} a second   ·   ${aSkewer(stand)} a skewer (Space)${stand.sauce ? `   ·   ${stand.sauce} sauce` : ''}`);
    for (const { it, button } of this.things) {
      const bill = cost(stand, it), can = stand.money.isAtLeast(bill), wait = each.compare(0) ? bill.minus(stand.money).over(each).number() : Infinity;
      button.disabled = !can; text(button.querySelector('.count'), String(stand.owned[it.id] || '')); text(button.querySelector('.price'), String(bill)); text(button.querySelector('small'), can || !(wait < 24 * 3600) ? it.does : `in ${long(wait)}`);
      button.querySelector('.bar i').style.width = `${(stand.owned[it.id] % 25) * 4}%`;
    }
    const more = sauceFor(stand), sauce = this.box.querySelector('.sauce'); sauce.hidden = !more; text(sauce, `Start over with ${more} more sauce: +${more * 10} % on everything (S)`);
  }
}
