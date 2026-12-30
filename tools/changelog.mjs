// Makes site/changelog/index.html from CHANGELOG.md, and site/film/index.html from the chapters below.
//   node tools/changelog.mjs           writes both pages
//   node tools/changelog.mjs --check   fails if one of them is not up to date
//   node tools/changelog.mjs --notes 0.2.2   prints that version, for its release on GitHub
//   node tools/changelog.mjs --signed 0.2.4   the same, short, for swell.update, which running copies show
import { readFileSync, writeFileSync } from 'node:fs';

const root = new URL('..', import.meta.url), read = f => readFileSync(new URL(f, root), 'utf8').replace(/\r\n/g, '\n');
const PAGE = 'site/changelog/index.html', REPO = 'https://github.com/Redwan002117/swell';
const [mode, wanted] = process.argv.slice(2);
const stop = why => { console.error(why); process.exit(1) };

const versions = read('CHANGELOG.md').split(/^## /m).slice(1).map(part => {
  const [head, ...rest] = part.split('\n'), found = head.match(/^(\d+\.\d+\.\d+) - (\d{4}-\d\d-\d\d)$/);
  if (!found) stop(`"## ${head}" should be "## 1.2.3 - 2026-12-30".`);
  const [lead, ...groups] = rest.join('\n').split(/^### /m);
  return { version: found[1], date: found[2], body: rest.join('\n').trim(), lead, groups };
});
if (new Set(versions.map(v => v.version)).size !== versions.length) stop('A version is there twice.');

if (mode === '--notes') {
  const one = versions.find(v => v.version === wanted) ?? stop(`CHANGELOG.md has nothing about ${wanted}.`);
  console.log(one.body.replaceAll('](/', '](https://swell.bohuvuj.com/'));
  process.exit();
}
if (mode === '--signed') {
  const one = versions.find(v => v.version === wanted) ?? stop(`CHANGELOG.md has nothing about ${wanted}.`);
  console.log([`## ${one.version} - ${one.date}`, ...one.body.split('\n').filter(l => l.trim() && !l.startsWith('!['))].join('\n'));
  process.exit();
}

const safe = t => t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"([^"]*)"/g, '“$1”').replace(/"/g, '&quot;').replace(/'/g, '’');
const words = t => safe(t).replace(/\*\*(.+?)\*\*/g, '<b>$1</b>').replace(/`(.+?)`/g, '<code>$1</code>')
  .replace(/\[(.+?)\]\((https:\/\/[^)\s]+)\)/g, '<a href="$2" target="_blank" rel="noopener">$1</a>');
const day = d => new Date(d + 'T00:00Z').toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' });

function group(text) {
  const [name, ...lines] = text.trim().split('\n');
  const items = lines.filter(l => l.trim()).map(l => l.startsWith('- ') ? l.slice(2) : stop(`Only list items belong under "${name}": ${l}`));
  return `<section class="card gloss"><h3>${safe(name)}</h3><ul>${items.map(i => `<li>${words(i)}</li>`).join('')}</ul></section>`;
}
function release({ version, date, lead, groups }, at) {
  const lines = lead.trim().split('\n').filter(Boolean), shot = lines.map(l => l.match(/^!\[(.+)\]\((\/changelog\/[\w.]+\.png)\)$/)).find(Boolean);
  const text = lines.filter(l => !l.startsWith('![')).join(' ');
  const get = at ? '' : `<a class="btn main" href="${REPO}/releases/latest/download/swell.exe">Download</a>`;
  return `<article class="ver" id="v${version}" aria-labelledby="h${version}">
  <div class="when"><h2 id="h${version}">${version}</h2><p><time datetime="${date}">${day(date)}</time></p>${get}<a class="on" href="${REPO}/releases/tag/v${version}" target="_blank" rel="noopener">On GitHub</a></div>
  <div class="what"><p class="lead">${words(text)}</p>
${shot ? `<div class="shown"><div class="parts">\n${groups.map(group).join('\n')}\n</div><img src="${shot[2]}" alt="${safe(shot[1])}" width="364" height="680"></div>` : `<div class="parts">\n${groups.map(group).join('\n')}\n</div>`}
  </div>
</article>`;
}

