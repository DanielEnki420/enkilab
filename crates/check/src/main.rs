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
    ("decolab", "decolab"),
    ("dwc", "dwc-grower-edition"),
    ("soil-coco", "soil-coco-grower-edition"),
    ("ferrum-nova", "ferrum-nova"),
    ("correctness-checks", "correctness-checks"),
    ("humanism", "humanism"),
    ("atmotube", "atmotube-prometheus"),
    ("notes", "apple-notes-to-pages"),
    ("dns-blocklist-builder", "dns-blocklist-builder"),
    ("faktenchecker", "faktenchecker"),
    ("katzen-analyzer", "katzen-analyzer"),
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
        format!("#olivera a[href='https://www.oli-vera.eu/{lang}']"),
    ] {
        require(&doc, &query)?;
    }
    for query in [
        "article#dwc a[href='https://danielenki420.github.io/dwc-grower-edition/']",
        "article#soil-coco a[href='https://danielenki420.github.io/soil-coco-grower-edition/']",
        "article#ferrum-nova a[href='https://danielenki420.github.io/ferrum-nova/']",
        "nav a[href='/']",
        "nav a[href='/en/']",
        "main .crest img",
        "main .crest .crest-brand img.seal[src='/enki.webp'][alt] + a.wordmark",
        "footer .footer-philosophy .footer-stack",
        "footer .footer-philosophy .footer-motto",
        "main .crest a.wordmark svg[aria-label='EnkiLab']",
        "#projects article#ai-world-championship h4",
        "article#ai-world-championship img[src='/projects/ai-world-championship.webp'][alt]",
        ".featured img[src='/projects/decolab.webp'][alt]",
        ".featured img[src='/projects/ferrum-nova.webp'][alt]",
        "nav.topics a[href='#olivera']",
        ".skip[href='#projects']",
        "header .section-link[href='#projects']",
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
        for tag in ["h4", "p"] {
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
    if doc
        .select(&Selector::parse(".featured article").unwrap())
        .count()
        != 4
    {
        return Err("expected four featured projects".into());
    }
    for topic in ["homelab", "growing", "tools", "games", "education"] {
        require(&doc, &format!("nav.topics a[href='#{topic}']"))?;
        require(&doc, &format!("#projects section#{topic}"))?;
    }
    let motto = require(&doc, "footer .footer-motto")?
        .text()
        .collect::<String>();
    if motto.trim() != "Verify the result, not the response." {
        return Err("incorrect footer motto".into());
    }
    let stack = doc
        .select(&Selector::parse("footer .footer-stack span").unwrap())
        .map(|element| element.text().collect::<String>())
        .collect::<Vec<_>>();
    if stack
        != [
            "Built with Astro",
            "Validated with Rust",
            "Correctness Checks",
        ]
    {
        return Err("incorrect footer technology labels".into());
    }
    let heading = require(&doc, "main h1[lang=en]")?
        .text()
        .collect::<String>();
    if heading.trim() != "Independent Engineering & Open Source" {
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
    for name in [
        "enki.webp",
        "projects/decolab.webp",
        "projects/ferrum-nova.webp",
        "projects/dwc.webp",
        "projects/soil-coco.webp",
        "projects/dns-blocklist-builder.webp",
        "projects/faktenchecker.webp",
        "projects/humanism.webp",
        "projects/ai-world-championship.webp",
    ] {
        let image = read(root, name)?;
        if image.get(..4) != Some(b"RIFF") || image.get(8..12) != Some(b"WEBP") {
            return Err(format!("invalid WebP: {name}"));
        }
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
fn validate_revision(root: &Path, revision: &str) -> Result<()> {
    if revision.len() != 40 || !revision.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("expected a full commit SHA".into());
    }
    for (_, file, _) in PAGES {
        let doc = Html::parse_document(&html(root, file)?);
        let marker = require(&doc, "meta[name='build-revision']")?;
        if marker.attr("content") != Some(revision) {
            return Err(format!(
                "{file}: artifact revision differs from the workflow commit"
            ));
        }
    }
    Ok(())
}
fn run(args: &[String]) -> Result<()> {
    match args {
        [cmd, dir] if cmd == "dist" => validate(Path::new(dir)),
        [cmd, dir] if cmd == "production" => live(Path::new(dir), "https://enkilab.eu"),
        [cmd, dir, revision] if cmd == "production" => {
            let root = Path::new(dir);
            validate_revision(root, revision)?;
            live(root, "https://enkilab.eu")
        }
        [cmd, dir, port] if cmd == "fixture" => {
            let port = port.parse::<u16>().map_err(|_| "invalid loopback port")?;
            live(Path::new(dir), &format!("http://127.0.0.1:{port}"))
        }
        _ => Err("usage: enkilab-check dist DIR | fixture DIR PORT | production DIR [SHA]".into()),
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
