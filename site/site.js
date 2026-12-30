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

function slider(row, app, name) {
  const s = row.querySelector('.slide'), out = row.querySelector('output'), mute = row.querySelector('.mute');
  const show = () => {
    row.style.setProperty('--v', app.v); row.classList.toggle('muted', !!app.muted);
    out.textContent = app.muted ? 'Muted' : app.v + '%';
    mute.setAttribute('aria-pressed', !!app.muted);
    s.setAttribute('aria-valuenow', app.v); s.setAttribute('aria-valuetext', out.textContent);
    dirty = true; wake();
  };
  const put = v => { app.v = Math.round(Math.max(0, Math.min(100, v))); app.muted = false; show() };
  const at = e => { const r = s.getBoundingClientRect(); put((e.clientX - r.left) / r.width * 100) };
  s.addEventListener('pointerdown', e => { if (e.button) return; s.setPointerCapture(e.pointerId); s.dataset.on = 1; at(e) });
  s.addEventListener('pointermove', e => { if (s.dataset.on) at(e) });
  for (const n of ['pointerup', 'pointercancel']) s.addEventListener(n, () => delete s.dataset.on);
  s.addEventListener('keydown', e => {
    const by = { ArrowLeft: -2, ArrowRight: 2, ArrowDown: -2, ArrowUp: 2, PageDown: -10, PageUp: 10 }[e.key];
    if (by) put(app.v + by); else if (e.key === 'Home') put(0); else if (e.key === 'End') put(100);
    else if (e.key.toLowerCase() === 'm' && !e.ctrlKey && !e.metaKey) { app.muted = !app.muted; show() } else return;
    e.preventDefault();
  });
  mute.addEventListener('click', () => { app.muted = !app.muted; show() });
  app.show = show; show();
}
const html = (name, c, d, small = '') => `<div class="fill"></div><div class="level"></div><div class="slide" tabindex="0" role="slider" aria-label="${name} volume" aria-valuemin="0" aria-valuemax="100"></div><button class="mute" aria-label="Mute ${name}" aria-pressed="false">${icon(d)}</button>${small}<output></output>`;
const main = document.createElement('div'); main.className = 'row all'; main.style.setProperty('--c', '#6e9bf8'); main.innerHTML = html('Main', '', speaker);
rows.append(main); rows.insertAdjacentHTML('beforeend', '<h3>Apps</h3>');
for (const a of apps) {
  const row = document.createElement('div'); row.className = 'row'; row.style.setProperty('--c', a.c);
  row.innerHTML = html(a.name, a.c, a.d, `<div class="txt"><b>${a.name}</b><small></small></div>`) + `<button class="more" aria-expanded="false" aria-label="Outputs for ${a.name}">${icon(chevron)}</button>`;
  const outs = document.createElement('div'); outs.className = 'outs'; const box = document.createElement('div'); outs.append(box);
  const where = () => { row.querySelector('small').textContent = a.out ? 'on ' + a.out : ''; row.querySelector('small').hidden = !a.out; for (const b of box.children) b.setAttribute('aria-pressed', b.textContent === (a.out || 'Default')) };
  for (const n of ['Default', 'Speakers', 'Headphones']) { const b = document.createElement('button'); b.textContent = n; b.onclick = () => { a.out = n === 'Default' ? '' : n; where() }; box.append(b) }
  const more = row.querySelector('.more');
  more.onclick = () => { const on = !outs.classList.contains('open'); for (const o of rows.querySelectorAll('.outs.open')) { o.classList.remove('open'); o.previousElementSibling.querySelector('.more').setAttribute('aria-expanded', false) } outs.classList.toggle('open', on); more.setAttribute('aria-expanded', on) };
  rows.append(row, outs); a.row = row; a.level = 0; a.tall = 0; where();
}

/* The sky: a ribbon of light for each app, as thick as the app is loud. */
const sky = document.getElementById('sky'), g = sky.getContext('2d');
const loud = document.getElementById('loud'), bars = [.34, .95, .2].map((v, i) => {
  const y = 8 + i * 56, col = [apps[0].c, apps[1].c, apps[2].c][i];
  loud.insertAdjacentHTML('beforeend', `<rect x="0" y="${y}" width="400" height="46" rx="16" fill="#1c3a80" opacity=".07"/><rect x="0" y="${y}" width="${[270, 330, 210][i]}" height="46" rx="16" fill="${col}"/><rect x="0" y="${y}" width="46" height="46" rx="16" fill="#fff" opacity=".6"/><text x="18" y="${y + 28}">${['Music', 'Browser', 'Call'][i]}</text>`);
  return { el: loud.querySelectorAll('rect')[i * 3 + 2], max: [270, 330, 210][i], v, now: v };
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
    const now = a.muted ? 0 : Math.max(0, Math.min(1, a.beat(t + i)));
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
  main.style.setProperty('--l', (peak * gain * 100).toFixed(1));
  bars.forEach((b, i) => { const n = moves ? b.v * (.62 + .38 * Math.abs(Math.sin(t * (2.3 + i) + i))) : b.v; b.now += (n - b.now) * .2; b.el.setAttribute('width', Math.max(46, b.max * b.now).toFixed(1)) });
  dirty = false; if (moves) wake();
}
function wake() { if (!frame && !document.hidden) frame = requestAnimationFrame(paint) }
document.addEventListener('visibilitychange', wake); still.addEventListener('change', wake); 
slider(main, all); for (const a of apps) slider(a.row, a);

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

// The film: one large button to start it. After that the player's own controls take over.
{
  const film = document.querySelector('.film video'), play = document.querySelector('.play');
  play.hidden = false;
  play.onclick = () => { film.play(); film.focus() };
  film.addEventListener('play', () => { play.hidden = true });
}
