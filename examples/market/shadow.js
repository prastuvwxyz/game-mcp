import { CARDS, FOES, amountOf, bestTurn, canPlay, endTurn, newGame, plan, play, take } from './shadow-rules.js';
import { Floats } from './floats.js';
import { puppet, tree } from './pictures.js';

const ICONS = { hit: '<path d="M6 34 30 8l6-4-3 7L9 37ZM4 28l10 10" fill="#a3201f" stroke="#a3201f" stroke-width="2"/>', guard: '<path d="M20 4 35 9C36 24 30 33 20 38 10 33 4 24 5 9Z" fill="#2b6ca3"/>', burn: '<path d="M20 3C24 12 34 17 32 28 30 36 25 38 20 38S9 35 8 27C8 20 13 19 13 13 17 15 19 10 20 3Z" fill="#e0701f"/>', draw: '<rect x="8" y="8" width="17" height="25" rx="3" fill="#7a3b86"/><rect x="16" y="5" width="17" height="25" rx="3" fill="#b573c0"/>', strong: '<path d="M20 4 34 20H26V36H14V20H6Z" fill="#a3201f"/>', thorns: '<path d="M20 2 25 14 38 20 25 26 20 38 15 26 2 20 15 14Z" fill="#2f8f6b"/>', energy: '<path d="M23 2 7 23H18L15 38 33 16H21Z" fill="#e58a35"/>' };
const iconOf = card => { const [it] = card.effects; return `<svg viewBox="0 0 40 40">${ICONS[it.do === 'put' ? it.what : it.do]}</svg>`; };

const ME = { weak: 'Weak', strong: 'Strong', burn: 'Burn', thorns: 'Thorns' };
/** The words come from the same data as the effect, and the number from the same sum. */
function words(state, effects, who = 'me') {
  const list = effects.map(it => {
    if (it.do === 'hit') return `Hit ${amountOf(state, it)}`;
    if (it.do === 'guard') return `Guard ${it.amount}`;
    if (it.do === 'put') return `${it.to === who ? 'Get' : 'Give'} ${ME[it.what].toLowerCase()} ${it.amount}`;
    return { draw: `Draw ${it.amount}`, energy: `Get ${it.amount} energy`, hurt: `Lose ${it.amount} life` }[it.do];
  });
  return Object.entries(Object.groupBy(list, it => it)).map(([text, all]) => (all.length > 1 ? `${text}, ${all.length} times` : text)).join('. ');
}

export class Shadow {
  constructor(box, { seed }) {
    this.box = box; this.first = seed; this.waiting = []; this.wait = 0; this.time = 0; this.blow = { me: 0, foe: 0 }; this.floats = new Floats();
    box.innerHTML = `<div class="shadow"><div class="screen"><svg viewBox="-200 -150 400 210" preserveAspectRatio="xMidYMax meet"><ellipse cx="0" cy="52" rx="230" ry="9" fill="#5b1e1e55"/><g class="tree" transform="translate(0 6) scale(.8)" opacity=".28">${tree}</g><g class="hero"></g><g class="other"></g></svg><div class="body me"></div><div class="body foe"></div><div class="next"></div></div><div class="table"><div class="energy"></div><div class="hand"></div><button class="pill go end">End turn <span class="key">E</span></button></div></div>`;
    this.at = Object.fromEntries(['screen', 'hero', 'other', 'me', 'foe', 'next', 'energy', 'hand', 'end'].map(it => [it, box.querySelector(`.${it}`)]));
    box.addEventListener('click', this.click = event => {
      const button = event.target.closest('button'); if (!button) return;
      if (button.dataset.card) this.playCard(Number(button.dataset.card)); else if (button.dataset.take !== undefined) this.key(`Digit${button.dataset.take}`); else if (button.classList.contains('end')) this.key('KeyE'); else if (button.classList.contains('again')) this.key('Enter');
    });
    this.begin();
  }
  close() { this.box.removeEventListener('click', this.click); }
  begin() { this.game = newGame(this.first++); this.show(); }
  get scene() { return this.waiting.length ? 'fight' : this.game.scene; }
  get state() { const { me, foe, energy, hand, fight, turn, prizes } = this.game; return { fight: fight + 1, turn: turn + 1, hp: me.hp, guard: me.guard, foe: foe.hp, energy, hand, prizes, isBusy: this.waiting.length > 0 }; }

