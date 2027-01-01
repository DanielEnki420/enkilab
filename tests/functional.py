"""Exercise the built CLI and upstream delivery adapter against loopback only."""
import functools
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer

ROOT = Path(__file__).resolve().parents[1]


class Pages(SimpleHTTPRequestHandler):
    # Same media types as GitHub Pages, independent of the host's MIME database.
    extensions_map = {**SimpleHTTPRequestHandler.extensions_map, ".woff2": "font/woff2",
                      ".webp": "image/webp", ".png": "image/png", ".jpg": "image/jpeg",
                      ".ico": "image/vnd.microsoft.icon", ".xml": "application/xml",
                      ".txt": "text/plain"}
    soft_404 = False

    def send_error(self, code, message=None, explain=None):
        if code != 404:
            return super().send_error(code, message, explain)
        body = (Path(self.directory) / "404.html").read_bytes()
        self.send_response(200 if self.soft_404 else 404)
        self.send_header("Content-type", "text/html")
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


def check_every_file(tmp, binary, env, workers=4):
    """Every published file counts: each one altered on its own must fail the live check.

    The whole message is compared: it names only the route, because legal pages carry
    operator details. Each worker has its own copy and server, so alterations never mix.
    """
    dist = ROOT / "dist"
    names = sorted(path.relative_to(dist).as_posix() for path in dist.rglob("*") if path.is_file())

    def check(worker):
        served = tmp / f"site-{worker}"
        shutil.copytree(dist, served)
        with ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Pages, directory=served)) as site:
            threading.Thread(target=site.serve_forever, daemon=True).start()
            try:
                for name in names[worker::workers]:
                    route = ("/__enkilab_missing_page__/" if name == "404.html"
                             else "/" + name.removesuffix("index.html"))
                    target = served / name
                    content = target.read_bytes()
                    target.write_bytes(content + b"x")
                    failed = subprocess.run([binary, "fixture", dist, str(site.server_port)], env=env,
                                            timeout=30, capture_output=True, text=True)
                    expected = f"EnkiLab check failed: {route}: delivered bytes differ from checked artifact\n"
                    if failed.returncode != 1 or failed.stderr != expected:
                        raise RuntimeError(f"live check missed a changed {name}")
                    target.write_bytes(content)
            finally:
                site.shutdown()
        return len(names[worker::workers])

    with ThreadPoolExecutor(workers) as pool:
        checked = sum(pool.map(check, range(workers)))
    if not names or checked != len(names):
        raise RuntimeError(f"checked {checked} of {len(names)} files")


