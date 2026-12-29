### The message composer.

composer-placeholder = Enter message...
# <b> marks the name of who is being replied to.
composer-replying-to = Replying to <b>{ $name }</b>
# Over the message box while a sent message is being changed. $when is when it was sent.
composer-editing = Editing message · <b>{ $when }</b>
composer-emoji = Emoji
composer-send = Send
composer-record-voice = Record a voice message
composer-attach = Attach
# An attachment waiting in the composer: opens it to rename or mark as a spoiler.
composer-staged-edit = Edit { $name }
# Takes an attachment out of the message being written.
composer-staged-remove = Remove { $name }

## The attach menu

composer-attach-file = File
composer-attach-folder = Folder
composer-attach-folder-failed = That folder couldn’t be read
composer-attach-commands = Commands
composer-attach-miniapps = Mini Apps

## Voice messages and dictation

composer-no-words = No words heard in that recording
composer-transcribe-failed = Couldn't turn that into text

## /translate, which puts a translation in the composer

# $languages is the pair, like "English → Japanese", and $size like "37 MB".
composer-translate-fetching = Downloading { $languages } ({ $size }), then translating…
composer-translate-busy = Another language is still downloading. Try again when it's done.
# The bar over the message box while /translate is being written. $language is a language's name.
composer-translating-into = Translating into { $language }
composer-translating-hint = Enter to translate, then edit
# The same while a game controller is in use. $button is the button that enters, such as View.
composer-translating-hint-pad = { $button } to translate, then edit
composer-translating-cancel = Stop translating
composer-recording = Recording...
composer-recording-error = Recording Error
composer-processing = Processing...
composer-voice-failed = Voice Message Failed
composer-slide-cancel = Slide to cancel
composer-hold-record = Hold to record
composer-dictate = Turn into text

## The bar that floats over selected text

# Opens the text style editor out of the Cut / Copy / Paste bar on a phone. Keep it to one short word.
composer-fmt-style = Style
composer-fmt-bold = Bold
composer-fmt-italic = Italic
composer-fmt-underline = Underline
composer-fmt-strike = Strikethrough
composer-fmt-code = Code
composer-fmt-spoiler = Spoiler
composer-fmt-quote = Quote
composer-fmt-color = Text colour
composer-fmt-rainbow = Rainbow
composer-fmt-gradient = Gradient
composer-fmt-custom = Custom
composer-fmt-clear = Remove colour
composer-fmt-back = Back
composer-fmt-wheel = Wheel
composer-fmt-sliders = Sliders
composer-fmt-brightness = Brightness
# A short line shown in the chosen colour, so it can be judged.
composer-fmt-sample = Sample text
# Tooltip on a colour code such as #66ffe6, which can be clicked and edited.
composer-fmt-hex = Type or paste a HEX code
composer-fmt-swap = Swap the two ends
composer-fmt-from = Gradient start
composer-fmt-to = Gradient end

## The text box's right-click menu

composer-spell-no-guesses = No Guesses Found
composer-spell-ignore = Ignore Spelling
composer-spell-learn = Learn Spelling
composer-cut = Cut
composer-copy = Copy
composer-paste = Paste
composer-select-all = Select All

## Suggestions while typing @ or #

mention-channels = Channels
mention-members = Members
mention-time = Time
mention-role = Role
mention-time-hint = A time everyone sees in their own zone
# Beside @here: it only pings the people who are online as the message arrives.
mention-here-hint = Only those online now
mention-voice = Voice
mention-text = Text

## Typing /color, /gradient or /rainbow

# $word is the command's name as typed, "color" or "colour". Write the sentence your
# language needs; the example command stays as it is.
composer-color-needs-two = needs two { $word }s, like /gradient pink #60a5fa text
# $word is the command's name as typed, "color" or "colour".
composer-color-needs-one = needs a { $word }, like /{ $word } pink text
# $word is the effect's name as typed, like "rainbow" or "colour".
composer-color-needs-text = needs some text to { $word }
