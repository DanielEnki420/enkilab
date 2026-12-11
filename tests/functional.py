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
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer

ROOT = Path(__file__).resolve().parents[1]


class Pages(SimpleHTTPRequestHandler):
    extensions_map = {**SimpleHTTPRequestHandler.extensions_map, ".woff2": "font/woff2"}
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
