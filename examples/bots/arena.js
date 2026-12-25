// Plays examples/arena: runs away from what is near, and back to the middle.
const { hero, enemies } = state; let x = 0, z = 0;
for (const e of enemies) { const d = Math.max(0.1, Math.hypot(hero.x - e.x, hero.z - e.z)); if (d < 5) { x += (hero.x - e.x) / d / d; z += (hero.z - e.z) / d / d; } }
x -= hero.x * 0.03; z -= hero.z * 0.03;
return [x > .1 && 'ArrowRight', x < -.1 && 'ArrowLeft', z > .1 && 'ArrowDown', z < -.1 && 'ArrowUp'].filter(Boolean);
