# Fonts

The text families are under the SIL Open Font License 1.1 (https://openfontlicense.org).

- **Rubik** (Copyright 2015 The Rubik Project Authors): static instances cut from the variable
  Rubik 2.300 (`Rubik.woff2`, `Rubik-Italic.woff2`) with fontTools, at the weights the UI uses,
  then given the Latin letters it lacks (Vietnamese, Azeri, Yoruba, Pinyin and others) by
  `scripts/rubik_extend.py`. Run it again after cutting new instances.
- **Inter** (Copyright 2016 The Inter Project Authors): the stylesheets name it for chrome text.
- **Vector Arabic**: Noto Naskh Arabic (Copyright 2019-2020 Google LLC), Regular and
  Bold, cut by `scripts/arabic_face.py`. Sets the Arabic-script lines Rubik lacks letters for (Urdu,
  Pashto, Sindhi, Sorani).
- **Vector Slot**: cut from Rubik-Regular with fontTools, holding only a blank em space (U+2003) and
  four-per-em space (U+2005) on Rubik's metrics, plus `m`, which the macOS text system requires. The
  composer shapes an emoji's slot in it, since Rubik lacks both spaces.
- **Vector Emoji** (`VectorEmoji.ttf`, art CC-BY 4.0): the newest emoji, which system fonts lag
  Unicode on, as a COLR version 0 colour font built from the Twemoji folder by
  `scripts/build-emoji-font.py`. Its Emoji 18 art is Vector's own, drawn to match Twemoji.
