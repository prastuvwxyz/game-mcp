// Every thing of the game alone, large, from several sides: what is odd about a chair is not seen in a picture of the room.
// Runs inside the function that page.js closes.

const SHEET = {
  layer: 31, // only the thing and the lights are on it while it is drawn
  side: 340, // px of one view when all are shown
  large: 460, // and when it is one thing
  title: 28,
  rows: 4,
  most: 24, // things on all pictures
  fov: 24,
  parts: 80, // more meshes than this are a place, not a thing
  place: 1 / 3, // so much of the whole scene is a place too
  joined: 5000, // triangles of a mesh as large as a place: surely many things in one
  flat: 0.01, // thinner than this share of its size: a sign, a shadow, a floor
  apart: 0.05, // parts closer than this share of its size belong together
  ground: '#cfd4da',
};
const AROUND = [{ turn: 0, up: 0.12 }, { turn: 0.9, up: 0.35 }, { turn: Math.PI / 2, up: 0.12 }, { turn: Math.PI, up: 0.25 }];
/** `part`: only the upper part, where a figure has its face. */
const ONE = [{ turn: 0, up: 0.05 }, { turn: 0.7, up: 0.3 }, { turn: Math.PI / 2, up: 0.05 }, { turn: Math.PI + 0.6, up: 0.3 }, { turn: 0.3, up: 1.35 }, { turn: 0.25, up: 0.1, part: 0.4 }];

