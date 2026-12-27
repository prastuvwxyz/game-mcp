# The hook

Optional. With it, the agent sees your real state (hp, wave, quest) and steps cost almost nothing.

## Web

```js
const params = new URLSearchParams(location.search);
const manual = params.has('manual');
const seed = Number(params.get('seed') ?? Date.now());

window.game = {
  get scene() { return scene; },              // 'title', 'play', 'over'
  get state() { return { score, hero: { x, hp }, enemies }; }, // plain data
  press(code) { pressed.add(code); },         // down for the next step; KeyboardEvent.code
  hold(code, on) {                            // a key that goes down is also pressed, once
    if (!on) held.delete(code);
    else if (!held.has(code)) { held.add(code); pressed.add(code); }
  },
  step(n = 1) { for (let i = 0; i < n; i++) update(1 / 60); draw(); },
};
if (!manual) {                                // game-mcp moves time itself
  let last = performance.now(), rest = 0;
  requestAnimationFrame(function loop(now) {
    rest += Math.min(0.1, (now - last) / 1000); last = now;
    for (; rest >= 1 / 60; rest -= 1 / 60) update(1 / 60);
    draw();
    requestAnimationFrame(loop);
  });
}
```

`update` reads both: walk while a key is in `held` or `pressed`, jump when it is in `pressed`. At its end: `pressed.clear()`. Let `keydown` and `keyup` call the same `hold`, so a person and a script play the same game.

Use a seeded random in `update`, never `Math.random()` or `Date.now()`.

For a key that goes down the bot calls `press` and then `hold`. So both only note the key, and `update` acts on it. A `press` that sells at once sells twice.

`things`, optional: how each thing is made, for `sheet` (guide: workflow, step 8). Also those that are joined into one mesh or not on the screen yet, and every variant:

```js
window.game.things = { dispenser: makeDispenser, 'parcel-round': () => makeParcel('round'), 'woman-hijab': () => makePerson({ hijab: true }) };
```

## Unity

```csharp
public sealed class MyGame : MonoBehaviour, GameMcp.IGame
{
    public string Scene => _scene;
    public object State => _state;                 // public fields are reported
    public void Press(string code) => _pressed.Add(code);
    public void Hold(string code, bool on) { if (!on) _held.Remove(code); else if (_held.Add(code)) _pressed.Add(code); }
    public void Tap(float x, float y) { /* from the top left */ }
    public void Step(int count) { for (int i = 0; i < count; i++) Tick(1f / 60f); }
    void Awake() { _random = new System.Random(GameMcp.GameHook.Seed(System.Environment.TickCount)); GameMcp.GameHook.Install(this); }
    void Update() { if (!GameMcp.GameHook.Manual) { /* run Tick from Time.deltaTime */ } Draw(); }
}
```

Without a hook Unity is stepped a whole frame at a time, so physics and scripts run as usual; keys and taps then need the Input System package.
