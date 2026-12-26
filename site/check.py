"""Check local links and compare the published sample with the real CLI."""
from html.parser import HTMLParser
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory
import re


class Page(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids = set()
        self.links = []
        self.snippets = {}
        self.current = None

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if "id" in attrs:
            key = attrs["id"]
            assert key not in self.ids, key
            self.ids.add(key)
            if tag == "code":
                self.current = key
                self.snippets[key] = ""
        for key in ["href", "src"]:
            if key in attrs:
                self.links.append(attrs[key])
        if tag == "img":
            assert attrs["alt"] and attrs["width"] and attrs["height"]

    def handle_data(self, data):
        if self.current:
            self.snippets[self.current] += data

    def handle_endtag(self, tag):
        if tag == "code":
            self.current = None


root = Path("target/site")
pages = {}
for filename in root.rglob("*.html"):
    page = Page()
    page.feed(filename.read_text())
    pages[filename.relative_to(root).as_posix()] = page
    for link in page.links:
        assert "#" not in link, (filename, link)
        if not link.startswith("https://"):
            base = root if link.startswith("/") else filename.parent
            target = base / link.lstrip("/")
            if target.is_dir():
                target /= "index.html"
            assert target.is_file(), (filename, link)

page = pages["examples/index.html"]
assert pages["index.html"].snippets["manifest"] == page.snippets["manifest"]
for path in re.findall(r"url\(([^)]+)\)", (root / "style.css").read_text()):
    assert (root / path).is_file(), path
assert (root / "assets/share.png").is_file()
assert (root / "fonts/OFL.txt").is_file()
with TemporaryDirectory() as tmp:
    directory = Path(tmp)
    skill = directory / "skills/foundation/SKILL.md"
    skill.parent.mkdir(parents=True)
    skill.write_text(page.snippets["skill"])
    (directory / "bap.toml").write_text(page.snippets["manifest"])
    result = run([Path("target/debug/bap").resolve(), "build"], cwd=tmp,
                 check=True, capture_output=True)
    assert (directory / "BIGASSPROMPT.md").read_bytes() == page.snippets["artifact"].encode()
    assert result.stderr.decode().strip() in " ".join(
        (root / "index.html").read_text().replace("</strong>", "").split())
print("Site links, assets and CLI example passed")
