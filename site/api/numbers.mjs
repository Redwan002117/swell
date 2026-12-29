// Downloads of swell.exe over all releases, stars and the newest version. Asked here and kept for an hour, so that the
// browsers of visitors contact only this site.
const ask = async path => {
  const answer = await fetch('https://api.github.com/repos/Redwan002117/swell' + path, {
    headers: { Accept: 'application/vnd.github+json', 'User-Agent': 'swell-website' },
    signal: AbortSignal.timeout(5000),
  });
  if (!answer.ok) throw new Error(`GitHub said ${answer.status} for "${path}"`);
  return answer.json();
};

export async function GET() {
  try {
    const [project, releases] = await Promise.all([ask(''), ask('/releases?per_page=100')]);
    const files = releases.flatMap(release => release.assets).filter(file => file.name === 'swell.exe');
    const numbers = {
      downloads: files.reduce((sum, file) => sum + file.download_count, 0),
      stars: project.stargazers_count,
      version: releases.find(release => !release.draft && !release.prerelease)?.tag_name.replace(/^v/, '') ?? null,
    };
    return Response.json(numbers, { headers: { 'Cache-Control': 'public, s-maxage=3600, stale-while-revalidate=86400' } });
  } catch (error) {
    console.error(error);
    return Response.json({}, { status: 502, headers: { 'Cache-Control': 'public, s-maxage=60' } });
  }
}
