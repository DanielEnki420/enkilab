//! Validate the rendered catalogue and compare a running site to the checked build.
use scraper::{ElementRef, Html, Selector};
use std::{
    collections::BTreeSet,
    env, fs,
    path::Path,
    process::{Command, ExitCode},
    time::{SystemTime, UNIX_EPOCH},
};

type Result<T> = std::result::Result<T, String>;
const PAGES: [(&str, &str, &str); 2] = [("/", "index.html", "de"), ("/en/", "en/index.html", "en")];
// Every generated HTML document carries the same policy as its first resource-relevant element.
const HTML_DOCUMENTS: [&str; 7] = [
    "index.html",
    "en/index.html",
    "404.html",
    "impressum/index.html",
    "datenschutz/index.html",
    "en/imprint/index.html",
    "en/privacy/index.html",
];
const CSP: &str = "default-src 'none'; img-src 'self'; font-src 'self'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'";
const CSP_META: &str = "head meta[http-equiv='Content-Security-Policy']";
const SECURITY_TXT: &str = "security.txt";
// RFC 9116 location first; the top-level copy serves legacy clients and must stay identical.
const WELL_KNOWN_SECURITY_TXT: &str = ".well-known/security.txt";
const SECURITY_CANONICAL: [&str; 2] = [
    "https://enkilab.eu/.well-known/security.txt",
    "https://enkilab.eu/security.txt",
];
// Files the live comparison would silently lose if the build stopped producing them.
const REQUIRED_FILES: [&str; 8] = [
    "apple-touch-icon.png",
    "favicon.ico",
    "licenses/Jost-OFL.txt",
    "licenses/Poiret-One-OFL.txt",
    "olivera-logo-white.png",
    "robots.txt",
    "sitemap.xml",
    "social-card.jpg",
];
// Same limit for the artifact and for each download of the live check.
const MAX_FILE_BYTES: u64 = 2_097_152;
const DAY: i64 = 86_400;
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
    require(&doc, "head link[rel='icon']")?;
    require(
        &doc,
        "head link[rel='icon'][href='/favicon.webp'][type='image/webp'][sizes='48x48']",
    )?;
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
        "article#ai-world-championship a[href='https://championship.enkilab.eu/']",
        "article#ai-world-championship img[src='/projects/ai-world-championship.webp'][alt]",
        ".featured img[src='/projects/decolab.webp'][alt]",
        ".featured img[src='/projects/ferrum-nova.webp'][alt]",
        "nav.topics a[href='#olivera']",
        ".skip[href='#projects']",
        "header .section-link[href='#projects']",
        "meta[name='build-revision'][content]",
        "main .crest img.seal[fetchpriority='high']",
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
    if require(&doc, "main .crest img.seal")?.attr("loading") == Some("lazy") {
        return Err("emblem must not use lazy loading".into());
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
// default-src 'none' would silently block manifests and data URIs, so they must not appear.
fn security_policy(html: &str) -> Result<()> {
    let doc = Html::parse_document(html);
    let meta = require(&doc, CSP_META)?;
    if meta.attr("content") != Some(CSP) {
        return Err("incorrect content security policy".into());
    }
    for element in doc.select(&Selector::parse("head > *").unwrap()) {
        if element.id() == meta.id() {
            break;
        }
        if matches!(element.value().name(), "style" | "link" | "script") {
            return Err("content security policy must precede styles and links".into());
        }
    }
    if doc
        .select(&Selector::parse("link[rel~='manifest']").unwrap())
        .next()
        .is_some()
    {
        return Err("unexpected manifest blocked by the policy".into());
    }
    let data = Selector::parse("[src^='data:'], [srcset*='data:'], [href^='data:']").unwrap();
    if doc.select(&data).next().is_some() {
        return Err("unexpected data URI blocked by the policy".into());
    }
    Ok(())
}

// Howard Hinnant's civil-calendar algorithms; the round trip rejects impossible dates.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}
/// Parse the RFC 3339 UTC form used in security.txt: YYYY-MM-DDTHH:MM:SSZ.
fn parse_expires(value: &str) -> Result<i64> {
    let invalid = || format!("{SECURITY_TXT}: invalid Expires {value}");
    let b = value.as_bytes();
    if b.len() != 20
        || [4, 7].iter().any(|&i| b[i] != b'-')
        || b[10] != b'T'
        || [13, 16].iter().any(|&i| b[i] != b':')
        || b[19] != b'Z'
    {
        return Err(invalid());
    }
    let num = |range: std::ops::Range<usize>| -> Result<i64> {
        let part = &value[range];
        if !part.bytes().all(|c| c.is_ascii_digit()) {
            return Err(invalid());
        }
        part.parse().map_err(|_| invalid())
    };
    let (year, month, day) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (hour, minute, second) = (num(11..13)?, num(14..16)?, num(17..19)?);
    let days = days_from_civil(year, month, day);
    if !(1..=12).contains(&month)
        || civil_from_days(days) != (year, month, day)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return Err(invalid());
    }
    Ok(days * DAY + hour * 3600 + minute * 60 + second)
}
fn now() -> Result<i64> {
    // ENKILAB_CHECK_NOW (Unix seconds) makes expiry counter-tests reproducible.
    match env::var("ENKILAB_CHECK_NOW") {
        Ok(value) => value
            .parse()
            .map_err(|_| "invalid ENKILAB_CHECK_NOW".to_string()),
        Err(_) => SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs() as i64)
            .map_err(|e| e.to_string()),
    }
}
/// Build checks reject an expired or overlong file. Live checks also warn 30 days ahead,
/// so the monitor turns red while there is still time to renew and republish.
fn security_txt(root: &Path, now: i64, renewal_window: bool) -> Result<()> {
    let text = html(root, SECURITY_TXT)?;
    let field = |name: &str| -> Vec<&str> {
        text.lines()
            .filter_map(|line| line.strip_prefix(name)?.strip_prefix(": "))
            .map(str::trim)
            .collect()
    };
    let contacts = field("Contact");
    if contacts.is_empty() || contacts.iter().any(|c| !c.starts_with("https://")) {
        return Err(format!("{SECURITY_TXT}: missing or non-HTTPS Contact"));
    }
    if field("Canonical") != SECURITY_CANONICAL {
        return Err(format!("{SECURITY_TXT}: incorrect Canonical"));
    }
    let [expires] = field("Expires")[..] else {
        return Err(format!("{SECURITY_TXT}: expected exactly one Expires"));
    };
    let expires = parse_expires(expires)?;
    if expires <= now {
        return Err(format!("{SECURITY_TXT}: expired"));
    }
    if expires - now > 366 * DAY {
        return Err(format!("{SECURITY_TXT}: Expires is more than a year ahead"));
    }
    if renewal_window && expires - now < 30 * DAY {
        return Err(format!(
            "{SECURITY_TXT}: expires in less than 30 days, renew and republish"
        ));
    }
    if read(root, WELL_KNOWN_SECURITY_TXT)? != text.as_bytes() {
        return Err(format!(
            "{WELL_KNOWN_SECURITY_TXT} differs from {SECURITY_TXT}"
        ));
    }
    Ok(())
}
// The Pages upload includes hidden files for .well-known and dereferences links, so nothing
// else hidden and no symbolic link may ship. Every remaining file is returned, because the
// live check compares all of them.
fn artifact_files(root: &Path) -> Result<BTreeSet<String>> {
    let mut files = BTreeSet::new();
    collect_files(root, root, &mut files)?;
    for file in &files {
        media_type(file)?;
        let size = fs::metadata(root.join(file))
            .map_err(|e| format!("{file}: {e}"))?
            .len();
        if size > MAX_FILE_BYTES {
            return Err(format!("file exceeds 2 MiB in artifact: {file}"));
        }
        if file.ends_with(".html") && !HTML_DOCUMENTS.contains(&file.as_str()) {
            return Err(format!("unexpected HTML document in artifact: {file}"));
        }
    }
    for file in HTML_DOCUMENTS.iter().chain(&REQUIRED_FILES) {
        if !files.contains(*file) {
            return Err(format!("missing file in artifact: {file}"));
        }
    }
    Ok(files)
}
fn collect_files(root: &Path, dir: &Path, files: &mut BTreeSet<String>) -> Result<()> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        let path = entry.path();
        let relative = path
            .strip_prefix(root)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        let hidden = relative.split('/').any(|part| part.starts_with('.'));
        if hidden && relative != ".well-known" && relative != WELL_KNOWN_SECURITY_TXT {
            return Err(format!("unexpected hidden path in artifact: {relative}"));
        }
        if kind.is_symlink() {
            return Err(format!("unexpected symbolic link in artifact: {relative}"));
        }
        if kind.is_dir() {
            collect_files(root, &path, files)?;
        } else {
            files.insert(relative);
        }
    }
    Ok(())
}
/// Media type GitHub Pages sends. Unknown types and names that would need URL escaping fail
/// at build time, so no published file can drop out of the live comparison unnoticed.
fn media_type(file: &str) -> Result<&'static str> {
    if !file
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"-_./".contains(&b))
    {
        return Err(format!("unsupported file name in artifact: {file}"));
    }
    match file.rsplit_once('.').map(|(_, extension)| extension) {
        Some("html") => Ok("text/html"),
        Some("txt") => Ok("text/plain"),
        Some("xml") => Ok("application/xml"),
        Some("webp") => Ok("image/webp"),
        Some("png") => Ok("image/png"),
        Some("jpg") => Ok("image/jpeg"),
        Some("ico") => Ok("image/vnd.microsoft.icon"),
        Some("woff2") => Ok("font/woff2"),
        _ => Err(format!("unsupported file type in artifact: {file}")),
    }
}
/// Public route and expected status of an artifact file.
fn route(file: &str) -> (String, &'static str) {
    match file {
        "404.html" => ("/__enkilab_missing_page__/".into(), "404"),
        "index.html" => ("/".into(), "200"),
        _ => match file.strip_suffix("/index.html") {
            Some(directory) => (format!("/{directory}/"), "200"),
            None => (format!("/{file}"), "200"),
        },
    }
}
fn read(root: &Path, name: &str) -> Result<Vec<u8>> {
    fs::read(root.join(name)).map_err(|e| format!("{name}: {e}"))
}
fn html(root: &Path, name: &str) -> Result<String> {
    String::from_utf8(read(root, name)?).map_err(|e| format!("{name}: {e}"))
}
// Build-time Sharp fully decodes and hashes source assets. Here we separately
// enforce the generated HTML contract and check the RIFF envelope of dist assets.
fn webp_size(root: &Path, path: &str) -> Result<usize> {
    let bytes = read(root, path)?;
    if bytes.len() < 12 || bytes.get(..4) != Some(b"RIFF") || bytes.get(8..12) != Some(b"WEBP") {
        return Err(format!("invalid responsive WebP: {path}"));
    }
    let declared = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as u64 + 8;
    if declared != bytes.len() as u64 {
        return Err(format!("truncated or invalid responsive WebP: {path}"));
    }
    Ok(bytes.len())
}

