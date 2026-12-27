// In a game that a person plays on a phone: how soon it is there and how smoothly it runs, small on the screen, and told
// to the computer that serves it. Comes before the game's own scripts. Safari has no list of long tasks, so the time
// between two pictures tells when the page stood still.
(() => {
  if (window !== window.top) return;
  const REST = 500, STILL = 100, EVERY = 5000, page = 1 + Math.floor(Math.random() * 999);
  const now = performance.now.bind(performance), frame = window.requestAnimationFrame.bind(window), send = window.fetch.bind(window);
  let last = 0, busy = 0, ready = 0, longest = 0, since = 0, times = [], box = null;

  function show(text) {
    if (!box) {
      box = document.createElement('div');
      box.style.cssText = 'position:fixed;left:50%;bottom:calc(env(safe-area-inset-bottom) + 4px);transform:translateX(-50%);font:600 12px system-ui;background:#000a;color:#fff;padding:3px 10px;border-radius:8px;pointer-events:none;white-space:nowrap;z-index:2147483647';
      document.documentElement.append(box);
    }
    box.textContent = text;
  }
  function tell() {
    const all = times.sort((a, b) => a - b), sum = all.reduce((a, b) => a + b, 0), fps = Math.round(all.length * 1000 / sum), slow = Math.round(all[Math.floor(all.length * 0.95)]);
    times = [];
    show(`start ${(ready / 1000).toFixed(1)} s · ${fps} fps · slow ${slow} ms`);
    const body = JSON.stringify({ page, ready_ms: Math.round(ready), longest_ms: Math.round(longest), seconds: Math.round((now() - ready) / 1000), fps, slow_ms: slow, screen: [innerWidth, innerHeight, devicePixelRatio] });
    send('/__game-mcp/phone', { method: 'POST', body }).catch(() => {});
  }
  frame(function tick() {
    frame(tick);
    const at = now(), gap = at - last;
    last = at;
    if (document.hidden || gap > 3000 && ready) { times = []; since = at; return; } // it was put away
    if (!ready) {
      const loaded = performance.getEntriesByType('resource').reduce((end, it) => Math.max(end, it.responseEnd), 0);
      longest = Math.max(longest, gap);
      if (gap > STILL || document.readyState !== 'complete') busy = at;
      if (at - Math.max(busy, loaded) > REST) { ready = Math.max(busy, loaded); since = at; }
      return;
    }
    times.push(gap);
    if (at - since > EVERY) { since = at; tell(); }
  });
})();