/** `tools`: { main, view, redraw, find, trianglesOf, nameOf, stem, round, things }. `wanted`: a name or #id, or nothing for all. Gives { pictures: [{ name, data }], saw: [] }. */
function sheetOf(tools, wanted) {
  const { main, find, trianglesOf, nameOf, stem, round } = tools, { scene, camera, renderer } = main(), draw = tools.view().render;
  const Vector = scene.position.constructor, makers = tools.things();
  scene.updateMatrixWorld(true);

  /** The box of all that is drawn of it, in the world. Of many equal instances the first one counts. */
  function boxOf(root) {
    let all = null;
    (function add(o) {
      if (o !== root && !o.visible) return;
      const holder = o.isSkinnedMesh ? o : o.geometry;
      if (o.isMesh && holder) {
        if (!holder.boundingBox) holder.computeBoundingBox();
        const box = holder.boundingBox.clone();
        if (o.isInstancedMesh) box.applyMatrix4(first(o));
        box.applyMatrix4(o.matrixWorld);
        if (Number.isFinite(box.min.x + box.max.x)) all = all ? all.union(box) : box;
      }
      o.children.forEach(add);
    })(root);
    return all;
  }
  function first(o) { const m = o.matrixWorld.clone(); o.getMatrixAt(0, m); return m; }
  const sidesOf = box => box.max.clone().sub(box.min), longest = box => Math.max(...sidesOf(box).toArray());
  const count = (o, what) => { let n = 0; o.traverse(it => { n += what(it); }); return n; };
  const meshes = o => count(o, it => (it.isMesh && it.geometry ? 1 : 0)), triangles = o => count(o, it => (it.isInstancedMesh ? trianglesOf(it) / Math.max(1, it.count) : trianglesOf(it)));

  /** Do its parts touch, so that it is one thing? */
  function holds(o, size) {
    const boxes = o.children.map(boxOf).filter(Boolean).map(box => box.expandByScalar(size * SHEET.apart));
    const joined = new Set([0]), next = [0];
    while (next.length) {
      const now = boxes[next.pop()];
      boxes.forEach((box, i) => { if (!joined.has(i) && now?.intersectsBox(box)) { joined.add(i); next.push(i); } });
    }
    return joined.size >= boxes.length;
  }

  /** All things of the scene, one of each kind. A place is taken apart into what stands in it. */
  function collect() {
    const kinds = new Map(), joined = [], world = boxOf(scene), whole = world ? longest(world) : 0;
    (function walk(o) {
      for (const it of o.children) {
        const n = it.isLight || it.isCamera ? 0 : meshes(it), box = n ? boxOf(it) : null;
        if (!box) continue;
        const size = longest(box), sides = sidesOf(box).toArray(), isPlace = size > whole * SHEET.place, isLeaf = !it.children.some(meshes);
        if (!isLeaf && (isPlace || n > SHEET.parts || !(it.isMesh || holds(it, size)))) { walk(it); continue; }
        if (!size || (isLeaf && Math.min(...sides) < size * SHEET.flat)) continue;
        // Not by its size: trees of many sizes, `tree 1` to `tree 14`, are one tree. Without a name its shape must do.
        const key = [stem(it.name), n, triangles(it), ...(it.name ? [] : sides.map(side => (side / size).toFixed(1)))].join(), same = kinds.get(key);
        if (same) same.times += it.isInstancedMesh ? it.count : 1;
        else kinds.set(key, { o: it, name: nameOf(it), times: it.isInstancedMesh ? it.count : 1, isPlace });
        if (isPlace && triangles(it) > SHEET.joined) joined.push(it);
      }
    })(scene);
    return { list: [...kinds.values()].sort((a, b) => a.isPlace - b.isPlace), joined }; // the large ones last
  }

  /** Puts what a maker gives into the scene for as long as it is drawn. */
  function made(name) {
    const o = makers[name]();
    if (!o?.isObject3D) throw new Error(`things.${name}() of window.game must return an Object3D`);
    return { o, name, times: 1, isLoose: !o.parent };
  }

  function choose() {
    const names = Object.keys(makers);
    if (!wanted) return names.length ? { list: names.map(name => () => made(name)), joined: [] } : (({ list, joined }) => ({ list: list.map(it => () => it), joined }))(collect());
    const low = wanted.toLowerCase(), name = names.find(it => it.toLowerCase() === low) ?? names.find(it => it.toLowerCase().includes(low));
    if (name) return { list: [() => made(name)], joined: [] };
    const o = find(wanted);
    if (!o || !meshes(o)) throw new Error(`nothing to draw is called "${wanted}"; sheet alone shows all there is${names.length ? `, and window.game.things has ${names.join(', ')}` : ''}`);
    return { list: [() => ({ o, name: nameOf(o), times: 1 })], joined: [] };
  }

  const { list, joined } = choose();
  if (!list.length) throw new Error('there is nothing to show: no meshes in the scene');
  const views = wanted ? ONE : AROUND, side = wanted ? SHEET.large : SHEET.side, across = wanted ? 3 : views.length, high = Math.ceil(views.length / across), shown = list.slice(0, SHEET.most);
  const row = SHEET.title + high * side, perPicture = wanted ? 1 : SHEET.rows;

  // ---- One view of one thing. The game's own lights, so it looks as it does in the game.
  const eye = camera.clone(false), up = new Vector(0, 1, 0), layers = new Map();
  eye.layers.set(SHEET.layer);
  eye.clearViewOffset?.();
  const show = o => { if (!layers.has(o)) layers.set(o, o.layers.mask); o.layers.enable(SHEET.layer); };
  function look(o, box, { turn, up: rise, part }) {
    const size = sidesOf(box), middle = box.min.clone().add(box.max).multiplyScalar(0.5);
    let radius = size.length() / 2;
    if (part) { middle.y = box.max.y - size.y * part / 2; radius = Math.max(size.y * part, Math.min(size.x, size.z) * 0.6) * 0.62; }
    const ahead = new Vector(0, 0, 1).transformDirection(o.matrixWorld), facing = Math.abs(ahead.y) > 0.9 ? 0 : Math.atan2(ahead.x, ahead.z), away = radius / Math.sin(SHEET.fov / 2 * Math.PI / 180) * 1.02;
    eye.position.copy(new Vector(Math.sin(facing + turn) * Math.cos(rise), Math.sin(rise), Math.cos(facing + turn) * Math.cos(rise))).multiplyScalar(away).add(middle);
    eye.up.copy(up); eye.zoom = 1; eye.near = Math.max(away - radius * 3, away / 100); eye.far = away + radius * 4;
    if (eye.isPerspectiveCamera) { eye.fov = SHEET.fov; eye.aspect = 1; } else Object.assign(eye, { left: -radius, right: radius, top: radius, bottom: -radius });
    eye.updateProjectionMatrix(); eye.lookAt(middle); eye.updateMatrixWorld(true);
    draw.call(renderer, scene, eye);
  }

  const { background } = scene, width = renderer.domElement.width, height = renderer.domElement.height, css = renderer.domElement.style.cssText, ratio = renderer.getPixelRatio(), auto = renderer.autoClear, target = renderer.getRenderTarget?.() ?? null;
  let Colour = null;
  scene.traverse(o => { Colour ??= (o.isLight ? o.color : [o.material].flat()[0]?.color)?.constructor; });
  scene.traverse(o => { if (o.isLight) show(o); });
  const pictures = [], saw = [];
  try {
    if (Colour) scene.background = new Colour(SHEET.ground);
    renderer.autoClear = true;
    renderer.setRenderTarget?.(null);
    renderer.setPixelRatio(1); renderer.setSize(side, side, false);
    for (let from = 0; from < shown.length; from += perPicture) {
      const some = shown.slice(from, from + perPicture), canvas = document.createElement('canvas'), pen = canvas.getContext('2d'), lines = [];
      canvas.width = across * side; canvas.height = some.length * row;
      pen.fillStyle = '#20242a'; pen.fillRect(0, 0, canvas.width, canvas.height);
      some.forEach((get, i) => {
        const it = get(), hidden = [], counts = [];
        if (it.isLoose) scene.add(it.o);
        try {
          for (let o = it.o; o; o = o.parent) if (!o.visible) { hidden.push(o); o.visible = true; }
          scene.updateMatrixWorld(true);
          it.o.traverse(o => { show(o); if (o.isInstancedMesh && o.count > 1) { counts.push([o, o.count]); o.count = 1; } });
          const box = boxOf(it.o);
          const says = `${it.name}${it.isLoose ? '' : ` #${it.o.id}`}  ${box ? sidesOf(box).toArray().map(round).join(' x ') : 'has no size'}  ${Math.round(triangles(it.o))} triangles${it.times > 1 ? `  x${it.times}` : ''}`;
          lines.push(says);
          pen.fillStyle = '#fff'; pen.font = '16px sans-serif'; pen.textBaseline = 'middle'; pen.fillText(says, 10, i * row + SHEET.title / 2);
          if (box && longest(box) > 0) views.forEach((view, k) => { look(it.o, box, view); pen.drawImage(renderer.domElement, k % across * side, i * row + SHEET.title + Math.floor(k / across) * side, side, side); });
        } finally {
          for (const [o, n] of counts) o.count = n;
          for (const o of hidden) o.visible = false;
          for (const [o, mask] of layers) if (!o.isLight) { o.layers.mask = mask; layers.delete(o); }
          if (it.isLoose) scene.remove(it.o);
        }
      });
      const name = wanted ? `sheet-${wanted.replace(/[^A-Za-z0-9_-]+/g, '') || 'one'}` : `sheet-${pictures.length + 1}`;
      pictures.push({ name, data: canvas.toDataURL('image/png').split(',')[1] });
      saw.push(`${name}: ${lines.join('; ')}`);
    }
  } finally {
    for (const [o, mask] of layers) o.layers.mask = mask;
    scene.background = background;
    renderer.autoClear = auto;
    renderer.setPixelRatio(ratio); renderer.setSize(width / ratio, height / ratio, false);
    renderer.domElement.style.cssText = css;
    renderer.setRenderTarget?.(target);
    tools.redraw();
  }
  if (list.length > shown.length) saw.push(`sheet: ${list.length - shown.length} more kinds are not shown; ask for one with sheet:name`);
  if (joined.length) saw.push(`sheet: many things seem to be joined in one mesh: ${joined.slice(0, 5).map(o => `${nameOf(o)} #${o.id}`).join(', ')}. Tell window.game.things how each is made (guide: hook), or they are never seen alone`);
  saw.push('sheet: go through it thing by thing. Would a stranger say what it is? Is each part there, joined, and of the right size? Repair one, look with sheet:name again, then the next');
  return { pictures, saw };
}
