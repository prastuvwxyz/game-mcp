// A wheel to choose from in the middle of the action: held open while time goes slowly, chosen by a direction, not by
// steps. For a stick, the mouse, a thumb or the arrow keys. It needs kit/web/phone.css. No rule here but the choice.
//
//     const wheel = new Wheel(document.body, { items: () => [{ id: 'smoke', name: 'Smoke', picture, count: 2 }], choose: id => { … } });
//     wheel.open(); wheel.point(dx, dy); wheel.shut();        // while wheel.isOpen: time * 0.2
export const slice = (dx, dy, many) => (Math.round(Math.atan2(dx, -dy) / (2 * Math.PI) * many) + many) % many;

const NS = 'http://www.w3.org/2000/svg', at = (a, r) => [50 + Math.sin(a) * r, 50 - Math.cos(a) * r];
function ring(from, to, inner, outer) { const [a, b, c, d] = [at(from, outer), at(to, outer), at(to, inner), at(from, inner)].map(it => it.map(v => v.toFixed(2)).join(' ')); return `M${a}A${outer} ${outer} 0 0 1 ${b}L${c}A${inner} ${inner} 0 0 0 ${d}Z`; }

export class Wheel {
  isOpen = false; chosen = 0;

  constructor(into, { items, choose = () => {}, label = 'Wheel' }) {
    Object.assign(this, { items, choose }); this.root = into.appendChild(document.createElement('div')); this.root.className = 'wheel'; this.root.hidden = true; this.root.setAttribute('role', 'listbox'); this.root.setAttribute('aria-label', label);
    const from = e => { const b = this.root.getBoundingClientRect(); this.point(e.clientX - b.left - b.width / 2, e.clientY - b.top - b.height / 2, b.width * 0.06); };
    this.root.addEventListener('pointermove', from); this.root.addEventListener('pointerdown', from); this.root.addEventListener('pointerup', e => { const b = this.root.getBoundingClientRect(), off = Math.hypot(e.clientX - b.left - b.width / 2, e.clientY - b.top - b.height / 2) / b.width; from(e); this.shut(off > 0.12 && off < 0.6); }); // in the middle or far outside: nothing
  }
  open() { this.isOpen = true; this.root.hidden = false; this.draw(); }
  /** With `false` it changes nothing. */
  shut(isSure = true) { if (!this.isOpen) return; this.isOpen = false; this.root.hidden = true; const it = this.items()[this.chosen]; if (isSure && it && it.count !== 0) this.choose(it.id); }
  /** A little push says nothing: the thumb lies there. */
  point(dx, dy, dead = 0.3) { if (Math.hypot(dx, dy) < dead) return; const next = slice(dx, dy, this.items().length); if (next !== this.chosen) { this.chosen = next; this.draw(); } }
  turn(by) { const many = this.items().length; this.chosen = (this.chosen + by + many) % many; this.draw(); }

  draw() {
    const all = this.items(), step = 2 * Math.PI / all.length, svg = document.createElementNS(NS, 'svg'), it = all[this.chosen]; svg.setAttribute('viewBox', '0 0 100 100');
    all.forEach((_, i) => { const path = document.createElementNS(NS, 'path'), isIt = i === this.chosen; path.setAttribute('d', ring((i - 0.5) * step + 0.025, (i + 0.5) * step - 0.025, isIt ? 23 : 24, isIt ? 49.5 : 47)); path.setAttribute('class', isIt ? 'on' : all[i].count === 0 ? 'none' : ''); svg.append(path); });
    const seats = all.map((a, i) => { const el = document.createElement('div'), [x, y] = at(i * step, 36); el.className = a.count === 0 ? 'none' : ''; el.setAttribute('role', 'option'); el.setAttribute('aria-selected', i === this.chosen); el.setAttribute('aria-label', a.name); el.style.cssText = `left:${x}%;top:${y}%`; const picture = document.createElement('i'); picture.style.backgroundImage = `url(${a.picture})`; el.append(picture); if (a.count !== undefined) { const b = document.createElement('b'); b.textContent = a.count; el.append(b); } return el; });
    const middle = document.createElement('p'); middle.innerHTML = '<strong></strong><span></span>'; middle.firstChild.textContent = it.name; middle.lastChild.textContent = it.about ?? ''; this.root.replaceChildren(svg, ...seats, middle);
  }
}
