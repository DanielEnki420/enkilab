"""Verify the Pages artifact without printing operator details."""

import os
from html.parser import HTMLParser
from pathlib import Path


class LegalPage(HTMLParser):
    def __init__(self):
        super().__init__()
        self.addresses = []
        self.in_address = False
        self.draft = False

    def handle_starttag(self, tag, attrs):
        if tag == "address":
            self.addresses.append([])
            self.in_address = True
        if tag == "br" and self.in_address:
            self.addresses[-1].append(" ")
        classes = dict(attrs).get("class") or ""
        if "legal-draft" in classes.split():
            self.draft = True

    def handle_endtag(self, tag):
        if tag == "address":
            self.in_address = False

    def handle_data(self, data):
        if self.in_address:
            self.addresses[-1].append(data)


def required(key):
    value = os.environ.get(key, "").strip()
    if not value:
        raise SystemExit(f"Missing production setting {key}")
    return value


expected = (required("LEGAL_NAME") + " " + required("LEGAL_ADDRESS")).split()
for route in ("impressum", "en/imprint", "datenschutz", "en/privacy"):
    page = LegalPage()
    page.feed((Path("dist") / route / "index.html").read_text(encoding="utf-8"))
    page.close()
    if page.draft or ["".join(parts).split() for parts in page.addresses] != [expected]:
        raise SystemExit(f"Production operator details failed verification on /{route}/")
