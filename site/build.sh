#!/bin/sh
set -eu
out=target/site
rm -rf "$out"
mkdir -p "$out/assets" "$out/fonts"
cp site/public/*.html site/public/controls.js "$out/"
cp site/public/assets/*.png site/public/assets/favicon.svg "$out/assets/"
cp site/public/fonts/*.ttf site/public/fonts/OFL.txt "$out/fonts/"
: > "$out/style.css"
for face in Rotundo-Fat Cartridge-Black; do
  font="site/local/$face.woff2"
  if test -f "$font"; then
    cp "$font" "$out/fonts/"
    echo "@font-face{font-family:${face%-*};font-weight:900;font-display:swap;src:url(fonts/$face.woff2) format('woff2')}" >> "$out/style.css"
    echo ":root{--${face%-*}:1}" >> "$out/style.css"
  fi
done
cat site/public/style.css >> "$out/style.css"
python3 site/render.py
