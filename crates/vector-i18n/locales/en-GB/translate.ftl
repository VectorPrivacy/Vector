### Translating messages on this device, from a message's menu and in Settings.

## A message's menu

msg-translate = Translate
msg-translate-hide = Hide Translation

## The card under a translated message

translate-working = Translating…
# Above a translation. $language is the language it was written in, like "German".
translate-from = Translated from { $language }
# Above the offer to download what translating needs.
translate-on-device = Translated on this device
# The offer to download a language's models. $from is the message's language and $to the
# reader's, like "German" and "English".
translate-need = Translating { $from } into { $to } needs its language model. It's downloaded once and kept on this device, and the messages you translate never leave it.
translate-need-detect = Translating needs a small language detector, downloaded once and kept on this device.
# $size is like "37 MB".
translate-download = Download ({ $size })
# $language is like "German", $size like "37 MB", $percent from 0 to 100.
translate-downloading = Downloading { $language } ({ $size })… { $percent }%
# $percent is from 0 to 100.
translate-downloading-detect = Downloading the language detector… { $percent }%
# $language is like "English".
translate-same = Already in { $language }
translate-unknown = Couldn't tell which language this is
# $language is like "Klingon".
translate-unsupported = { $language } can't be translated on this device yet
# $error is why.
translate-failed = Couldn't translate: { $error }
translate-retry = Retry
translate-unsaved = Translation isn't available on this device
translate-mismatch = The download wasn't the file expected

## Settings > Appearance > Message Translation

settings-translate-intro = Messages are translated on this device: nothing you translate is sent anywhere. Each language is downloaded once.
settings-translate-into = Translate Messages Into
settings-translate-engine = Engine
# Firefox Translations is the name of Mozilla's translation models; keep it as it is.
settings-translate-engine-firefox = Firefox Translations
# Under the engine's name. $size is like "37 MB".
settings-translate-engine-firefox-detail = Fast and light, about { $size } a language. Made by Mozilla for Firefox.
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
