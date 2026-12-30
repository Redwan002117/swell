// The film starts by itself when it is on screen, and quietly. Browsers often allow that only without sound: then a button offers it.
const film = document.querySelector('.film video'), play = document.querySelector('.play'), hear = document.querySelector('.hear');
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches || navigator.connection?.saveData;
let seen = false, resting = false, loud = false;
film.volume = .3;
const start = () => film.play().catch(why => {
  if (why.name !== 'NotAllowedError') return;
  if (film.muted) play.hidden = false; else { film.muted = true; start() }
});
const sound = () => { film.muted = false; if (!loud) { loud = true; if (hear.dataset.again) film.currentTime = 0 } film.play() };
new IntersectionObserver(([now]) => {
  if (document.fullscreenElement || document.pictureInPictureElement) return;
  if (now.isIntersecting && !calm && (!seen || resting)) { seen = true; resting = false; start() }
  else if (!now.isIntersecting && !film.paused) { resting = true; film.pause() }
}, { threshold: .55 }).observe(film);
if (calm) play.hidden = false;
play.onclick = () => { seen = true; loud = true; film.muted = false; film.play(); film.focus() };
hear.onclick = () => { hear.dataset.again = 1; sound(); film.focus() };
const tell = () => { hear.hidden = !film.muted || film.paused };
film.addEventListener('play', () => { play.hidden = true; tell(); if (!film.muted) dispatchEvent(new Event('film-sound')) });
film.addEventListener('pause', tell);
film.addEventListener('volumechange', () => { tell(); if (!film.muted && !film.paused) dispatchEvent(new Event('film-sound')) });
film.addEventListener('ended', () => { play.hidden = false });
addEventListener('mixer-sound', () => { if (!film.paused) film.pause() });

// The parts of the film, on its own page.
const parts = [...document.querySelectorAll('.chapters button')];
for (const b of parts) b.onclick = () => { seen = true; film.currentTime = +b.dataset.at; sound() };
if (parts.length) film.addEventListener('timeupdate', () => {
  const at = parts.findLastIndex(b => film.currentTime >= +b.dataset.at - .05);
  parts.forEach((b, i) => i === at ? b.setAttribute('aria-current', 'true') : b.removeAttribute('aria-current'));
});
