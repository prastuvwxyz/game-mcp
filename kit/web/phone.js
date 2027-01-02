// The menu of a game of today is the hero's phone: pages for kit/web/screens.js that are apps. It needs phone.css.
//
//     tabs: [{ id: 'home', draw: home({ apps: [{ id: 'map', name: 'Map', icon: 'pin', colour: '#2fbf71', news: () => 0 }], top }) },
//            { id: 'map', draw: app(top, cityMap({ city, hero, places: () => [...], choose })) }, …]
//
// `top()` gives { clock: '23:41', bars: 3, power: 0.7 }. `back(screens)` goes to the home page first, then away with the phone.
import { make, sign } from './screens.js';

const status = ({ clock, bars = 4, power = 1, note = '' }) => { const el = make('div', { className: 'status' }, make('b', { textContent: clock }), make('span', { textContent: note }), make('i', { className: 'bars' }), make('i', { className: 'power' })); el.style.setProperty('--bars', bars); el.style.setProperty('--power', power); return el; };
const below = (screens, name, how) => make('button', { className: 'homebar', about: name, key: 'homebar', onclick: how });

export function back(screens, first = 'home') { const go = screens.go.bind(screens); screens.go = how => (how === 'back' && screens.at !== first ? screens.show(first) : how === 'next' || how === 'before' ? undefined : go(how)); return screens; }

export function home({ apps, top, note = () => null, away = 'Put it away' }) {
  return (page, screens) => {
    const said = note(), glass = make('div', { className: 'glass home' }, status(top()), make('time', { textContent: top().clock }), said ? make('button', { className: 'note', key: 'note', onclick: () => screens.show(said.app) }, sign(said.icon), make('b', { textContent: said.who }), make('span', { textContent: said.text })) : null,
      make('div', { className: 'apps' }, ...apps.map(it => { const news = it.news?.() ?? 0, el = make('button', { key: it.id, about: news ? `${it.name}, ${news}` : it.name, onclick: () => (it.open ? it.open() : screens.show(it.id)) }, make('i', {}, sign(it.icon)), make('span', { textContent: it.name }), news ? make('b', { className: 'dot', textContent: news }) : null); el.style.setProperty('--app', it.colour); return el; })));
    page.append(glass, below(screens, away, () => screens.shut()));
  };
}
/** Any page as an app, with its name above it. */
export const app = (top, name, draw, homeward = 'Home') => (page, screens) => { const inside = make('div', { className: 'inside' }); inside.dataset.rolls = ''; const glass = make('div', { className: 'glass' }, status(top()), make('header', {}, make('button', { className: 'to-home', about: homeward, key: 'home', onclick: () => screens.show('home') }, '‹'), make('h3', { textContent: name })), inside); page.append(glass, below(screens, homeward, () => screens.show('home'))); draw(inside, screens); };

/** The whole city. `places()`: [{ id, name, x, z, icon, colour }]; the chosen one gets the way on the map and on the road. */
export function cityMap({ city, hero, places, goal, choose, words }) {
  return (page, screens) => {
    const px = 720, box = make('div', { className: 'city' }), canvas = make('canvas', { width: px, height: px }), pen = canvas.getContext('2d'), edge = city.pitch * 0.35, s = px / (city.size + edge * 2), at = v => (v + edge) * s, all = places(), to = all.find(it => it.id === goal());
    pen.fillStyle = '#e9ecf2'; pen.fillRect(0, 0, px, px); pen.fillStyle = '#fff'; for (let i = 0; i <= city.blocks; i++) { const w = city.wide * s, a = at(i * city.pitch) - w / 2; pen.fillRect(a, 0, w, px); pen.fillRect(0, a, px, w); }
    pen.fillStyle = '#c3cad9'; for (const it of city.houses) pen.fillRect(at(it.x), at(it.z), it.w * s, it.d * s);
    if (to) { pen.strokeStyle = '#7a3cff'; pen.lineWidth = 13; pen.lineJoin = pen.lineCap = 'round'; pen.beginPath(); for (const [x, z] of [[hero.x, hero.z], ...city.way(hero, to)]) pen.lineTo(at(x), at(z)); pen.stroke(); }
    pen.save(); pen.translate(at(hero.x), at(hero.z)); pen.rotate(hero.turn); pen.beginPath(); pen.moveTo(0, -24); pen.lineTo(17, 18); pen.lineTo(0, 9); pen.lineTo(-17, 18); pen.closePath(); pen.fillStyle = '#1677ff'; pen.strokeStyle = '#fff'; pen.lineWidth = 6; pen.stroke(); pen.fill(); pen.restore();
    const pins = all.map(it => { const el = make('button', { key: `at-${it.id}`, className: 'at', about: it.name, onclick: () => { choose(it.id === goal() ? null : it.id); screens.draw(); } }, sign(it.icon)); el.style.cssText = `left:${at(it.x) / px * 100}%;top:${at(it.z) / px * 100}%;--app:${it.colour}`; el.setAttribute('aria-pressed', it.id === goal()); return el; });
    box.append(canvas, ...pins); page.append(box, make('p', { className: 'way' }, make('b', { textContent: to ? to.name : words.where }), make('span', { textContent: to ? `${Math.round(city.way(hero, to).reduce(([sum, last], it) => [sum + Math.hypot(it[0] - last[0], it[1] - last[1]), it], [0, [hero.x, hero.z]])[0] / 10) * 10} m` : words.tap })));
  };
}
