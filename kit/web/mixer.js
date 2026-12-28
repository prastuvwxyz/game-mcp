// The mixer behind sound.js: a volume for each kind of sound, the echo of a place, and what is far away.
//   const mixer = new Mixer({ music: 0.5 }), sounds = new Sounds(files, { folder: 'sounds/', mixer });
//   sounds.play(parts, heard(ears, enemy));   mixer.enter('cave');   mixer.speak(1.5);

/** `long`: seconds until it is quiet. `loud`: how much comes back. `first`: seconds until the nearest wall answers. `dark` 1 is soft cloth, 0 bare stone. */
export const ROOMS = {
  open: { long: 0.25, loud: 0.03, first: 0.02, dark: 0.9 }, forest: { long: 0.7, loud: 0.1, first: 0.035, dark: 0.75 }, hut: { long: 0.35, loud: 0.22, first: 0.006, dark: 0.6 },
  hall: { long: 1.6, loud: 0.3, first: 0.02, dark: 0.35 }, cave: { long: 2.8, loud: 0.42, first: 0.03, dark: 0.45 }, tunnel: { long: 1.9, loud: 0.45, first: 0.01, dark: 0.3 }, valley: { long: 2.2, loud: 0.12, first: 0.25, dark: 0.7 },
};

/** The answer of a room to one clap, for the left and the right ear: a few walls, then more and more of them, darker and darker. */
export function clap({ long, first, dark }, rate = 44100, random = Math.random) {
  return [0, 1].map(() => {
    const samples = new Float32Array(Math.ceil((long + first) * rate));
    let soft = 0;
    for (let i = Math.floor(first * rate); i < samples.length; i++) {
      const share = (i / rate - first) / long;
      soft += (random() * 2 - 1 - soft) * Math.max(0.03, 1 - dark * 0.6 - share * 0.75);
      samples[i] = soft * Math.exp(-6.9 * share) * Math.min(1, 0.25 + share * 12);
    }
    for (let k = 0; k < 6; k++) samples[Math.min(samples.length - 1, Math.floor((first * (1 + k * (0.7 + random() * 0.6))) * rate))] += (random() < 0.5 ? -1 : 1) * 0.8 ** k;
    return samples;
  });
}

const within = (low, it, high) => Math.min(high, Math.max(low, it));

/**
 * What ears at a place hear of something: options for `Sounds.play`. Both have x and z (and y); `ears.angle` is where they look:
 * 0 is +x, a quarter turn +z, so a camera of three.js that looks along -z has -Math.PI / 2. For a side view leave the angle out and `z` too.
 * `near`: up to here it is as loud as it gets; `far`: from here on nothing. `walls`: how many are between.
 */
export function heard(ears, it, { near = 3, far = 40, walls = 0 } = {}) {
  const dx = it.x - ears.x, dz = (it.z ?? 0) - (ears.z ?? 0), d = Math.hypot(dx, dz, (it.y ?? 0) - (ears.y ?? 0)), angle = ears.angle ?? -Math.PI / 2;
  const side = d < 1e-6 ? 0 : (-dx * Math.sin(angle) + dz * Math.cos(angle)) / d, share = within(0, (d - near) / Math.max(1e-6, far - near), 1);
  return {
    loud: (near / Math.max(near, d)) ** 0.75 * (1 - share ** 2) * 0.45 ** walls,
    pan: side * 0.85 * within(0, d / near, 1), // what is close is on both sides
    dull: walls ? Math.min(900 / walls, 18000 * 0.12 ** share) : 18000 * 0.12 ** share, // air and walls take the high tones
    echo: 1 + 2 * share, // far away more comes from the walls than from the thing
  };
}