  playCard(index) { if (!this.waiting.length && canPlay(this.game, index)) this.tell(play(this.game, index)); }
  key(code) {
    if (this.waiting.length) return;
    const { game } = this, number = Number(code.replace('Digit', ''));
    if (game.scene === 'fight') {
      if (number) this.playCard(number - 1);
      if (code === 'KeyE' || code === 'Enter') this.tell(endTurn(game));
      if (code === 'KeyB') { const [best] = bestTurn(game); this.tell(best === undefined ? endTurn(game) : play(game, best)); } // the bot plays one card
    } else if (game.scene === 'prize' && (number >= 1 && number <= 4)) { take(game, game.prizes[number - 1] ?? null); this.show(); }
    else if (code === 'Enter' && ['won', 'lost'].includes(game.scene)) this.begin();
  }
  /** The rules are done already; the picture plays their log. */
  tell(log) { this.waiting = log.filter(it => ['hit', 'hurt', 'guard', 'put'].includes(it.do)); this.wait = 0; this.show(!this.waiting.length); }
  step(dt) {
    this.time += dt; this.floats.step(dt);
    for (const who of ['me', 'foe']) this.blow[who] = Math.max(0, this.blow[who] - dt * 5);
    if (!this.waiting.length || (this.wait -= dt) > 0) return;
    const it = this.waiting.shift(); this.wait = 0.24;
    if (it.do === 'hit' && !it.isBack) this.blow[it.to === 'me' ? 'foe' : 'me'] = 1;
    const isBlow = 'took' in it, text = isBlow ? (it.took ? `-${it.took}` : 'blocked') : it.do === 'guard' ? `guard ${it.amount}` : `${it.what} ${it.amount}`;
    this.floats.add(this.at.screen, text, `hit ${isBlow ? '' : 'kind'}`, `${it.to === 'me' ? 'left' : 'right'}: ${24 + (this.waiting.length % 3) * 5}%; top: ${34 + (this.waiting.length % 2) * 10}%`);
    if (!this.waiting.length) this.show();
  }
  draw() {
    this.floats.draw();
    const sway = Math.sin(this.time * 2.2), { me, foe } = this.blow, { game } = this;
    this.at.hero.setAttribute('transform', `translate(${-112 + me * 60} ${8 + sway}) rotate(${sway * 0.8 + me * 7}) scale(1.02)`);
    this.at.other.setAttribute('transform', `translate(${112 - foe * 60} ${8 - sway}) rotate(${sway * 0.9 - foe * 7}) scale(-1.02 1.02)`);
    const picture = `${Math.round(me * 6)}|${Math.round(foe * 6)}|${game.fight}|${Math.round(sway * 3)}`;
    if (picture === this.drawn) return;
    this.drawn = picture;
    this.at.hero.innerHTML = puppet('hero', -28 - me * 66 + sway * 4); this.at.other.innerHTML = puppet(['monkey', 'ogre', 'giant'][game.fight], -24 - foe * 70 - sway * 4);
  }
  show(isAll = true) {
    const { game, at } = this, side = (it, name) => `<b>${name}</b> ${it.hp} of ${it.most}<div class="life"><i style="width:${it.hp / it.most * 100}%"></i></div><div class="signs">${it.guard ? `<span>Guard ${it.guard}</span>` : ''}${Object.entries(ME).filter(([key]) => it[key]).map(([key, text]) => `<span>${text} ${it[key]}</span>`).join('')}</div>`;
    at.me.innerHTML = side(game.me, 'You'); at.foe.innerHTML = side(game.foe, FOES[game.fight].name);
    at.next.hidden = game.scene !== 'fight'; at.next.textContent = `Next: ${words(game, plan(game), 'foe')}`; at.energy.textContent = `${game.energy}/3`;
    const middle = (game.hand.length - 1) / 2;
    at.hand.innerHTML = game.hand.map((id, i) => `<button class="card" data-card="${i}" style="position:relative;--turn:${(i - middle) * 3}deg;--down:${Math.abs(i - middle) ** 2 * 3}px" ${canPlay(game, i) ? '' : 'disabled'}><i>${CARDS[id].cost}</i><b>${CARDS[id].name}</b>${iconOf(CARDS[id])}<p>${words(game, CARDS[id].effects)}</p></button>`).join('');
    this.box.querySelector('.say')?.remove();
    if (!isAll || this.waiting.length || game.scene === 'fight') return;
    const say = document.createElement('div'); say.className = 'say';
    say.innerHTML = game.scene === 'prize' ? `<h2>The ${FOES[game.fight].name.toLowerCase()} falls. Take a card.</h2><div class="offers">${game.prizes.map((id, i) => `<button class="card" data-take="${i + 1}"><i>${CARDS[id].cost}</i><b>${CARDS[id].name}</b>${iconOf(CARDS[id])}<p>${words(game, CARDS[id].effects)}</p></button>`).join('')}</div><button class="pill" data-take="4">Take none</button>` : `<h2>${game.scene === 'won' ? 'The giant falls. The crowd stands up.' : 'The lamp goes out.'}</h2><button class="pill go again">Play again <span class="key">Enter</span></button>`;
    this.box.append(say);
  }
}
