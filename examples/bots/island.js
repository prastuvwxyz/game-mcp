// Plays examples/island to the end: along the path, past the slimes, the golem, the chest.
// The keys are relative to the camera, so it turns the way it wants to go into two of them.
const WAY = [[-14, 43], [-26, 35], [-38, 22], [-34, 8], [-27, -4], [-21, -14], [-24, -26], [-33, -38], [-41, -44]];
const { hero, foes, look, hasKey, chest, steps } = state;
memory.next ??= 0;
const far = it => Math.hypot(it.x - hero.x, it.z - hero.z), living = foes.filter(it => it.does !== 'dead');
const near = living.sort((a, b) => far(a) - far(b))[0], reach = near?.id.startsWith('golem') ? 2.5 : 1.7, keys = [];
const go = (x, z) => {
  const way = Math.atan2(z - hero.z, x - hero.x) - look, side = Math.sin(way), on = Math.cos(way);
  if (on > 0.38) keys.push('KeyW'); if (on < -0.38) keys.push('KeyS');
  if (side > 0.38) keys.push('KeyD'); if (side < -0.38) keys.push('KeyA');
};
if (near && far(near) < 8) {
  // Away from a blow that is coming, else at it.
  if (near.phase === 'before' && far(near) < reach + 1.4 && near.id.startsWith('golem')) { go(2 * hero.x - near.x, 2 * hero.z - near.z); if (steps % 42 < 6) keys.push('Space'); }
  else { go(near.x, near.z); if (far(near) < reach && steps % 12 < 6) keys.push('KeyJ'); }
  return keys;
}
if (hasKey) { go(chest.x, chest.z); if (steps % 12 < 6) keys.push('KeyE'); return keys; }
const [x, z] = WAY[memory.next];
if (memory.next < WAY.length - 1 && Math.hypot(x - hero.x, z - hero.z) < 2.5) memory.next++;
go(x, z);
return keys;