export class Mixer {
  buses = {}; spots = new Map(); claps = new Map(); until = 0; room = 'open';
  /** 0 to 1 each, for the settings. */
  volumes = { all: 1, effects: 1, music: 0.6, voice: 1, place: 0.6, menu: 0.7 };
  constructor(volumes = {}) { Object.assign(this.volumes, volumes); }
  /** For sound.js, for each new context. */
  build(audio) {
    const gain = (to, value = 1) => { const it = audio.createGain(); it.gain.value = value; it.connect(to); return it; };
    const press = (to, all) => { const it = audio.createDynamicsCompressor(); for (const k in all) it[k].value = all[k]; it.connect(to); return it; };
    this.audio = audio; this.spots.clear(); this.echo = null; this.until = 0; // a new context counts from 0
    // Rounds off what is too loud. A second compressor would make every sound 6 to 9 ms later.
    const limit = audio.createWaveShaper(); limit.connect(audio.destination);
    limit.curve = Float32Array.from({ length: 2049 }, (_, i) => { const x = i / 1024 - 1, loud = Math.abs(x) * 4; return Math.sign(x) * (loud < 0.6 ? loud : 0.6 + 0.35 * Math.tanh((loud - 0.6) / 0.35)); });
    this.all = gain(gain(limit, 0.25), 1.9 * this.volumes.all); // the curve goes up to 4
    // More than this, and a step is as loud as a gun.
    const even = press(this.all, { threshold: -16, knee: 10, ratio: 2.5, attack: 0.004, release: 0.12 });
    this.walls = gain(even);
    for (const bus of Object.keys(this.volumes)) if (bus !== 'all') { const duck = gain(bus === 'effects' || bus === 'voice' ? even : this.all, 1); this.buses[bus] = { duck, gain: gain(duck, this.volumes[bus]) }; }
    this.enter(this.room, 0);
  }
  setVolume(bus, to) {
    this.volumes[bus] = to;
    const it = bus === 'all' ? this.all : this.buses[bus]?.gain;
    it?.gain.setTargetAtTime(bus === 'all' ? 1.9 * to : to, this.audio.currentTime, 0.02);
  }
  /** The echo of another place, over `long` seconds. A name of ROOMS, or your own room. */
  enter(room, long = 0.8) {
    this.room = room;
    const it = ROOMS[room] ?? room, { audio } = this;
    if (!audio) return;
    if (!this.claps.has(it)) this.claps.set(it, clap(it, audio.sampleRate));
    const [left, right] = this.claps.get(it), buffer = audio.createBuffer(2, left.length, audio.sampleRate), now = audio.currentTime, old = this.echo;
    buffer.getChannelData(0).set(left); buffer.getChannelData(1).set(right);
    const walls = audio.createConvolver(), into = audio.createGain(), out = audio.createGain();
    walls.buffer = buffer; into.connect(walls).connect(out).connect(this.walls);
    out.gain.setValueAtTime(long ? 0 : it.loud, now); out.gain.linearRampToValueAtTime(it.loud, now + long);
    this.echo = { into, out };
    if (old) { old.out.gain.setTargetAtTime(0, now, long / 3 + 0.01); setTimeout(() => { old.into.disconnect(); old.out.disconnect(); }, (long + 3) * 1000); }
  }
  /** Music and place step back while someone speaks, or at a great moment. */
  speak(long, { to = 0.35 } = {}) {
    if (!this.audio) return;
    const now = this.audio.currentTime;
    this.until = Math.max(this.until, now + long);
    for (const bus of ['music', 'place']) { const { gain } = this.buses[bus].duck; gain.cancelScheduledValues(now); gain.setTargetAtTime(to, now, 0.06); gain.setTargetAtTime(1, this.until, 0.3); }
  }
  /** For sound.js: where one voice goes. Menu and music have no echo. */
  way(bus, { dull = 20000, echo = 1 } = {}) {
    const { audio } = this, { gain } = this.buses[bus], it = audio.createBiquadFilter();
    it.type = 'lowpass'; it.frequency.value = Math.min(dull, audio.sampleRate * 0.45); it.Q.value = 0.5; it.connect(gain);
    if (bus === 'effects' || bus === 'voice') { const send = audio.createGain(); send.gain.value = echo * this.volumes[bus]; it.connect(send).connect(this.echo.into); }
    return it;
  }
  /** A thing that goes on sounding while the ears move: a fire, a river. Set it in every step with `heard`. */
  spot(name, { loud = 1, pan = 0, dull = 20000 } = {}) {
    if (!this.audio) return null;
    if (!this.spots.has(name)) {
      const gain = this.audio.createGain(), side = this.audio.createStereoPanner(), way = this.way('place');
      gain.gain.value = 0; gain.connect(side).connect(way); this.spots.set(name, { gain, side, way });
    }
    const it = this.spots.get(name), now = this.audio.currentTime;
    it.gain.gain.setTargetAtTime(loud, now, 0.08); it.side.pan.setTargetAtTime(pan, now, 0.08); it.way.frequency.setTargetAtTime(Math.min(dull, this.audio.sampleRate * 0.45), now, 0.08);
    return it.gain;
  }
}
