# Landing page

Run these commands at the repository root with Python 3 and Make.

- `make site-build` recreates target/site from site/layout.html, site/pages, site/public and optional local fonts.
- `make site-serve` builds and serves http://127.0.0.1:8471/ until interrupted.
- `make setup site-check` also requires stable Rust. It verifies local references
  and builds the sample in a temporary directory to compare the displayed
  terminal message and generated document with the CLI.

The static output needs no runtime. For the production typography, put licensed
Rotundo-Fat.woff2 and Cartridge-Black.woff2 in site/local/ before building.
Otherwise the site uses heavy system type. Keep these commercial fonts out
of Git. IBM Plex Mono ships under the included OFL notice.

The Pages workflow builds on main when site files change. Its github-pages
environment supplies the two web fonts as base64 values in BAP_ROTUNDO and
BAP_CARTRIDGE. The published CSS serves the fonts to browsers. Only install
fonts licensed for public web use. Configure bigassprompt.dev in Pages settings.
The custom 404 uses absolute paths for nested errors on that domain.

For visual review, compare 320, 390, 768, 1024, 1440 and 1536 pixel widths
in both color schemes. Check keyboard focus, clipboard denial, disabled
scripting and the footer's system-theme reset. Keep screenshots outside
target/site. The printed token count is illustrative.
