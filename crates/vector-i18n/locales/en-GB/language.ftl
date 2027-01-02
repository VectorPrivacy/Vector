### The language itself, as the Language setting lists it.

# Your language's name in your language, like "Español" or "Deutsch".
language-name = English (UK)

# Your language's name in English, like "Spanish" or "German", for someone looking for it in a
# list they can't read.
language-name-english = English (UK)

## Settings > Appearance > Language: every language, built in or to download

# Under English (UK) and English (US), which are part of Vector rather than downloads.
language-built-in = Built in
# Under a language: its name in English, how much of Vector it translates, and its download
# size. $name is the English name, like "Spanish"; $coverage is a whole percentage; $size is
# like "41 KB".
language-detail = { $name } · { $coverage }% · { $size }
# Under a language already downloaded. $name is its English name; $coverage a whole percentage.
language-detail-installed = { $name } · { $coverage }%
# The same, for a language whose name English writes the same way. $coverage is a whole
# percentage; $size is like "41 KB".
language-detail-unnamed = { $coverage }% · { $size }
# Under a downloaded language whose name English writes the same way. $coverage is a whole
# percentage.
language-detail-coverage = { $coverage }%
# While the list of languages to download is fetched.
language-checking = Looking for languages…
# The list couldn't be fetched. $error says why.
language-check-failed = Couldn’t load the language list: { $error }
language-retry = Try Again
# While a language downloads. $percent is a whole percentage.
language-downloading = Downloading… { $percent }%
# A download failed. $error says why.
language-download-failed = Couldn’t download it: { $error }
# Why a download failed, shown after "Couldn’t download it:".
language-download-refused = the server refused to send it
# Opens the guide to translating Vector.
language-help-translate = Help translate Vector
# The language list's server refused. $status is its HTTP status, such as 404.
language-index-status = The language list answered { $status }
language-index-invalid = The language list couldn’t be read
language-index-unsigned = The language list isn’t signed by Vector
language-pack-mismatch = The download didn’t match the language list
language-pack-unsaved = The language couldn’t be saved on this device
# The repository translates the language, but no download of it is listed yet.
language-not-listed = It isn’t ready to download yet

# Opens the list of languages beside the current one.
language-change = Change
# Placeholder of the language list's search field.
language-search = Search languages
# Nothing in the language list matched the search.
language-search-none = No language matches
# Under a language whose script no installed font covers (Linux). $package names what to
# install, like "fonts-noto-core".
language-fonts-missing = No installed font covers this script, so it may show as boxes. Install { $package } and restart Vector.

## The welcome screen, on first launch, when the system's language can be downloaded

# $name is the language's name in itself, like "Español".
language-offer = Vector is available in <b>{ $name }</b>. Switch?
language-offer-switch = Switch
language-offer-dismiss = No Thanks

## First launch, before the welcome screen, while the system's language downloads

# $name is the language's name in itself, like "Deutsch". A loading ring follows the line.
language-setup = Setting up Vector in <b>{ $name }</b>
# Shown in the new language once it's in use, for a moment before the welcome screen. $name is the language's name in itself.
language-setup-done = Vector is ready in <b>{ $name }</b>