def run(tmp):
    served = tmp / "site"
    shutil.copytree(ROOT / "dist", served)
    portfile, log = tmp / "port", tmp / "pushes"
    env = {"PATH": os.environ["PATH"], "HOME": str(tmp), "CC_LOCK_DIR": str(tmp / "locks")}
    binary = ROOT / "target/debug/enkilab-check"
    with ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Pages, directory=served)) as site:
        threading.Thread(target=site.serve_forever, daemon=True).start()
        stub = subprocess.Popen([sys.executable, ROOT / "vendor/correctness-checks/tests/kuma-stub.py",
                                 portfile, log], env=env)
        try:
            deadline = time.monotonic() + 5
            while not (portfile.exists() and portfile.read_text().strip()):
                if time.monotonic() > deadline or stub.poll() is not None:
                    raise RuntimeError("Kuma fixture failed to start")
                time.sleep(0.02)

            def expect_push(args, token, expected, status):
                before = log.read_text().splitlines() if log.exists() else []
                result = subprocess.run([ROOT / "monitoring/report.sh", *args], env=env, timeout=65)
                pushes = log.read_text().splitlines()[len(before):]
                if result.returncode != expected or len(pushes) != 1 or pushes[0].split("\t")[:2] != [token, status]:
                    raise RuntimeError(f"{token}: unexpected exit {result.returncode} or push {pushes}")

            kuma_port = portfile.read_text().strip()

            def report(token, expected, status):
                expect_push(["fixture", ROOT / "dist", str(site.server_port), kuma_port, token, binary],
                            token, expected, status)

            for check_result, token, expected, state in (
                ("success", "fixture-notify-ok", 0, "up"),
                ("delivery-test", "fixture-delivery-test", 0, "up"),
                ("delivery-test", "fixture-delivery-test--okfalse", 3, "up"),
                ("failure", "fixture-notify-failed", 1, "down"),
                ("cancelled", "fixture-notify-cancelled", 1, "down"),
                ("skipped", "fixture-notify-skipped", 1, "down"),
                ("unknown", "fixture-notify-unknown", 1, "down"),
                ("failure", "fixture-notify--okfalse", 3, "down"),
            ):
                expect_push(["fixture-notify", check_result, kuma_port, token], token, expected, state)

            report("fixture-valid", 0, "up")
            report("fixture--okfalse", 3, "up")
            Pages.soft_404 = True
            report("fixture-soft404", 1, "down")
            Pages.soft_404 = False
            page = served / "en/index.html"
            original = page.read_text()
            # The SHA check must reject a stale artifact before any HTTPS probe.
            revision = re.search(r'<meta name="build-revision" content="([^"]+)"', original)
            if not revision:
                raise RuntimeError("English artifact is missing its build revision")
            other_revision = "0" * 40 if revision[1] != "0" * 40 else "1" * 40
            german_page = served / "index.html"
            original_german = german_page.read_text()
            german_page.write_text(re.sub(r'<meta name="build-revision" content="[^"]+"',
                                          f'<meta name="build-revision" content="{other_revision}"',
                                          original_german))
            stale = subprocess.run([binary, "production", served, other_revision],
                                   env=env, timeout=5, capture_output=True, text=True)
            if stale.returncode != 1 or "en/index.html: artifact revision differs" not in stale.stderr:
                raise RuntimeError("production verifier did not reject stale English artifact before fetching")
            german_page.write_text(original_german)
            page.write_text(original.replace("https://danielenki420.github.io/ferrum-nova/", "/"))
            if subprocess.run([binary, "dist", served], env=env, timeout=5).returncode != 1:
                raise RuntimeError("dist accepted a broken game link")
            page.write_text(original.replace("https://championship.enkilab.eu/", "/"))
            broken = subprocess.run([binary, "dist", served], env=env, timeout=5, capture_output=True, text=True)
            if broken.returncode != 1 or "missing article#ai-world-championship a[href=" not in broken.stderr:
                raise RuntimeError("dist accepted a broken rankings link")
            page.write_text(original.replace('aria-label="EnkiLab"', 'aria-label=""'))
            if subprocess.run([binary, "dist", served], env=env, timeout=5).returncode != 1:
                raise RuntimeError("dist accepted an unnamed wordmark")
            emblem = re.search(r'<img\b[^>]*\bclass="seal"[^>]*>', original)
            if not emblem:
                raise RuntimeError("could not find the crest emblem to mutate")
            for mutated, expected_error in (
                (original.replace(emblem[0], emblem[0] * 2, 1), "duplicate main .crest img"),
                (original.replace(emblem[0], "", 1), "missing main .crest img"),
                (original.replace("Verify the result, not the response.", "Wrong motto", 1),
                 "incorrect footer motto"),
            ):
                if mutated == original:
                    raise RuntimeError("design fixture failed to mutate the artifact")
                page.write_text(mutated)
                failed = subprocess.run([binary, "dist", served], env=env, timeout=5,
                                        capture_output=True, text=True)
                if failed.returncode != 1 or expected_error not in failed.stderr:
                    raise RuntimeError(f"design fixture did not fail as expected: {failed.stderr}")
            def expect_image_failure(expected_error):
                failed = subprocess.run([binary, "dist", served], env=env, timeout=5,
                                        capture_output=True, text=True)
                if failed.returncode != 1 or expected_error not in failed.stderr:
                    raise RuntimeError(f"image fixture did not fail as expected: {failed.stderr}")

            page.write_text(original)
            if "/enki-160.webp 160w" not in original:
                raise RuntimeError("responsive fixture missing expected srcset")
            page.write_text(original.replace("/enki-160.webp 160w", "/enki-160.webp 161w", 1))
            expect_image_failure("incorrect responsive srcset: enki.webp")
            page.write_text(original)
            variant = served / "enki-160.webp"
            data = variant.read_bytes()
            variant.unlink()
            expect_image_failure("enki-160.webp")
            variant.write_bytes(data[:-1])
            expect_image_failure("truncated or invalid responsive WebP: enki-160.webp")
            variant.write_bytes(data)
            # Even a valid build must fail if a live variant is missing.
            report("fixture-responsive-valid", 0, "up")
            variant.unlink()
            report("fixture-responsive-missing", 1, "down")
            variant.write_bytes(data)
            # Font checks must reject broken references and invalid containers.
            font = served / "fonts/jost-latin-400.woff2"
            font_data = font.read_bytes()
            page.write_text(original.replace("/fonts/jost-latin-400.woff2", "/fonts/unknown.woff2"))
            expect_image_failure("missing local font reference: fonts/jost-latin-400.woff2")
            page.write_text(original)
            font.unlink()
            expect_image_failure("fonts/jost-latin-400.woff2")
            font.write_bytes(font_data[:-1])
            expect_image_failure("invalid WOFF2 length: fonts/jost-latin-400.woff2")
            font.write_bytes(font_data)
            report("fixture-font-valid", 0, "up")
            font.unlink()
            report("fixture-font-missing", 1, "down")
            font.write_bytes(font_data)
            # Check new favicon and lazy-loading contracts, including live delivery.
            page.write_text(original.replace('href="/favicon.webp"', 'href="/enki.webp"', 1))
            expect_image_failure("missing head link[rel='icon'][href='/favicon.webp']")
            page.write_text(original)
            preview = re.search(r'<img\b[^>]*\bclass="project-shot"[^>]*>', original)
            if not preview or 'loading="lazy"' not in preview[0]:
                raise RuntimeError("could not find lazy project preview to mutate")
            page.write_text(original.replace(preview[0], preview[0].replace('loading="lazy"', 'loading="eager"'), 1))
            expect_image_failure("project preview must use lazy loading")
            page.write_text(original)
            icon = served / "favicon.webp"
            icon_data = icon.read_bytes()
            icon.unlink()
            expect_image_failure("favicon.webp")
            icon.write_bytes(icon_data[:-1])
            expect_image_failure("truncated or invalid responsive WebP: favicon.webp")
            icon.write_bytes(icon_data)
            variant = served / "projects/dwc-768.webp"
            if variant.is_file():
                marker = "/projects/dwc-768.webp 768w"
                if marker not in original:
                    raise RuntimeError("DWC 768px variant missing from HTML")
                page.write_text(original.replace(marker, "/projects/dwc-768.webp 769w", 1))
                expect_image_failure("incorrect responsive srcset: projects/dwc.webp")
                page.write_text(original)
            report("fixture-final-assets-valid", 0, "up")
            icon.unlink()
            report("fixture-favicon-missing", 1, "down")
            icon.write_bytes(icon_data)
            # Content Security Policy: exact, single, first, on every page; nothing it would block.
            csp = re.search(r'<meta http-equiv="Content-Security-Policy" content="[^"]*">', original)
            if not csp:
                raise RuntimeError("English artifact is missing its content security policy")
            head_end = original.index("</head>")
            for mutated, expected_error in (
                (original.replace(csp[0], "", 1),
                 "en/index.html: missing head meta[http-equiv='Content-Security-Policy']"),
                (original.replace(csp[0], csp[0] * 2, 1),
                 "en/index.html: duplicate head meta[http-equiv='Content-Security-Policy']"),
                (original.replace("form-action 'none'", "form-action *", 1).replace(
                    "form-action &#39;none&#39;", "form-action *", 1),
                 "en/index.html: incorrect content security policy"),
                (original[:head_end].replace(csp[0], "", 1) + csp[0] + original[head_end:],
                 "en/index.html: content security policy must precede styles and links"),
                (original.replace("</head>", '<link rel="manifest" href="/site.webmanifest"></head>', 1),
                 "en/index.html: unexpected manifest blocked by the policy"),
                (original.replace('src="/olivera-logo-white.png"', 'src="data:image/png;base64,AA=="', 1),
                 "en/index.html: unexpected data URI blocked by the policy"),
            ):
                if mutated == original:
                    raise RuntimeError(f"policy fixture failed to mutate the artifact: {expected_error}")
                page.write_text(mutated)
                expect_image_failure(expected_error)
            page.write_text(original)
            for other in ("404.html", "impressum/index.html", "en/privacy/index.html"):
                target = served / other
                content = target.read_text()
                stripped = re.sub(r'<meta http-equiv="Content-Security-Policy" content="[^"]*">', "", content, count=1)
                if stripped == content:
                    raise RuntimeError(f"{other} is missing its content security policy")
                target.write_text(stripped)
                expect_image_failure(f"{other}: missing head meta[http-equiv='Content-Security-Policy']")
                target.write_text(content)
            # The hero emblem loads eagerly with high priority.
            seal = emblem[0]
            for mutated, expected_error in (
                (original.replace(seal, seal.replace(' fetchpriority="high"', ""), 1),
                 "missing main .crest img.seal[fetchpriority='high']"),
                (original.replace(seal, seal.replace("<img", '<img loading="lazy"'), 1),
                 "emblem must not use lazy loading"),
            ):
                if mutated == original:
                    raise RuntimeError(f"emblem fixture failed to mutate the artifact: {expected_error}")
                page.write_text(mutated)
                expect_image_failure(expected_error)
            page.write_text(original)
            # security.txt: fields, expiry window with a fixed clock, and live delivery.
            security = served / "security.txt"
            security_text = security.read_text()
            expires = re.search(r"^Expires: (\S+)$", security_text, re.M)
            if not expires:
                raise RuntimeError("security.txt is missing Expires")
            expiry = int(datetime.fromisoformat(expires[1].replace("Z", "+00:00")).timestamp())
            day = 86400

            def check_at(now, *args):
                return subprocess.run([binary, *args], env={**env, "ENKILAB_CHECK_NOW": str(now)},
                                      timeout=10, capture_output=True, text=True)

            for now, expected_error in (
                (expiry, "security.txt: expired"),
                (expiry - 367 * day, "security.txt: Expires is more than a year ahead"),
            ):
                failed = check_at(now, "dist", served)
                if failed.returncode != 1 or expected_error not in failed.stderr:
                    raise RuntimeError(f"security.txt fixture did not fail as expected: {failed.stderr}")
            # 29 days left: the build still passes, the live check asks for renewal.
            if check_at(expiry - 29 * day, "dist", served).returncode != 0:
                raise RuntimeError("build check rejected security.txt inside the renewal window")
            failed = check_at(expiry - 29 * day, "fixture", served, str(site.server_port))
            if failed.returncode != 1 or "expires in less than 30 days" not in failed.stderr:
                raise RuntimeError(f"live check accepted security.txt inside the renewal window: {failed.stderr}")
            if check_at(expiry - 31 * day, "fixture", served, str(site.server_port)).returncode != 0:
                raise RuntimeError("live check rejected security.txt outside the renewal window")
            for mutated, expected_error in (
                (security_text.replace(expires[0], "Expires: 2027-02-29T00:00:00Z"),
                 "security.txt: invalid Expires"),
                (security_text.replace(expires[0], expires[0] + "\n" + expires[0]),
                 "security.txt: expected exactly one Expires"),
                (re.sub(r"^Contact: .*\n", "", security_text, flags=re.M), "security.txt: missing or non-HTTPS Contact"),
                (security_text.replace("Contact: https://", "Contact: http://", 1),
                 "security.txt: missing or non-HTTPS Contact"),
                (security_text.replace("Canonical: https://enkilab.eu/security.txt",
                                       "Canonical: https://enkilab.eu/.well-known/security.txt"),
                 "security.txt: incorrect Canonical"),
                (security_text.replace("Canonical: https://enkilab.eu/.well-known/security.txt\n", ""),
                 "security.txt: incorrect Canonical"),
            ):
                if mutated == security_text:
                    raise RuntimeError(f"security.txt fixture failed to mutate: {expected_error}")
                security.write_text(mutated)
                expect_image_failure(expected_error)
            security.write_text(security_text)
            report("fixture-security-valid", 0, "up")
            security.unlink()
            expect_image_failure("security.txt")
            report("fixture-security-missing", 1, "down")
            security.write_text(security_text)
            # RFC 9116 location: identical copy, served live, and the only hidden path allowed.
            well_known = served / ".well-known/security.txt"
            if well_known.read_text() != security_text:
                raise RuntimeError("artifact copies of security.txt differ")
            well_known.write_text(security_text + "# drift\n")
            expect_image_failure(".well-known/security.txt differs from security.txt")
            well_known.unlink()
            expect_image_failure(".well-known/security.txt")
            report("fixture-well-known-missing", 1, "down")
            well_known.write_text(security_text)
            report("fixture-well-known-valid", 0, "up")
            for stray in (".env", "projects/.DS_Store", ".well-known/other.txt", ".git/config"):
                target = served / stray
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text("x")
                expect_image_failure(f"unexpected hidden path in artifact: {stray.split('/config')[0]}")
                target.unlink()
                if stray == ".git/config":
                    target.parent.rmdir()
            link = served / "projects/linked.webp"
            link.symlink_to(served / "projects/dwc.webp")
            expect_image_failure("unexpected symbolic link in artifact: projects/linked.webp")
            link.unlink()
            # Files whose type or name the live check could not compare must not ship.
            for stray, expected_error in (
                ("projects/data.json", "unsupported file type in artifact: projects/data.json"),
                ("projects/a b.webp", "unsupported file name in artifact: projects/a b.webp"),
            ):
                target = served / stray
                target.write_text("x")
                expect_image_failure(expected_error)
                target.unlink()
            for name in ("robots.txt", "sitemap.xml", "olivera-logo-white.png", "licenses/Jost-OFL.txt"):
                target = served / name
                content = target.read_bytes()
                target.unlink()
                expect_image_failure(f"missing file in artifact: {name}")
                target.write_bytes(content)
            extra = served / "projects/index.html"
            shutil.copyfile(served / "impressum/index.html", extra)
            expect_image_failure("unexpected HTML document in artifact: projects/index.html")
            extra.unlink()
            large = served / "projects/large.webp"
            large.write_bytes(b"x" * (2 * 1024 * 1024 + 1))
            expect_image_failure("file exceeds 2 MiB in artifact: projects/large.webp")
            large.unlink()
            check_every_file(tmp, binary, env)
            imprint = served / "impressum/index.html"
            imprint_text = imprint.read_bytes()
            imprint.write_bytes(imprint_text + b"x")
            report("fixture-imprint-changed", 1, "down")
            imprint.write_bytes(imprint_text)
            report("fixture-all-files-valid", 0, "up")
            page.write_text(original.replace('href="/en/"', 'href="/"'))
            report("fixture-language", 1, "down")
            result = subprocess.run([binary, "dist", served], env=env, timeout=5)
            if result.returncode != 1:
                raise RuntimeError("dist accepted broken English navigation")
        finally:
            stub.terminate()
            stub.wait(timeout=5)
            site.shutdown()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        run(Path(directory))
    print("Functional and delivery fixtures passed")
