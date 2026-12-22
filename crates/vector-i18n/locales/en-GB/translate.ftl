### Translating messages on this device, from a message's menu and in Settings.

## A message's menu

msg-translate = Translate
msg-translate-hide = Hide Translation

## After someone's bio or status on their profile, when it's in another language

bio-translate = Translate
bio-translate-tip = Translate this bio on this device
status-translate-tip = Translate this status on this device

## Beside a message's text, after its translation was asked for

translate-working = Translating…
# Hovering a translated message's language tag. $language is what it was written in, like "German".
translate-from-tip = Translated from { $language }. Click to see the original.
# Hovering the tag while the original shows. $language is the reader's, like "English".
translate-back-tip = Show the { $language } translation
# Offers a language's download. $language is like "Spanish", $size like "37 MB".
translate-get = Get { $language } · { $size }
# Offers the small language detector's download. $size is like "1 MB".
translate-get-detect = Get the language detector · { $size }
translate-get-tip = Downloaded once and kept on this device. Messages you translate never leave it.
# $language is like "German", $size like "37 MB", $percent from 0 to 100.
translate-downloading = Downloading { $language } ({ $size })… { $percent }%
# $percent is from 0 to 100.
translate-downloading-detect = Downloading the language detector… { $percent }%
# $language is like "English".
translate-same = Already in { $language }
translate-unknown = Language not recognised
# $language is like "Klingon".
translate-unsupported = Can't translate { $language } yet
translate-no-translation = No translation found
# Hovering it. $language is what the message seemed to be in, like "Chinese".
translate-no-translation-tip = Read as { $language }, but the models couldn't make sense of it. It may be wordplay or a typo.
translate-failed-short = Couldn't translate
# $error is why.
translate-failed = Couldn't translate: { $error }
# A model's download failed. $error is why.
translate-download-failed = Couldn't download: { $error }
translate-retry = Retry
translate-unsaved = Translation isn't available on this device
# The model chosen can't run now: other apps are using the memory it needs.
translate-low-memory = Not enough free memory for Highest Quality right now
translate-mismatch = The download wasn't the file expected

## Settings > Appearance > Message Translation

settings-translate-intro = Messages are translated on this device: nothing you translate is sent anywhere. Each language is downloaded once.
settings-translate-into = Translate Messages Into
settings-translate-engine = Engine
settings-translate-engine-fast = Fast
# Under the engine's name. $size is like "37 MB".
settings-translate-engine-fast-detail = Light and quick, about { $size } a language. Good for fast and low-power translations.
settings-translate-recommended = Recommended
settings-translate-languages = Downloaded Languages
settings-translate-none = None yet. Translate a message, or add a language here.
# Under a downloaded language. $size is like "37 MB".
settings-translate-ready = Ready · { $size }
settings-translate-remove = Remove
settings-translate-add = Add a Language
# $language is like "German", $size like "37 MB".
settings-translate-add-detail = { $language } · { $size }
settings-translate-choose = Choose a Language
settings-translate-engine-high-quality = High Quality
# Under the engine's name. $size is like "1.3 GB".
settings-translate-engine-high-quality-detail = More accurate translations in 102 languages, but slower. One download of { $size }.
# Shown on Vector Web in place of the High Quality engine, which only the apps run.
settings-translate-hy-web = More accurate translations in 102 languages. Get Vector for Windows, macOS, Linux or Android to use it.
settings-translate-hy-slower = Works on this device, but slowly.
settings-translate-hy-too-slow = This device is too slow for it.
# $size is like "1.3 GB".
settings-translate-hy-get = Get · { $size }
# $percent is from 0 to 100.
settings-translate-hy-downloading = Downloading… { $percent }%
settings-translate-hy-measuring = Checking this device's speed…
# A larger, better model offered under High Quality on devices with the memory for it.
settings-translate-hy-best = Highest Quality
# Under Highest Quality. $size is like "3 GB".
settings-translate-hy-best-detail = Best accuracy for fully universal communication in 102 languages. One download of { $size }.