// The bar, the footer and the security rules are the ones of the front page, so there is one place to change them.
const front = read('site/index.html');
const cut = (from, to) => { const a = front.indexOf(from), b = front.indexOf(to, a); if (a < 0 || b < 0) stop(`site/index.html has no ${from}`); return front.slice(a, b + to.length) };
const home = t => t.replaceAll('href="#', 'href="/#').replaceAll('src="icon.png"', 'src="/icon.png"');
const here = (t, path) => t.replace(`class="link" href="${path}"`, `class="link" href="${path}" aria-current="page"`);
const shell = ({ path, title, about, share, image = 'og.png', head = '', main, foot = '' }) => `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
${cut('<meta http-equiv="Content-Security-Policy"', '>')}
<meta name="referrer" content="strict-origin-when-cross-origin">
<title>${title}</title>
<meta name="description" content="${about}">
<meta name="theme-color" content="#eaf1ff">
<link rel="icon" href="/icon.png" type="image/png">
<link rel="canonical" href="https://swell.bohuvuj.com${path}">
<meta property="og:type" content="website">
<meta property="og:title" content="${title}">
<meta property="og:description" content="${share}">
<meta property="og:url" content="https://swell.bohuvuj.com${path}">
<meta property="og:image" content="https://swell.bohuvuj.com/${image}">
<meta name="twitter:card" content="summary_large_image">
<link rel="preload" href="/fonts/bricolage-grotesque.woff2" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="/fonts/figtree.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="/site.css">${head}
</head>
<body class="calm">
<a class="skip" href="#main">Skip to the content</a>

${here(home(cut('<header', '</header>')), path)}

${main}

${home(cut('<footer', '</footer>'))}${foot}
</body>
</html>
`;

// The film has a page of its own, with the same player as on the front page. [second, name, what the voice says]
const chapters = [[0, 'A lot of sound', 'Every app makes its own.'], [7.5, 'Meet Swell', 'One mixer for all of them.'], [11, 'Turn down just one', 'The rest stays as it is.'], [14.9, 'Mute with a click', 'On the icon of the app.'],
  [18.6, 'An output for each app', 'Music here, your call there.'], [28.5, 'In your colour', 'And in your size, light or dark.'], [36.5, '820 KB', 'That is the whole app.'], [41, 'Free', 'No ads, no account, open source.']];
const clock = s => `0:${String(Math.floor(s)).padStart(2, '0')}`;
const pages = {
  [PAGE]: shell({
    path: '/changelog', title: 'What changed in Swell', about: 'Every version of Swell, the volume mixer for the Windows tray, and what is new, better or fixed in it.', share: 'Every version, and what is new, better or fixed in it.',
    main: `<main id="main" class="wrap">
<div class="intro" id="top"><h1>What changed</h1><p>Swell tells you once when there is a new version, and installs it after your click.</p>
<nav class="jump" aria-label="Versions">${versions.map(v => `<a href="#v${v.version}">${v.version}</a>`).join('')}</nav></div>
${versions.map(release).join('\n')}
</main>`,
  }),
  'site/film/index.html': shell({
    path: '/film', title: 'Meet Swell, the film', about: 'What Swell does, in 50 seconds: a volume and an output for each app on Windows 10 and 11.', share: 'What Swell does, in 50 seconds.', image: 'film/poster.jpg',
    foot: '\n\n<script src="/film.js" type="module"></script>',
    main: `<main id="main" class="wrap">
<div class="intro film-top" id="top"><h1>Meet Swell</h1><p>What it does, in 50 seconds. Choose a chapter to jump to it.</p></div>
${cut('  <div class="film gloss">', '</button>\n  </div>')}
<ol class="chapters">${chapters.map(([at, name, line]) => `<li><button class="gloss" type="button" data-at="${at}"><time>${clock(at)}</time><b>${safe(name)}</b>${safe(line)}</button></li>`).join('')}</ol>
<div class="next gloss"><div><h2>Now try it yourself</h2><p>The mixer on the front page works, with sound. The real one is a free download.</p></div><div class="acts"><a class="btn main" href="${REPO}/releases/latest/download/swell.exe">Download Swell</a><a class="btn plain gloss" href="/">Try the mixer</a></div></div>
<p class="thanks">The voice is made by a computer. Music: <a href="https://opengameart.org/content/funky-house" target="_blank" rel="noopener">Funky House</a> by Of Far Different Nature, free for any use (CC0).</p>
</main>`,
  }),
};
for (const [file, page] of Object.entries(pages)) {
  if (mode === '--check') { if (read(file) !== page) stop(`${file} is old. Run: node tools/changelog.mjs`); console.log(`${file} is up to date.`) }
  else { writeFileSync(new URL(file, root), page); console.log(`${file} written`) }
}
