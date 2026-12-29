// How often swell.exe was downloaded, over all releases. Asked here and kept for an hour, so that the browsers of visitors
// contact only this site.
export async function GET() {
  try {
    const answer = await fetch('https://api.github.com/repos/Redwan002117/swell/releases?per_page=100', {
      headers: { Accept: 'application/vnd.github+json', 'User-Agent': 'swell-website' },
      signal: AbortSignal.timeout(5000),
    });
    if (!answer.ok) throw new Error('GitHub said ' + answer.status);
    const files = (await answer.json()).flatMap(release => release.assets).filter(file => file.name === 'swell.exe');
    const downloads = files.reduce((sum, file) => sum + file.download_count, 0);
    return Response.json({ downloads }, { headers: { 'Cache-Control': 'public, s-maxage=3600, stale-while-revalidate=86400' } });
  } catch (error) {
    console.error(error);
    return Response.json({ downloads: null }, { status: 502, headers: { 'Cache-Control': 'public, s-maxage=60' } });
  }
}
