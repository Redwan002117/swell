// The film starts by itself when it is on screen, and quietly. Browsers often allow that only without sound: then a button offers it.
const film = document.querySelector('.film video'), play = document.querySelector('.play'), hear = document.querySelector('.hear');
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches || navigator.connection?.saveData;
let seen = false, resting = false, loud = false;
film.volume = .3;
const go = () => film.play().catch(() => {}); // a pause right after it is no mistake
const start = () => film.play().catch(why => {
  if (why.name !== 'NotAllowedError') return;
  if (film.muted) play.hidden = false; else { film.muted = true; start() }
});
const sound = () => { film.muted = false; if (!loud) { loud = true; if (hear.dataset.again) film.currentTime = 0 } go() };

// Scroll past the film and it shrinks into a bubble in the corner, as far as you have scrolled; scroll back and it grows again.
const slot = document.querySelector('.slot'), card = slot.firstElementChild, less = matchMedia('(prefers-reduced-motion: reduce)');
const sign = d => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true"><path d="${d}"/></svg>`, bubble = document.createElement('div');
bubble.className = 'bubble'; bubble.innerHTML = `<button class="back" type="button" aria-label="Back to the film"></button><div class="tools"><button type="button" data-do="play"></button><button type="button" data-do="sound"></button><button type="button" data-do="close" aria-label="Close the film">${sign('M6 6l12 12M18 6 6 18')}</button></div>`; document.body.append(bubble);
const [toggle, voice, close] = bubble.querySelectorAll('.tools button'), clamp = x => Math.max(0, Math.min(1, x)), mix = (a, b, k) => a + (b - a) * k;
let shut = false, at = 0, last = 0, frame = 0, idle = 0, quiet = true;
function place(now) {
  frame = 0; const dt = Math.min(.05, (now - last) / 1000 || .016); last = now; if (document.fullscreenElement) return;
  const r = slot.getBoundingClientRect(), high = innerHeight, wide = document.documentElement.clientWidth;
  if (at > 0 || !film.paused) { // how far past the film the page is; when it rests in between, the nearer end wins
    let goal = shut ? 0 : clamp((40 - r.top - r.height * .15) / (r.height * .7)); if (quiet || less.matches) goal = goal > .4 ? 1 : 0;
    at = less.matches ? goal : at + (goal - at) * (1 - Math.exp(-dt * 13)); if (Math.abs(goal - at) < .002) at = goal; else ask();
  }
  const grow = 'grow' in slot.dataset && !less.matches ? clamp((high - r.top) / (high * .7)) : 1, k = at * at * (3 - 2 * at), css = card.style;
  if (at === 0) { slot.style.height = css.position = css.width = css.height = css.left = css.top = css.borderRadius = film.style.borderRadius = css.transformOrigin = ''; css.transform = grow < 1 ? `scale(${mix(.88, 1, 1 - (1 - grow) ** 2)})` : '' }
  else {
    const tall = r.height, gap = wide < 680 ? 12 : 20, small = wide < 680 ? Math.min(210, wide * .55) : 340, s = mix(1, small / r.width, k);
    slot.style.height = tall + 'px'; Object.assign(css, { position: 'fixed', left: 0, top: 0, width: r.width + 'px', height: tall + 'px', transformOrigin: '0 0', borderRadius: mix(32, 22 / s, k) + 'px', transform: `translate(${mix(r.left, wide - gap - small, k)}px, ${mix(r.top, high - gap - tall * small / r.width, at)}px) scale(${s})` });
    film.style.borderRadius = mix(23, 16 / s, k) + 'px'; bubble.style.width = small + 'px'; bubble.style.height = tall * small / r.width + 'px';
  }
  card.classList.toggle('small', at > .02); film.controls = at < .3; bubble.classList.toggle('on', at > .985);
}
const ask = () => { frame ||= requestAnimationFrame(place) };
const moved = () => { quiet = false; clearTimeout(idle); idle = setTimeout(() => { quiet = true; ask() }, 130); ask() };
addEventListener('scroll', moved, { passive: true }); addEventListener('resize', ask); document.addEventListener('fullscreenchange', ask); ask();
const leave = async () => { if (!at) return; bubble.classList.remove('on'); await card.animate({ opacity: [1, 0] }, { duration: 160, fill: 'forwards' }).finished; shut = true; at = 0; place(performance.now()); for (const a of card.getAnimations()) a.cancel() };
bubble.querySelector('.back').onclick = () => slot.scrollIntoView({ block: 'center' });
toggle.onclick = () => film.paused ? go() : film.pause(); voice.onclick = () => { film.muted ? sound() : film.muted = true }; close.onclick = () => { film.pause(); leave() };
const signs = () => { toggle.innerHTML = sign(film.paused ? 'M8 5.500v13l11-6.500z' : 'M8.500 5.500v13M15.500 5.500v13'); toggle.setAttribute('aria-label', film.paused ? 'Play' : 'Pause'); voice.innerHTML = sign(film.muted ? 'M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM16 9.500l5 5M21 9.500l-5 5' : 'M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM15.500 9a4 4 0 0 1 0 6M18 6.500a8 8 0 0 1 0 11'); voice.setAttribute('aria-label', film.muted ? 'Turn on the sound' : 'Mute') };
for (const e of ['play', 'pause', 'volumechange']) film.addEventListener(e, () => { signs(); ask() }); signs();

new IntersectionObserver(([now]) => {
  if (document.fullscreenElement || document.pictureInPictureElement) return;
  if (now.isIntersecting) { shut = false; if (!calm && (!seen || resting)) { seen = true; resting = false; start() } }
  else if (!film.paused && now.boundingClientRect.top > 0) { resting = true; film.pause() } // it is below: rest until you are back
}, { threshold: .55 }).observe(slot);
if (calm) play.hidden = false;
play.onclick = () => { seen = true; loud = true; film.muted = false; go(); film.focus() };
hear.onclick = () => { hear.dataset.again = 1; sound(); film.focus() };
const tell = () => { hear.hidden = !film.muted || film.paused };
film.addEventListener('play', () => { play.hidden = true; tell(); if (!film.muted) dispatchEvent(new Event('film-sound')) });
film.addEventListener('pause', tell);
film.addEventListener('volumechange', () => { tell(); if (!film.muted && !film.paused) dispatchEvent(new Event('film-sound')) });
film.addEventListener('ended', () => { play.hidden = false; leave() });
addEventListener('mixer-sound', () => { if (!film.paused) film.pause() });

// The parts of the film, on its own page.
const parts = [...document.querySelectorAll('.chapters button')];
for (const b of parts) b.onclick = () => { seen = true; film.currentTime = +b.dataset.at; sound() };
if (parts.length) film.addEventListener('timeupdate', () => {
  const at = parts.findLastIndex(b => film.currentTime >= +b.dataset.at - .05);
  parts.forEach((b, i) => i === at ? b.setAttribute('aria-current', 'true') : b.removeAttribute('aria-current'));
});
