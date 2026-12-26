// Plays examples/duel with care: blocks orange, dodges red, strikes when nothing is coming.
const { hero, enemies, steps } = state, off = e => Math.hypot(e.x - hero.x, e.y - hero.y), [near] = [...enemies].sort((a, b) => off(a) - off(b));
if (!near) return [];
const coming = enemies.filter(e => e.needs && off(e) < 3.2), slam = coming.find(e => e.needs === 'dodge' && e.hits < 13), chop = coming.find(e => e.needs === 'block' && e.hits < 14), x = near.x - hero.x, y = near.y - hero.y;
if (slam) return ['KeyL', x > 0 ? 'KeyA' : 'KeyD', y > 0 ? 'KeyW' : 'KeyS'];
if (chop) return hero.phase && chop.hits < 13 ? ['KeyK', 'KeyL'] : ['KeyK'];
const strike = off(near) < 2 && !coming.some(e => e.hits < 34) && steps % 12 < 6; // a bot decides every 6 steps, so press and let go in turn
return [strike && 'KeyJ', off(near) > 1.3 && x > .4 && 'KeyD', off(near) > 1.3 && x < -.4 && 'KeyA', off(near) > 1.3 && y > .4 && 'KeyS', off(near) > 1.3 && y < -.4 && 'KeyW'].filter(Boolean);
