const still = matchMedia('(prefers-reduced-motion: reduce)');
const icon = d => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${d}</svg>`;
const apps = [
  { name: 'Music', c: '#8fb1fb', v: 72, d: '<path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/>', beat: t => .55 + .4 * Math.sin(t * 6.1) * Math.sin(t * 1.3) },
  { name: 'Browser', c: '#7fdcec', v: 45, d: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c5 5.5 5 12.5 0 18M12 3c-5 5.5-5 12.5 0 18"/>', beat: t => .4 + .35 * Math.sin(t * 3.3 + 1) },
  { name: 'Call', c: '#8fe3c4', v: 88, d: '<path d="M4 6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-7l-5 4v-4a2 2 0 0 1-2-2z"/>', beat: t => Math.sin(t * .8) > -.2 ? .45 + .45 * Math.abs(Math.sin(t * 7.700)) : 0, out: 'Headphones' },
  { name: 'Game', c: '#c7b3fc', v: 30, d: '<path d="M7.500 8h9a5 5 0 0 1 4.700 6.600l-.7 2a2.300 2.300 0 0 1-3.900.8L15 15.500H9l-1.600 1.900a2.300 2.300 0 0 1-3.900-.8l-.7-2A5 5 0 0 1 7.500 8zM8 10.500v2.500M6.700 11.800h2.600"/>', beat: t => .3 + .6 * Math.pow(Math.abs(Math.sin(t * 1.9)), 6) },
];
const all = { v: 80, muted: false }, rows = document.getElementById('rows');
const speaker = '<path d="M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM15.500 9a4 4 0 0 1 0 6M18 6.500a8 8 0 0 1 0 11"/>', chevron = '<path d="m7 10 5 5 5-5"/>';
let dirty = true;

/* The sound of the mixer: four small instruments, made here, each through its own volume and output. Off until somebody asks for it. */
const sound = {
  on: false,
  start() {
    if (!this.ctx) {
      const c = this.ctx = new AudioContext(); this.main = c.createGain(); this.main.gain.value = 0; this.main.connect(c.destination);
      for (const a of apps) {
        a.gain = c.createGain(); a.side = c.createStereoPanner(); a.ear = c.createAnalyser(); a.ear.fftSize = 1024; a.wave = new Float32Array(1024);
        a.src = c.createGain(); a.src.connect(a.ear); a.src.connect(a.gain); a.gain.connect(a.side); a.side.connect(this.main); a.moved = () => this.set();
      }
      const n = c.sampleRate, b = this.noise = c.createBuffer(1, n, n), d = b.getChannelData(0); for (let i = 0; i < n; i++) d[i] = Math.random() * 2 - 1;
    }
    this.on = true; this.ctx.resume(); this.set(); this.step ??= 0; this.next = this.ctx.currentTime + .08; clearInterval(this.timer); this.timer = setInterval(() => this.ahead(), 60);
  },
  stop() { if (!this.on) return; this.on = false; clearInterval(this.timer); this.main.gain.setTargetAtTime(0, this.ctx.currentTime, .05); setTimeout(() => { if (!this.on) this.ctx.suspend() }, 400) },
  set() {
    if (!this.on) return; const t = this.ctx.currentTime;
    this.main.gain.setTargetAtTime(all.muted ? 0 : (all.v / 100) ** 2 * .34, t, .03);
    for (const a of apps) { a.gain.gain.setTargetAtTime(a.muted ? 0 : (a.v / 100) ** 2, t, .03); a.side.pan.setTargetAtTime({ Speakers: -.85, Headphones: .85 }[a.out] ?? 0, t, .06) }
  },
  level(a) { a.ear.getFloatTimeDomainData(a.wave); let m = 0; for (const x of a.wave) m = Math.max(m, Math.abs(x)); return Math.min(1, m * 1.7) },
  tone(a, at, { f, to = f, long = .2, type = 'sine', loud = .3, attack = .008, low = 6000 }) {
    const c = this.ctx, o = c.createOscillator(), g = c.createGain(), l = c.createBiquadFilter(); o.type = type; l.frequency.value = low;
    o.frequency.setValueAtTime(f, at); if (to !== f) o.frequency.exponentialRampToValueAtTime(to, at + long);
    g.gain.setValueAtTime(0, at); g.gain.linearRampToValueAtTime(loud, at + attack); g.gain.exponentialRampToValueAtTime(.0008, at + long);
    o.connect(l); l.connect(g); g.connect(a.src); o.start(at); o.stop(at + long + .02);
  },
  hiss(a, at, { f, long, loud, type = 'lowpass' }) {
    const c = this.ctx, s = c.createBufferSource(), g = c.createGain(), l = c.createBiquadFilter(); s.buffer = this.noise; l.type = type; l.frequency.value = f;
    g.gain.setValueAtTime(loud, at); g.gain.exponentialRampToValueAtTime(.0008, at + long); s.connect(l); l.connect(g); g.connect(a.src); s.start(at, Math.random() * .4, long + .05);
  },
  syllable(a, at, f, long) {
    const c = this.ctx, o = c.createOscillator(), g = c.createGain(); o.type = 'sawtooth'; o.frequency.setValueAtTime(f, at); o.frequency.linearRampToValueAtTime(f * .86, at + long);
    g.gain.setValueAtTime(0, at); g.gain.linearRampToValueAtTime(1, at + .03); g.gain.setValueAtTime(1, at + long * .6); g.gain.linearRampToValueAtTime(0, at + long); o.connect(g);
    const v = [[730, 1090], [530, 1840], [400, 1990], [570, 840], [440, 1020]][Math.random() * 5 | 0];
    v.forEach((x, i) => { const b = c.createBiquadFilter(), k = c.createGain(); b.type = 'bandpass'; b.frequency.value = x; b.Q.value = 7; k.gain.value = i ? .5 : .9; g.connect(b); b.connect(k); k.connect(a.src) }); o.start(at); o.stop(at + long + .02);
  },
  ahead() {
    const note = m => 440 * 2 ** ((m - 69) / 12), [music, web, call, game] = apps;
    if (this.next < this.ctx.currentTime) this.next = this.ctx.currentTime + .05; // after a pause of the browser: no pile of late notes
    while (this.next < this.ctx.currentTime + .2) {
      const at = this.next, s = this.step++, bar = s >> 4, k = s % 16, chord = [[57, 60, 64, 67], [53, 57, 60, 64], [48, 55, 60, 64], [55, 59, 62, 67]][bar % 4];
      if (k === 0) { for (const m of chord) this.tone(music, at, { f: note(m), long: 2.1, type: 'triangle', loud: .085, attack: .05, low: 1400 }); this.tone(music, at, { f: note(chord[0] - 12), long: .9, loud: .3 }) }
      if (k % 4 === 0) this.tone(music, at, { f: 130, to: 46, long: .2, loud: .42 });
      if (k % 4 === 2) this.hiss(music, at, { f: 7000, long: .05, loud: .07, type: 'highpass' });
      if ([0, 3, 6, 10, 12].includes(k)) this.tone(music, at, { f: note(chord[(k + bar) % 4] + 12), long: .45, loud: .13, low: 2600 });
      if (bar % 2 === 0 && k < 8) this.tone(web, at, { f: note([76, 79, 83, 88, 86, 83, 79, 84][k]), long: .13, type: 'square', loud: .13, low: 3200 });
      if (bar % 4 !== 3 && k % 2 === 0 && Math.random() < .8) this.syllable(call, at, (bar % 4 === 1 ? 205 : 128) * (1.15 - k * .018), .2);
      if (k === 8 && bar % 2) { this.hiss(game, at, { f: 420, long: .8, loud: .9 }); this.tone(game, at, { f: 90, to: 32, long: .7, loud: .5 }) }
      if ([2, 5, 13].includes(k) && bar % 3) this.tone(game, at, { f: 1250, to: 190, long: .16, type: 'square', loud: .12, low: 3800 });
      this.next += .15;
    }
  },
};
const listen = document.getElementById('listen'), cap = document.getElementById('cap');
const hearing = on => { on ? sound.start() : sound.stop(); listen.setAttribute('aria-pressed', on); listen.textContent = on ? 'Stop the sound' : 'Hear this mix'; cap.textContent = on ? 'Now every row is real. Speakers play on the left, headphones on the right.' : 'Drag a row and watch the sky. Click an icon to mute it.' };
listen.onclick = () => { const on = !sound.on; if (on) dispatchEvent(new Event('mixer-sound')); hearing(on) };
addEventListener('film-sound', () => { if (sound.on) hearing(false) });
document.addEventListener('visibilitychange', () => { if (document.hidden && sound.on) hearing(false) });

function slider(row, app, name) {
  const s = row.querySelector('.slide'), out = row.querySelector('output'), mute = row.querySelector('.mute');
  const show = () => {
    row.style.setProperty('--v', app.v); row.classList.toggle('muted', !!app.muted);
    out.textContent = app.muted ? 'Muted' : app.v + '%';
    mute.setAttribute('aria-pressed', !!app.muted);
    s.setAttribute('aria-valuenow', app.v); s.setAttribute('aria-valuetext', out.textContent);
    sound.set(); dirty = true; wake();
  };
  const put = v => { app.v = Math.round(Math.max(0, Math.min(100, v))); app.muted = false; show() };
  const at = e => { const r = s.getBoundingClientRect(); put((e.clientX - r.left) / r.width * 100) };
  s.addEventListener('pointerdown', e => { if (e.button) return; s.setPointerCapture(e.pointerId); s.dataset.on = 1; at(e) });
  s.addEventListener('pointermove', e => { if (s.dataset.on) at(e) });
  for (const n of ['pointerup', 'pointercancel']) s.addEventListener(n, () => delete s.dataset.on);
  s.addEventListener('keydown', e => {
    const by = { ArrowLeft: -2, ArrowRight: 2, PageDown: -10, PageUp: 10 }[e.key];
    const step = { ArrowUp: -1, ArrowDown: 1 }[e.key], all = [...row.parentElement.querySelectorAll('.slide')], more = row.querySelector('.more');
    if (step) all[(all.indexOf(s) + step + all.length) % all.length].focus();
    else if (e.key.toLowerCase() === 'o' && more && !e.ctrlKey && !e.metaKey) more.click();
    else if (e.key === 'Escape' && more?.getAttribute('aria-expanded') === 'true') more.click();
    else if (by) put(app.v + by); else if (e.key === 'Home') put(0); else if (e.key === 'End') put(100);
    else if (e.key.toLowerCase() === 'm' && !e.ctrlKey && !e.metaKey) { app.muted = !app.muted; show() } else return;
    e.preventDefault();
  });
  mute.addEventListener('click', () => { app.muted = !app.muted; show() });
  app.show = show; show();
}
const html = (name, c, d, small = '') => `<div class="fill"></div><div class="level"></div><div class="slide" tabindex="0" role="slider" aria-label="${name} volume" aria-valuemin="0" aria-valuemax="100"></div><button class="mute" aria-label="Mute ${name}" aria-pressed="false">${icon(d)}</button>${small}<output></output>`;
const main = document.createElement('div'); main.className = 'row all'; main.style.setProperty('--c', 'var(--accent)'); main.innerHTML = html('Main', '', speaker);
rows.append(main); rows.insertAdjacentHTML('beforeend', '<h3>Apps</h3>');
function build(a, box) {
  const row = document.createElement('div'); row.className = 'row'; row.style.setProperty('--c', a.c);
  row.innerHTML = html(a.name, a.c, a.d, `<div class="txt"><b>${a.name}</b><small></small></div>`) + `<button class="more" aria-expanded="false" aria-label="Outputs for ${a.name}">${icon(chevron)}</button>`;
  const outs = document.createElement('div'); outs.className = 'outs'; const inner = document.createElement('div'); outs.append(inner);
  const where = () => { row.querySelector('small').textContent = a.out ? 'on ' + a.out : ''; row.querySelector('small').hidden = !a.out; for (const b of inner.children) b.setAttribute('aria-pressed', b.textContent === (a.out || 'Default')); a.moved?.() };
  for (const n of ['Default', 'Speakers', 'Headphones']) { const b = document.createElement('button'); b.textContent = n; b.onclick = () => { a.out = n === 'Default' ? '' : n; where() }; inner.append(b) }
  const more = row.querySelector('.more');
  more.onclick = () => { const on = !outs.classList.contains('open'); for (const o of box.querySelectorAll('.outs.open')) { o.classList.remove('open'); o.previousElementSibling.querySelector('.more').setAttribute('aria-expanded', false) } outs.classList.toggle('open', on); more.setAttribute('aria-expanded', on) };
  box.append(row, outs); a.row = row; a.level = 0; a.tall = 0; where();
}
for (const a of apps) build(a, rows);
const keyed = [{ ...apps[0], v: 64 }, { name: 'Podcast', c: '#ffc07a', v: 40, d: apps[2].d, beat: t => Math.sin(t * .6) > -.4 ? .4 + .5 * Math.abs(Math.sin(t * 6.300)) : 0 }], keyrows = document.getElementById('keyrows');
for (const a of keyed) build(a, keyrows);

/* The sky: a ribbon of light for each app, as thick as the app is loud. */
const sky = document.getElementById('sky'), g = sky.getContext('2d');
const quiet = '<path d="M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM16 9.500l5 5M21 9.500l-5 5"/>';
const loud = document.getElementById('loud'), bars = [.34, .95, .2].map((v, i) => {
  const y = 8 + i * 56, col = [apps[0].c, apps[1].c, apps[2].c][i];
  const name = ['Music', 'Browser', 'Call'][i], wide = [270, 330, 210][i];
  loud.insertAdjacentHTML('beforeend', `<g class="who-loud" tabindex="0" role="button" aria-label="Mute ${name}" aria-pressed="false"><rect x="0" y="${y}" width="400" height="46" rx="16" fill="#1c3a80" opacity=".07"/><rect class="vol" x="0" y="${y}" width="${wide}" height="46" rx="16" fill="${col}"/><rect class="now" x="0" y="${y}" width="46" height="46" rx="16" fill="#fff" opacity=".6"/><g class="ico" transform="translate(13 ${y + 13}) scale(.84)">${apps[i].d}</g><text x="50" y="${y + 28}">${name}</text></g>`);
  const row = loud.lastElementChild, bar = { el: row.querySelector('.now'), max: wide, v, now: v, muted: false };
  row.onclick = () => { bar.muted = !bar.muted; row.setAttribute('aria-pressed', bar.muted); row.classList.toggle('off', bar.muted); row.querySelector('.ico').innerHTML = bar.muted ? quiet : apps[i].d; wake() };
  row.onkeydown = e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); row.onclick() } };
  return bar;
});
let last = 0, frame = 0, clock = 4;
function paint(ms) {
  frame = 0;
  const dt = Math.min(.05, (ms - last) / 1000 || .016); last = ms;
  const moves = !still.matches; if (moves) clock += dt;
  const t = clock, W = sky.width, H = sky.height, gain = all.muted ? 0 : all.v / 100;
  let peak = 0;
  g.globalCompositeOperation = 'source-over'; g.fillStyle = '#eef4ff'; g.fillRect(0, 0, W, H); g.lineCap = 'round';
  apps.forEach((a, i) => {
    const now = a.muted ? 0 : Math.max(0, Math.min(1, sound.on ? sound.level(a) : a.beat(t + i)));
    a.level = moves ? Math.max(now, a.level * Math.exp(-dt * 7)) : now;
    const heard = a.muted ? 0 : a.level * a.v / 100; peak = Math.max(peak, heard);
    a.row.style.setProperty('--l', (heard * 100).toFixed(1));
    const goal = gain * (a.muted ? 0 : a.v / 100) * (.72 + .28 * a.level); a.tall += (goal - a.tall) * (moves ? 1 - Math.exp(-dt * 5) : 1);
    g.beginPath();
    for (let x = -10; x <= W + 10; x += 6) {
      const y = H * (.2 + i * .19) + Math.sin(x * .021 + t * .32 + i * 1.9) * H * .1 + Math.sin(x * .047 - t * .21 + i) * H * .045 * (1 + a.tall);
      x < 0 ? g.moveTo(x, y) : g.lineTo(x, y);
    }
    g.strokeStyle = a.c; g.globalAlpha = .16 + .74 * a.tall; g.lineWidth = 5 + 30 * a.tall; g.stroke(); g.globalAlpha = 1;
  });
  for (const a of keyed) { a.level = Math.max(a.muted ? 0 : a.beat(t), moves ? a.level * Math.exp(-dt * 7) : 0); a.row.style.setProperty('--l', (a.muted ? 0 : a.level * a.v).toFixed(1)) }
  main.style.setProperty('--l', (peak * gain * 100).toFixed(1));
  bars.forEach((b, i) => { const n = b.muted ? 0 : moves ? b.v * (.62 + .38 * Math.abs(Math.sin(t * (2.3 + i) + i))) : b.v; b.now += (n - b.now) * .2; b.el.setAttribute('width', Math.max(b.muted ? 0 : 46, b.max * b.now).toFixed(1)) });
  dirty = false; if (moves) wake();
}
function wake() { if (!frame && !document.hidden) frame = requestAnimationFrame(paint) }
document.addEventListener('visibilitychange', wake); still.addEventListener('change', wake); 
slider(main, all); for (const a of [...apps, ...keyed]) slider(a.row, a);

/* The keys of the card light up while you use them. */
const keycard = document.getElementById('keys'), caps = Object.fromEntries([...keycard.querySelectorAll('kbd')].map(k => [k.textContent.toLowerCase(), k]));
const light = on => e => { const k = caps[{ Escape: 'esc' }[e.key] ?? e.key.toLowerCase().replace('arrow', '')]; if (k) k.classList.toggle('on', on) };
keyrows.addEventListener('keydown', light(true)); addEventListener('keyup', light(false)); addEventListener('blur', () => { for (const k of Object.values(caps)) k.classList.remove('on') });

/* Your colour, light or dark: the same seven as in the program. */
const fly = document.getElementById('fly'), dots = document.getElementById('dots'), theme = document.getElementById('theme');
for (const [name, c] of [['Blue', '#6e9bf8'], ['Teal', '#4fd1c5'], ['Green', '#7bd88f'], ['Amber', '#f5b84b'], ['Coral', '#ff8a7a'], ['Pink', '#f28ac9'], ['Violet', '#b69cff']]) {
  const b = document.createElement('button'); b.type = 'button'; b.setAttribute('aria-label', name); b.style.setProperty('--c', c); b.setAttribute('aria-pressed', c === '#6e9bf8');
  b.onclick = () => { fly.style.setProperty('--accent', c); for (const o of dots.children) o.setAttribute('aria-pressed', o === b) }; dots.append(b);
}
theme.onclick = () => theme.setAttribute('aria-pressed', fly.classList.toggle('dark'));

/* Which app plays where. */
const to = [0, 1, 0], names = ['Music', 'Call', 'Game'], ys = [30, 95, 160], ends = [56, 134], cols = ['#6e9bf8', '#37b79c', '#9a7cf0'];
const ways = document.getElementById('ways'), pick = document.getElementById('pick');
names.forEach((n, i) => {
  ways.insertAdjacentHTML('beforeend', `<path class="way" stroke="${cols[i]}"/>`);
  const b = document.createElement('button'); b.textContent = n; pick.append(b);
  const p = ways.lastElementChild, draw = () => { const y = ends[to[i]] + (i - 1) * 9; p.setAttribute('d', `M132 ${ys[i]} C 260 ${ys[i]}, 290 ${y}, 416 ${y}`); p.style.d = `path("${p.getAttribute('d')}")`; b.setAttribute('aria-pressed', !!to[i]) };
  b.onclick = () => { to[i] ^= 1; draw() }; draw();
});
document.getElementById('copy').onclick = async e => { const b = e.currentTarget; try { await navigator.clipboard.writeText(document.getElementById('code').textContent); b.textContent = 'Copied' } catch { b.textContent = 'Select the lines and press Ctrl+C' } setTimeout(() => b.textContent = 'Copy the lines', 2000) };

/* Downloads, stars and version. Without an answer nothing is shown. */
fetch('api/numbers').then(answer => answer.ok ? answer.json() : {}).then(numbers => {
  const facts = document.getElementById('facts'), word = { downloads: ['download', 'downloads'], stars: ['star', 'stars'] };
  for (const el of facts.querySelectorAll('[data-n]')) {
    const n = numbers[el.dataset.n];
    if (n == null) { el.closest('li').remove(); continue }
    el.textContent = typeof n === 'number' ? n.toLocaleString('en') : n;
  }
  for (const el of facts.querySelectorAll('[data-w]')) el.textContent = word[el.dataset.w][+(numbers[el.dataset.w] !== 1)];
  facts.hidden = !facts.children.length;
}).catch(() => {});
