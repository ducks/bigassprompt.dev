"""Assemble static pages with shared navigation and a single CLI demo."""
from pathlib import Path

site = Path("site")
layout = (site / "layout.html").read_text()
demo = (site / "pages/demo.html").read_text().strip()
titles = {
    "home": "Big Ass Prompt",
    "docs": "Documentation",
    "examples": "Examples",
    "get-started": "Get started",
    "spec": "Specification",
}

for name, title in titles.items():
    home = name == "home"
    route = "" if home else name + "/"
    output = Path("target/site") / route
    output.mkdir(exist_ok=True)
    values = {
        "title": title + " — BAP",
        "base": "./" if home else "../",
        "route": route,
        "content": (site / "pages" / f"{name}.html").read_text().strip(),
        "demo": demo,
        "footer_link": ('<a href="docs/">Documentation →</a>' if home
                        else '<a href="../">Back to home ↑</a>'),
    }
    html = layout
    for key, value in values.items():
        html = html.replace("{{" + key + "}}", value)
    if not home:
        link = f'href="../{route}"'
        html = html.replace(link, link + ' aria-current="page"')
    (output / "index.html").write_text(html)
