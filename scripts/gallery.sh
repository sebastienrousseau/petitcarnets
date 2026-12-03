#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# petitcarnets.com's component gallery: runs each real example from this
# checkout under VHS, keeps the recording's last frame, and writes it as
# site/assets/gallery/<example>.webp, and the demo's poster frame as
# site/assets/demo-poster.webp. `make gallery` runs it after `make demo`;
# it needs vhs and ffmpeg, as `make demo` does, plus ImageMagick, cwebp
# and Chrome (CHROME= to point at it) for the social card. VHS's Screenshot command can catch
# a frame from before a program first draws, so the last frame of a
# recording is used instead.
set -euo pipefail
cd "$(dirname "$0")/.."

out=site/assets/gallery
work=target/gallery
mkdir -p "$out" "$work"
cargo build -q --examples

# example|terminal width|keys before the frame is kept (VHS commands, ;
# between them). The examples whose view spans the terminal get a
# narrower one, so the picture is not a thin strip.
shots=(
  "list-default|960|Sleep 1200ms;Down;Sleep 200ms;Down;Sleep 800ms"
  "table|960|Sleep 1000ms;Down;Sleep 200ms;Down;Sleep 800ms"
  "progress-animated|640|Sleep 2600ms"
  "spinners|960|Sleep 900ms;Right;Sleep 300ms;Right;Sleep 1200ms"
  "textinputs|960|Sleep 800ms;Type \"Ada Lovelace\";Tab;Type \"ada@example.com\";Tab;Type \"secret\";Sleep 800ms"
  "package-manager|640|Sleep 2000ms"
)

for shot in "${shots[@]}"; do
  name="${shot%%|*}"
  rest="${shot#*|}"
  width="${rest%%|*}"
  keys="${rest#*|}"
  tape="$work/$name.tape"
  {
    echo "Output \"$work/$name.mp4\""
    echo 'Set Shell "bash"'
    echo 'Set FontSize 16'
    echo "Set Width $width"
    echo 'Set Height 480'
    echo 'Set Padding 20'
    echo 'Set TypingSpeed 20ms'
    echo 'Set Theme "Catppuccin Mocha"'
    echo 'Hide'
    echo "Type \"export PS1='\$ ' PACKAGE_DELAY_MS=400 && clear\""
    echo 'Enter'
    echo "Type \"target/debug/examples/$name\""
    echo 'Enter'
    echo 'Show'
    tr ';' '\n' <<<"$keys"
  } >"$tape"
  vhs "$tape" >/dev/null
  ffmpeg -loglevel error -y -sseof -0.2 -i "$work/$name.mp4" -frames:v 1 \
    "$work/$name.png"
  # Down to what the program drew, with a margin of terminal round it,
  # then onto a 16:10 canvas so every card's picture has one shape.
  magick "$work/$name.png" -fuzz 2% -trim +repage -bordercolor '#1e1e2e' \
    -border 28 -gravity center -background '#1e1e2e' \
    -extent '%[fx:max(w,ceil(h*1.6))]x%[fx:max(h,ceil(w/1.6))]' "$work/$name.trim.png"
  cwebp -quiet -q 82 "$work/$name.trim.png" -o "$out/$name.webp"
  echo "gallery: $out/$name.webp"
done

# The hero's poster: the demo once the pipeline is done, the frame the
# page shows before the video plays (and instead of it, with reduced
# motion).
ffmpeg -loglevel error -y -ss 5.6 -i site/assets/demo.mp4 -frames:v 1 "$work/poster.png"
cwebp -quiet -q 85 "$work/poster.png" -o site/assets/demo-poster.webp
cwebp -quiet -q 82 -resize 600 0 "$work/poster.png" -o site/assets/demo-poster-600.webp
echo "gallery: site/assets/demo-poster.webp, demo-poster-600.webp"

# The social card (og.png, 1200x630) and the touch icon, rendered by
# headless Chrome from site/card/og.html and the favicon.
chrome="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
"$chrome" --headless --disable-gpu --hide-scrollbars --force-device-scale-factor=1 \
  --window-size=1200,630 --screenshot="$PWD/site/assets/og.png" \
  "file://$PWD/site/card/og.html" 2>/dev/null
magick -background none -density 600 site/assets/favicon.svg -resize 140x140 \
  -gravity center -background '#0d0e18' -extent 180x180 site/assets/apple-touch-icon.png
echo "gallery: site/assets/og.png, site/assets/apple-touch-icon.png"
