// Short silent loops play while they are on screen. People who asked for less motion or to save data get a play button instead.
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches || navigator.connection?.saveData;
const watch = new IntersectionObserver(all => { for (const { target, isIntersecting } of all) isIntersecting ? target.play().catch(() => { target.controls = true }) : target.pause() }, { threshold: .35 });
for (const clip of document.querySelectorAll('.clip')) calm ? clip.controls = true : watch.observe(clip);

for (const b of document.querySelectorAll('.copy')) {
  const words = b.textContent, lines = b.closest('.card').querySelector('pre');
  b.onclick = async () => { try { await navigator.clipboard.writeText(lines.textContent); b.textContent = 'Copied' } catch { b.textContent = 'Select it and press Ctrl+C' } setTimeout(() => { b.textContent = words }, 2000) };
}