fn responsive_images(root: &Path, html: &str) -> Result<BTreeSet<String>> {
    let doc = Html::parse_document(html);
    let mut assets = BTreeSet::new();
    let selector = Selector::parse("img.seal, img.project-shot").unwrap();
    for img in doc.select(&selector) {
        let attr = |name| {
            img.attr(name)
                .ok_or_else(|| format!("missing image {name}"))
        };
        if img.value().classes().any(|class| class == "project-shot")
            && img.attr("loading") != Some("lazy")
        {
            return Err("project preview must use lazy loading".into());
        }
        let source = attr("src")?;
        let path = source
            .strip_prefix('/')
            .ok_or("non-local responsive image")?;
        let stem = path
            .strip_suffix(".webp")
            .ok_or("non-WebP responsive image")?;
        if path != "enki.webp"
            && (!stem.starts_with("projects/")
                || !stem[9..]
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        {
            return Err(format!("unexpected responsive image path: {path}"));
        }
        let width = attr("width")?
            .parse::<u32>()
            .map_err(|_| "invalid image width")?;
        let height = attr("height")?
            .parse::<u32>()
            .map_err(|_| "invalid image height")?;
        if width == 0 || height == 0 || attr("sizes")?.trim().is_empty() {
            return Err(format!("invalid responsive dimensions or sizes: {path}"));
        }
        let original_size = webp_size(root, path)?;
        let candidates: &[u32] = if path == "enki.webp" {
            &[160, 320]
        } else {
            &[320, 640, 768]
        };
        let mut expected = Vec::new();
        for &w in candidates {
            let variant = format!("{stem}-{w}.webp");
            // Logo variants are mandatory. Other variants may be omitted by the
            // generator only when they would upscale or save no bytes.
            if path == "enki.webp" || root.join(&variant).exists() {
                if w >= width || webp_size(root, &variant)? >= original_size {
                    return Err(format!(
                        "invalid or oversized responsive variant: {variant}"
                    ));
                }
                expected.push(format!("/{variant} {w}w"));
                assets.insert(variant);
            }
        }
        expected.push(format!("{source} {width}w"));
        let actual: Vec<_> = attr("srcset")?.split(',').map(str::trim).collect();
        if actual != expected.iter().map(String::as_str).collect::<Vec<_>>() {
            return Err(format!("incorrect responsive srcset: {path}"));
        }
        assets.insert(path.to_owned());
    }
    if !assets.contains("enki-160.webp") || !assets.contains("enki-320.webp") {
        return Err("missing responsive emblem variants".into());
    }
    if webp_size(root, "favicon.webp")? > 4096 {
        return Err("favicon exceeds 4 KiB budget".into());
    }
    assets.insert("favicon.webp".to_owned());
    Ok(assets)
}

const FONTS: [&str; 2] = [
    "fonts/jost-latin-400.woff2",
    "fonts/poiret-one-latin-400.woff2",
];

// Validate the WOFF2 container envelope, not the full font glyph data.
fn font_asset(root: &Path, path: &str) -> Result<Vec<u8>> {
    let bytes = read(root, path)?;
    if bytes.len() < 48 || bytes.get(..4) != Some(b"wOF2") {
        return Err(format!("invalid WOFF2 header: {path}"));
    }
    let declared = u32::from_be_bytes(bytes[8..12].try_into().unwrap()) as u64;
    if declared != bytes.len() as u64 {
        return Err(format!("invalid WOFF2 length: {path}"));
    }
    Ok(bytes)
}

fn font_references(root: &Path, html: &str) -> Result<()> {
    let doc = Html::parse_document(html);
    let styles = doc
        .select(&Selector::parse("style").unwrap())
        .map(|style| style.text().collect::<String>())
        .collect::<String>();
    if styles.contains("data:font/") || styles.contains("data:application/font") {
        return Err("unexpected inline font data".into());
    }
    for path in FONTS {
        if !styles.contains(&format!("/{path}")) {
            return Err(format!("missing local font reference: {path}"));
        }
        font_asset(root, path)?;
    }
    Ok(())
}

fn validate(root: &Path) -> Result<()> {
    for file in HTML_DOCUMENTS {
        security_policy(&html(root, file)?).map_err(|e| format!("{file}: {e}"))?;
    }
    security_txt(root, now()?, false)?;
    artifact_files(root)?;
    for (_, file, lang) in PAGES {
        let page = html(root, file)?;
        catalogue(&page, lang).map_err(|e| format!("{file}: {e}"))?;
        responsive_images(root, &page).map_err(|e| format!("{file}: {e}"))?;
        font_references(root, &page).map_err(|e| format!("{file}: {e}"))?;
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
            &MAX_FILE_BYTES.to_string(),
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
    security_txt(root, now()?, true)?;
    for file in artifact_files(root)? {
        let (route, status) = route(&file);
        compare(
            base,
            &route,
            status,
            media_type(&file)?,
            &read(root, &file)?,
        )?;
    }
    Ok(())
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
    fn civil_dates_round_trip() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(civil_from_days(days_from_civil(2028, 2, 29)), (2028, 2, 29));
    }
    #[test]
    fn expires_accepts_only_valid_utc_timestamps() {
        assert_eq!(parse_expires("1970-01-02T00:00:01Z"), Ok(DAY + 1));
        for bad in [
            "2027-02-29T00:00:00Z",
            "2027-13-01T00:00:00Z",
            "2027-12-01T24:00:00Z",
            "2027-12-01 00:00:00Z",
            "2027-12-01T00:00:00+01:00",
            "2027-12-0aT00:00:00Z",
        ] {
            assert!(parse_expires(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn policy_must_come_first_and_alone() {
        let good = format!(
            "<head><meta http-equiv=Content-Security-Policy content=\"{CSP}\"><style></style></head>"
        );
        assert!(security_policy(&good).is_ok());
        let late = format!(
            "<head><style></style><meta http-equiv=Content-Security-Policy content=\"{CSP}\"></head>"
        );
        assert!(security_policy(&late).is_err());
        let manifest = good.replace("<style></style>", "<link rel=manifest href=/m.json>");
        assert!(security_policy(&manifest).is_err());
    }
    #[test]
    fn artifact_files_map_to_public_routes() {
        assert_eq!(route("index.html"), ("/".into(), "200"));
        assert_eq!(
            route("en/imprint/index.html"),
            ("/en/imprint/".into(), "200")
        );
        assert_eq!(
            route("404.html"),
            ("/__enkilab_missing_page__/".into(), "404")
        );
        assert_eq!(route("sitemap.xml"), ("/sitemap.xml".into(), "200"));
        for bad in ["data.json", "LICENSE", "a b.webp", "a?b.txt"] {
            assert!(media_type(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn fixture_requires_numeric_port() {
        assert!(run(&["fixture".into(), "dist".into(), "https://enkilab.eu".into()]).is_err());
    }
}
