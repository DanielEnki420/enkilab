"""Exercise the built CLI and upstream delivery adapter against loopback only."""
import functools
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer

ROOT = Path(__file__).resolve().parents[1]


class Pages(SimpleHTTPRequestHandler):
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

            def report(token, expected, status):
                before = log.read_text().splitlines() if log.exists() else []
                result = subprocess.run([ROOT / "monitoring/report.sh", "fixture", ROOT / "dist",
                                         str(site.server_port), portfile.read_text().strip(), token, binary],
                                        env=env, timeout=65)
                pushes = log.read_text().splitlines()[len(before):]
                if result.returncode != expected or len(pushes) != 1 or pushes[0].split("\t")[:2] != [token, status]:
                    raise RuntimeError(f"{token}: unexpected exit {result.returncode} or push {pushes}")

            report("fixture-valid", 0, "up")
            report("fixture--okfalse", 3, "up")
            Pages.soft_404 = True
            report("fixture-soft404", 1, "down")
            Pages.soft_404 = False
            page = served / "en/index.html"
            page.write_text(page.read_text().replace('href="/en/"', 'href="/"'))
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
