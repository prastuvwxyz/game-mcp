// Small helps for places that are painted on a canvas.
export const any = i => { const it = Math.sin(i * 127.1 + 311.7) * 43758.5453; return it - Math.floor(it); };
export const glow = (pen, x, y, r, colour, much) => { const g = pen.createRadialGradient(x, y, 0, x, y, r); g.addColorStop(0, colour); g.addColorStop(1, 'transparent'); pen.globalAlpha = much; pen.fillStyle = g; pen.fillRect(x - r, y - r, 2 * r, 2 * r); pen.globalAlpha = 1; };
export const shape = (pen, colour, ...points) => { pen.fillStyle = colour; pen.beginPath(); points.forEach(([x, y], i) => (i ? pen.lineTo(x, y) : pen.moveTo(x, y))); pen.closePath(); pen.fill(); };
export const mix = (a, b, t) => `color-mix(in srgb, ${b} ${Math.round(t * 100)}%, ${a})`;
/** Is a colour such as #fff6e4 nearer to white? */
export const isLight = colour => { const [r, g, b] = (colour.match(/[\da-f]{2}/gi) ?? [0, 0, 0]).map(it => parseInt(it, 16)); return r * 0.3 + g * 0.6 + b * 0.1 > 140; };

/** The camera of kit/web/screens.js goes to the part of the place where the page is, and the place lives while it is open. */
export function live(screens) {
  const { root, place, canvas } = screens, style = getComputedStyle(root), colours = Object.fromEntries(['paper', 'ink', 'accent', 'second'].map(it => [it, style.getPropertyValue(`--${it}`).trim() || '#888']));
  cancelAnimationFrame(screens.frame); // shut and opened again within one frame
  let last = performance.now(), time = 0, view = null;
  const frame = now => {
    if (!screens.isOpen) return;
    const gone = Math.max(0, now - last) / 1000, dt = Math.min(0.1, gone), goal = place.views[screens.at] ?? [0, 0], isCalm = screens.isCalm(), near = isCalm ? 1 : 1 - Math.exp(-gone * 7); last = now; if (!isCalm) time += dt;
    view = view ? view.map((it, i) => (Math.abs(goal[i] - it) < 0.002 ? goal[i] : it + (goal[i] - it) * near)) : goal; root.toggleAttribute('data-walks', view.some((it, i) => Math.abs(goal[i] - it) > 0.03)); // buttons that lie on things wait until the camera is there
    const w = root.clientWidth, h = root.clientHeight; screens.frame = requestAnimationFrame(frame);
    if (!w || !h) return; // folded away: nothing to paint on
    const fine = Math.min(2, devicePixelRatio || 1), page = root.querySelector('.sheet'), wide = Math.round(w * fine), high = Math.round(h * fine);
    if (canvas.width !== wide || canvas.height !== high) { canvas.width = wide; canvas.height = high; }
    const pen = canvas.getContext('2d'); pen.setTransform(fine, 0, 0, fine, 0, 0); place.paint(pen, w, h, view, time, colours, [page.offsetLeft, page.offsetTop, page.offsetWidth, page.offsetHeight]);
  };
  // At once, not with the next picture: what the place lays on its things would stand in the corner until then.
  screens.paint = () => { cancelAnimationFrame(screens.frame); frame(performance.now()); }; frame(last);
}
