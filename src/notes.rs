//! What changed in each version, for the page in the settings. The words come from `CHANGELOG.md`, and those about a
//! version that is not here yet from the signed file that offers it.

#[derive(Clone, PartialEq, Debug)]
pub enum Line {
    /// "Added", "Changed", "Fixed".
    Kind(String),
    Text(String),
    /// An item of a list, and how many of its letters are bold, from the start.
    Point(String, u32),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Release {
    pub version: String,
    pub date: String,
    pub lines: Vec<Line>,
}

/// The page shows this many versions. The website has all of them.
const RECENT: usize = 3;

/// The recent versions up to this one, the newest first.
pub fn own() -> Vec<Release> {
    let mut all = read(include_str!("../CHANGELOG.md"));
    all.truncate(RECENT);
    all
}

pub fn read(text: &str) -> Vec<Release> {
    let mut all: Vec<Release> = vec![];
    for line in text.lines().map(str::trim) {
        if let Some((version, date)) = line.strip_prefix("## ").map(|l| l.split_once(" - ").unwrap_or((l, ""))) {
            all.push(Release { version: version.into(), date: day(date), lines: vec![] });
            continue;
        }
        let Some(now) = all.last_mut().filter(|_| !line.is_empty() && !line.starts_with("![")) else { continue };
        now.lines.push(match (line.strip_prefix("### "), line.strip_prefix("- ")) {
            (Some(kind), _) => Line::Kind(plain(kind)),
            (_, Some(point)) => {
                let bold = point
                    .strip_prefix("**")
                    .and_then(|p| p.split_once("**"))
                    .map_or(0, |(bold, _)| plain(bold).encode_utf16().count());
                Line::Point(plain(point), bold as u32)
            }
            _ => Line::Text(plain(line)),
        });
    }
    all
}

/// "2026-12-30" as "30 December 2026".
fn day(date: &str) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let parts: Vec<usize> = date.split('-').filter_map(|p| p.parse().ok()).collect();
    match parts[..] {
        [year, month @ 1..=12, day] => format!("{day} {} {year}", MONTHS[month - 1]),
        _ => date.into(),
    }
}

/// Without the marks for bold and code, and with only the words of a link.
fn plain(text: &str) -> String {
    let text = text.replace("**", "").replace('`', "");
    let (mut out, mut rest) = (String::new(), text.as_str());
    while let Some((before, words, after)) = rest.split_once("](").and_then(|(left, right)| {
        let (before, words) = left.rsplit_once('[')?;
        Some((before, words, right.split_once(')')?.1))
    }) {
        out.push_str(before);
        out.push_str(words);
        rest = after;
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_changelog_is_read() {
        let text = "# Changes\n\nNot shown.\n\n## 1.2.3 - 2026-12-30\n\nA [gear](https://x.y/z) and `code`.\n\n![Picture](/a.png)\n\n### New\n\n- **Bold.** One [a](b) two [c](d).\n\n## 1.2.2 - 2026-02-01\n";
        let all = read(text);
        assert_eq!((all.len(), all[0].version.as_str(), all[0].date.as_str()), (2, "1.2.3", "30 December 2026"));
        let lines =
            [Line::Text("A gear and code.".into()), Line::Kind("New".into()), Line::Point("Bold. One a two c.".into(), 5)];
        assert_eq!(all[0].lines, lines);
        assert_eq!(plain("half [a link]( and [b"), "half [a link]( and [b");
    }

    #[test]
    fn this_version_says_what_changed() {
        let all = own();
        assert_eq!(all[0].version, env!("CARGO_PKG_VERSION"), "CHANGELOG.md begins with the version in Cargo.toml");
        assert_eq!(all.len(), RECENT);
        for release in read(include_str!("../CHANGELOG.md")) {
            assert!(!release.lines.is_empty() && release.date.contains(' '), "{}", release.version);
        }
    }
}
