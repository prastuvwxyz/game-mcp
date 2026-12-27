// What every part uses: the page's real clock, and what is still on its way over the network.

const real = {
  now: performance.now.bind(performance),
  setTimeout: window.setTimeout.bind(window),
  frame: window.requestAnimationFrame.bind(window),
  date: Date.now,
  fetch: window.fetch?.bind(window),
};
const round = n => (Number.isFinite(n) ? Math.round(n * 1000) / 1000 : String(n));
const xyz = v => `${round(v.x)},${round(v.y)},${round(v.z)}`;

// ---- What is still loading. Scripts and styles are covered by document.readyState.
let loading = 0, changed = real.now();
/** Breaks since the last change. Not by the clock: a browser that is busy building the first picture is not at rest. */
let quiet = 0;
const BREAK = 20, AT_REST = 400 / BREAK;
(function rest() { quiet++; real.setTimeout(rest, BREAK); })();
const busy = by => { loading += by; changed = real.now(); quiet = 0; };
const { fetch } = window;
// ---- The network: counted for measure, and made slow or cut off for net:<ms> and net:offline.
const traffic = { requests: 0, sockets: 0, sent: 0, received: 0, sent_bytes: 0, received_bytes: 0 };
const net = { lag: 0, offline: false };
const sockets = new Set();
const weigh = data => (typeof data === 'string' ? data.length : data?.byteLength ?? data?.size ?? 0);
const lagged = run => (net.lag ? real.setTimeout(run, net.lag) : run());
if (fetch) {
  window.fetch = async (...args) => {
    busy(1);
    traffic.requests++;
    try {
      if (net.offline) throw new TypeError('Failed to fetch');
      if (net.lag) await new Promise(done => real.setTimeout(done, net.lag));
      return await fetch(...args);
    } finally { busy(-1); }
  };
}
const RealSocket = window.WebSocket;
if (RealSocket) {
  const again = Symbol('delivered late');
  window.WebSocket = class WebSocket extends RealSocket {
    constructor(url, ...rest) {
      super(net.offline ? 'ws://127.0.0.1:1/' : url, ...rest); // nothing listens there, so it fails as it would offline
      sockets.add(this);
      traffic.sockets++;
      let last = 0; // keeps the order when the lag changes
      this.addEventListener('message', event => {
        if (event[again]) return;
        traffic.received++;
        traffic.received_bytes += weigh(event.data);
        const due = Math.max(last, real.now() + net.lag);
        if (due <= real.now()) return;
        last = due;
        event.stopImmediatePropagation();
        const late = new MessageEvent('message', { data: event.data, origin: event.origin });
        late[again] = true;
        real.setTimeout(() => this.dispatchEvent(late), due - real.now());
      });
      this.addEventListener('close', event => {
        sockets.delete(this);
        if (!event.isTrusted || !net.offline || event.code === 1006) return;
        event.stopImmediatePropagation();
        this.dispatchEvent(new CloseEvent('close', { code: 1006, wasClean: false })); // what a lost line looks like
      });
    }
    send(data) {
      traffic.sent++;
      traffic.sent_bytes += weigh(data);
      lagged(() => { if (this.readyState === RealSocket.OPEN) super.send(data); });
    }
  };
}
function network(lag, offline) {
  Object.assign(net, { lag, offline });
  if (offline) for (const socket of sockets) socket.close();
  dispatchEvent(new Event(offline ? 'offline' : 'online'));
}
const { send } = XMLHttpRequest.prototype;
XMLHttpRequest.prototype.send = function (...args) {
  busy(1);
  traffic.requests++;
  this.addEventListener('loadend', () => busy(-1), { once: true });
  return send.apply(this, args);
};
const src = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, 'src');
Object.defineProperty(HTMLImageElement.prototype, 'src', {
  ...src,
  set(value) {
    let open = true;
    const done = () => { if (open) { open = false; busy(-1); } };
    busy(1);
    this.addEventListener('load', done, { once: true });
    this.addEventListener('error', done, { once: true });
    src.set.call(this, value);
  },
});

