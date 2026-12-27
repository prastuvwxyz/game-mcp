// How long a player waits until the game is there. Listens from before the game's first script. Runs inside the
// function that page.js closes.

const START = {
  rest: 500, // ms without a long task: the start is over
  most: 20_000, // ms: a game that never comes to rest
  look: 50, // ms between two looks
};

/** `now` is the page's real clock, `later` its real timer, `isReady` says that nothing is on its way any more. */
function newStart({ now, later, round, isReady }) {
  const tasks = [], scripts = new Map();
  const listen = (type, take) => { try { new PerformanceObserver(list => list.getEntries().forEach(take)).observe({ type, buffered: true }); } catch { /* not in this browser */ } };
  let over = false;
  listen('longtask', it => { if (!over) tasks.push({ from: it.startTime, ms: it.duration }); });
  listen('long-animation-frame', it => {
    if (over) return;
    for (const s of it.scripts ?? []) {
      const file = (s.sourceURL || 'the page').replace(/^https?:\/\/[^/]+\//, '').replace(/\?.*$/, '') || 'the page', name = s.sourceFunctionName ? `${file} ${s.sourceFunctionName}` : file;
      scripts.set(name, (scripts.get(name) ?? 0) + s.duration);
    }
  });
  const last = () => tasks.reduce((end, it) => Math.max(end, it.from + it.ms), 0);
  const wait = ms => new Promise(done => later(done, ms));

  /** Waits until the start is over, then tells about it. */
  return async function start() {
    const began = now();
    while (!(isReady() && now() - last() > START.rest) && now() - began < START.most) await wait(START.look);
    over = true;
    const never = !isReady() || now() - last() <= START.rest, page = performance.getEntriesByType('navigation')[0], files = performance.getEntriesByType('resource');
    const ready = Math.max(last(), page?.loadEventEnd ?? 0), frozen = tasks.reduce((sum, it) => sum + it.ms, 0), longest = Math.max(0, ...tasks.map(it => it.ms));
    const mb = [page, ...files].reduce((sum, it) => sum + (it?.encodedBodySize ?? 0), 0) / 1048576;
    return { still_busy: never, ready_ms: Math.round(ready), frozen_ms: Math.round(frozen), longest_ms: Math.round(longest), files: files.length, mb: round(mb), busiest: [...scripts].sort((a, b) => b[1] - a[1]).slice(0, 5).map(([script, ms]) => ({ script, ms: Math.round(ms) })) };
  };
}

