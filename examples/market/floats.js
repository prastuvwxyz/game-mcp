/** Short words that rise and fade: damage, coins. They live in the time of the game, so a pause stops them too. */
export class Floats {
  #all = [];
  add(box, text, name, place) {
    const it = document.createElement('div');
    it.className = name; it.textContent = text; it.style.cssText = place; box.append(it);
    this.#all.push({ it, age: 0 });
  }
  step(dt) { this.#all = this.#all.filter(one => (one.age += dt) < 0.8 || one.it.remove()); }
  draw() { for (const { it, age } of this.#all) { it.style.opacity = Math.min(1, (0.8 - age) * 3); it.style.transform = `translateY(${-70 * (1 - (1 - age / 0.8) ** 2)}px)`; } }
}
