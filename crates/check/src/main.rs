//! Validate the rendered catalogue and compare a running site to the checked build.
use scraper::{ElementRef, Html, Selector};
use std::{
    env, fs,
    path::Path,
    process::{Command, ExitCode},
};

type Result<T> = std::result::Result<T, String>;
const PAGES: [(&str, &str, &str); 2] = [("/", "index.html", "de"), ("/en/", "en/index.html", "en")];
const REPOS: &[(&str, &str)] = &[
    ("dwc", "dwc-grower-edition"),
    ("soil-coco", "soil-coco-grower-edition"),
    ("ferrum-nova", "ferrum-nova"),
    ("correctness-checks", "correctness-checks"),
    ("humanism", "humanism"),
    ("atmotube", "atmotube-prometheus"),
    ("notes", "apple-notes-to-pages"),
];
fn require<'a>(doc: &'a Html, query: &str) -> Result<ElementRef<'a>> {
    let selector = Selector::parse(query).map_err(|e| e.to_string())?;
    let mut matches = doc.select(&selector);
    let first = matches.next().ok_or_else(|| format!("missing {query}"))?;
    if matches.next().is_some() {
        return Err(format!("duplicate {query}"));
    }
    Ok(first)
}

fn catalogue(html: &str, lang: &str) -> Result<()> {
    let doc = Html::parse_document(html);
    let home = if lang == "de" { "/" } else { "/en/" };
    for query in [
        format!("html[lang='{lang}']"),
        format!("nav a[aria-current='page'][href='{home}']"),
        format!("link[rel=canonical][href='https://enkilab.eu{home}']"),
    ] {
        require(&doc, &query)?;
    }
    for query in [
        "nav a[href='/']",
        "nav a[href='/en/']",
        "main img[src='/enki.webp'][alt]",
        "#projects article#ai-world-championship h3",
        "#olivera a[href='https://www.oli-vera.eu/']",
        "a[href='#projects']",
        "meta[name='build-revision'][content]",
    ] {
        require(&doc, query)?;
    }
    for (id, repo) in REPOS {
        require(
            &doc,
            &format!("article#{id} a[href='https://github.com/DanielEnki420/{repo}']"),
        )?;
    }
    for card in doc.select(&Selector::parse("#projects article").unwrap()) {
        for tag in ["h3", "p"] {
            let selector = Selector::parse(tag).unwrap();
            let text = card
                .select(&selector)
                .next()
                .map(|el| el.text().collect::<String>())
                .unwrap_or_default();
            if text.trim().is_empty() {
                return Err(format!(
                    "missing {tag} text in {}",
                    card.attr("id").unwrap_or("project")
                ));
            }
        }
    }
    let heading = require(&doc, "main h1")?.text().collect::<String>();
    if heading.trim()
        != if lang == "de" {
            "Projektverzeichnis"
        } else {
            "Project directory"
        }
    {
        return Err(format!("wrong heading for {lang}"));
    }
    if doc
        .select(&Selector::parse("script,iframe").unwrap())
        .next()
        .is_some()
    {
        return Err("unexpected active client content".into());
    }
    Ok(())
}
fn read(root: &Path, name: &str) -> Result<Vec<u8>> {
    fs::read(root.join(name)).map_err(|e| format!("{name}: {e}"))
}
fn html(root: &Path, name: &str) -> Result<String> {
    String::from_utf8(read(root, name)?).map_err(|e| format!("{name}: {e}"))
}
fn validate(root: &Path) -> Result<()> {
    for (_, file, lang) in PAGES {
        catalogue(&html(root, file)?, lang).map_err(|e| format!("{file}: {e}"))?;
    }
    let missing = Html::parse_document(&html(root, "404.html")?);
    require(&missing, "main a[href='/']")?;
    require(&missing, "main [lang=en] a[href='/en/']")?;
    let image = read(root, "enki.webp")?;
    if image.get(..4) != Some(b"RIFF") || image.get(8..12) != Some(b"WEBP") {
        return Err("invalid emblem".into());
    }
    Ok(())
}
// curl supplies TLS, deadlines, response size limits and a status independent of the body.
fn compare(base: &str, route: &str, status: &str, mime: &str, expected: &[u8]) -> Result<()> {
    let out = Command::new("curl")
        .args([
            "-q",
            "--silent",
            "--show-error",
            "--connect-timeout",
            "3",
            "--max-time",
            "8",
            "--max-filesize",
            "2097152",
            "--write-out",
            "\n%{http_code} %{content_type}",
            &format!("{base}{route}"),
        ])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("{route}: curl {}", out.status));
    }
    let split = out
        .stdout
        .iter()
        .rposition(|b| *b == b'\n')
        .ok_or("missing HTTP metadata")?;
    let body = &out.stdout[..split];
    let meta = String::from_utf8_lossy(&out.stdout[split + 1..]);
    if meta.split(';').next() != Some(&format!("{status} {mime}")) {
        return Err(format!(
            "{route}: expected {status} {mime} and checked artifact, received {meta}"
        ));
    }
    if body != expected {
        return Err(format!(
            "{route}: delivered bytes differ from checked artifact"
        ));
    }
    Ok(())
}
fn live(root: &Path, base: &str) -> Result<()> {
    validate(root)?;
    for (route, file, _) in PAGES {
        compare(base, route, "200", "text/html", &read(root, file)?)?;
    }
    compare(
        base,
        "/enki.webp",
        "200",
        "image/webp",
        &read(root, "enki.webp")?,
    )?;
    compare(
        base,
        "/__enkilab_missing_page__/",
        "404",
        "text/html",
        &read(root, "404.html")?,
    )
}
fn run(args: &[String]) -> Result<()> {
    match args {
        [cmd, dir] if cmd == "dist" => validate(Path::new(dir)),
        [cmd, dir] if cmd == "production" => live(Path::new(dir), "https://enkilab.eu"),
        [cmd, dir, port] if cmd == "fixture" => {
            let port = port.parse::<u16>().map_err(|_| "invalid loopback port")?;
            live(Path::new(dir), &format!("http://127.0.0.1:{port}"))
        }
        _ => Err("usage: enkilab-check dist DIR | fixture DIR PORT | production DIR".into()),
    }
}
fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => {
            println!("EnkiLab checks passed");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("EnkiLab check failed: {message}");
            ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_catalogue_fails() {
        assert!(catalogue("<html lang='de'>", "de").is_err());
    }
    #[test]
    fn duplicate_match_fails() {
        assert!(require(&Html::parse_fragment("<p>a</p><p>b</p>"), "p").is_err());
    }
    #[test]
    fn fixture_requires_numeric_port() {
        assert!(run(&["fixture".into(), "dist".into(), "https://enkilab.eu".into()]).is_err());
    }
}
