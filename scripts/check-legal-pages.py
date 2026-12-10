"""Verify the Pages artifact without printing operator details."""

import os
from html.parser import HTMLParser
from pathlib import Path


class LegalPage(HTMLParser):
    def __init__(self):
        super().__init__()
        self.addresses = []
        self.mail_links = []
        self.in_address = False
        self.draft = False

    def handle_starttag(self, tag, attrs):
        href = dict(attrs).get("href") or ""
        if tag == "a" and href.startswith("mailto:"):
            self.mail_links.append(href)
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
mail_link = "mailto:" + required("LEGAL_EMAIL")
for route in ("impressum", "en/imprint", "datenschutz", "en/privacy"):
    page = LegalPage()
    page.feed((Path("dist") / route / "index.html").read_text(encoding="utf-8"))
    page.close()
    if mail_link not in page.mail_links:
        raise SystemExit(f"Contact email failed verification on /{route}/")
    if page.draft or ["".join(parts).split() for parts in page.addresses] != [expected]:
        raise SystemExit(f"Production operator details failed verification on /{route}/")
