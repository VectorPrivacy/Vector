# Noto Emoji stand-ins

Art for emoji Twemoji has none for yet, from
[googlefonts/noto-emoji](https://github.com/googlefonts/noto-emoji) (`2D/svg`, Apache 2.0, see LICENSE), renamed to Twemoji's file names and minified with `svgo`.

Emoji art is Twemoji's, then Noto's, then the system font's. `scripts/build-emoji.mjs` applies that:
it fetches what Twemoji lacks into this folder and drops a file once Twemoji ships it.
