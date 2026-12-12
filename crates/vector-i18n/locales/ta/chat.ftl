### ta: machine-drafted, awaiting review by native speakers.

day-today = இன்று
day-yesterday = நேற்று

## Typing

typing-dm = தட்டச்சு செய்கிறார்...

typing-group = { $count ->
    [1] { $first } தட்டச்சு செய்கிறார்...
    [2] { $first }, { $second } தட்டச்சு செய்கிறார்கள்...
    [3] { $first }, { $second }, { $third } தட்டச்சு செய்கிறார்கள்...
   *[other] பலர் தட்டச்சு செய்கிறார்கள்...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> தட்டச்சு செய்கிறார்
    [2] <b>{ $first }</b>, <b>{ $second }</b> தட்டச்சு செய்கிறார்கள்
    [3] <b>{ $first }</b>, <b>{ $second }</b>, <b>{ $third }</b> தட்டச்சு செய்கிறார்கள்
   *[other] பலர் தட்டச்சு செய்கிறார்கள்
}

## Collapsed messages

hidden-blocked = பிளாக் செய்தவரின் செய்தி
hidden-unauthorized = அனுமதியற்ற அனுப்புநர்
hidden-no-send = அனுப்ப அனுமதியில்லாத இடத்தில் பதிவிடப்பட்டது
hidden-timed-out = டைம்அவுட்டில் இருந்தபோது அனுப்பப்பட்டது
hidden-blocked-run = { $count ->
    [one] { $count } பிளாக் செய்தவரின் செய்தி
   *[other] { $count } பிளாக் செய்தவரின் செய்திகள்
}
hidden-hide = { $what } · மறை

## Membership events

system-left = <b>{ $name }</b> வெளியேறினார்
system-joined = <b>{ $name }</b> சேர்ந்தார்
system-joined-via = <b>{ $name }</b> { $link } வழியாகச் சேர்ந்தார்
system-removed = <b>{ $name }</b> நீக்கப்பட்டார்
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> வால்பேப்பரை மாற்றினார்
   *[other] <b>{ $name }</b> வால்பேப்பரை { $count } முறை மாற்றினார்
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> வால்பேப்பரை நீக்கினார்
   *[other] <b>{ $name }</b> வால்பேப்பரை { $count } முறை நீக்கினார்
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> பின்களை மாற்றினார்
   *[other] <b>{ $name }</b> பின்களை { $count } முறை மாற்றினார்
}
system-timer-set = <b>{ $name }</b> தானே அழியும் டைமரை { $duration } ஆக அமைத்தார்
system-timer-off = <b>{ $name }</b> தானே அழியும் டைமரை அணைத்தார்
system-via-tip = { $name } உருவாக்கிய அழைப்பு இணைப்பு

## Composer locks

compose-lock-blocked = செய்திகளை அனுப்ப பிளாக்கை நீக்குங்கள்
compose-lock-dissolved = இந்தச் சமூகம் கலைக்கப்பட்டது.
compose-lock-no-permission = இந்தச் சேனலில் செய்திகளை அனுப்ப உங்களுக்கு அனுமதி இல்லை
compose-lock-key-pending = இங்கு பதிவிடுவதற்கான உங்கள் விசை வந்துகொண்டிருக்கிறது
compose-lock-timed-out = { $until } வரை நீங்கள் டைம்அவுட்டில் உள்ளீர்கள்

## Timeline end

chat-end-blocked = பிளாக் செய்யப்பட்டது: அவர்களிடமிருந்து புதிய செய்திகளைப் பெற மாட்டீர்கள்
chat-end-dissolved = உரிமையாளர் இந்தச் சமூகத்தைக் கலைத்துவிட்டார்.
chat-end-dissolved-named = உரிமையாளர் { $name } சமூகத்தைக் கலைத்துவிட்டார்.

## Wallpaper

wallpaper-remove-title = வால்பேப்பரை நீக்கவா?
wallpaper-remove-text = இது வால்பேப்பரை நீக்கி இயல்புநிலைத் தீமுக்குத் திரும்பும். இந்த மாற்றம் உங்கள் தொடர்புடனும் பிற சாதனங்களுடனும் ஒத்திசைக்கப்படும்.
wallpaper-uploading = பதிவேற்றுகிறது…
wallpaper-uploading-percent = பதிவேற்றுகிறது… { $percent }%

## Blocking

block-user-title = பயனரை பிளாக் செய்
block-user-text = இந்தப் பயனரை பிளாக் செய்ய விரும்புகிறீர்களா? அவர்களிடமிருந்து இனி நேரடி செய்திகள் வராது.

## Notification failures

chat-notify-failed = அறிவிப்பு அமைப்புகள்
chat-mute-failed = ஒலியடக்கு

## Unread jump

unread-jump-syncing = ஒத்திசைக்கிறது…
unread-jump-syncing-percent = ஒத்திசைக்கிறது… { $percent }%
unread-jump-unreachable = முதல் படிக்காத செய்தியை அடைய முடியவில்லை.

## Custom emoji

emoji-unavailable-title = எமோஜி கிடைக்கவில்லை
emoji-unavailable-text = இந்த எமோஜியை ஏற்ற முடியவில்லை (ஹோஸ்ட் ஆஃப்லைனில் இருக்கலாம், அல்லது கோப்பு நீக்கப்பட்டிருக்கலாம்).
emoji-unavailable-why = இந்த எமோஜியை ஏற்ற முடியவில்லை ({ $why }).

## Block toasts

block-user-done = பயனர் பிளாக் செய்யப்பட்டார்
unblock-user-done = பயனரின் பிளாக் நீக்கப்பட்டது
unblock-user-title = பயனரின் பிளாக்கை நீக்கு
unblock-user-text = { $name } பயனரின் பிளாக்கை நீக்க விரும்புகிறீர்களா?
request-accept-failed = ஏற்க முடியவில்லை
wallpaper-remove-failed = வால்பேப்பர் நீக்கப்படவில்லை
wallpaper-processing = படத்தைச் செயலாக்குகிறது...
wallpaper-bad-image = அந்தப் படத்தைப் பயன்படுத்த முடியவில்லை
wallpaper-edit-mode = திருத்தும் முறை இயக்கப்பட்டுள்ளது.
wallpaper-static-title = நிலையான வால்பேப்பர்கள் மட்டும்
wallpaper-static-text = Vector வால்பேப்பர்கள் அசையாது. உங்கள் படத்தின் முதல் பிரேமை எடுத்துப் பயன்படுத்தியுள்ளோம்.
wallpaper-hidden-title = பின்னணி வால்பேப்பர்
wallpaper-hidden-text = உங்கள் வால்பேப்பர் அமைக்கப்பட்டுள்ளது. அதைக் காண <b>அமைப்புகள் → காட்சி → பின்னணி வால்பேப்பர்</b> என்பதை இயக்குங்கள்.
wallpaper-not-sent = வால்பேப்பர் அனுப்பப்படவில்லை

## Header

chat-notes = குறிப்புகள்
chat-notes-subtitle = உங்களுக்கே குறியாக்கிய குறிப்புகள்
chat-call = அழை
chat-options = அரட்டை விருப்பங்கள்
chat-menu-self-destruct = தானே அழியும் டைமர்
chat-menu-auto-translate = தானியங்கி மொழிபெயர்ப்பு
chat-menu-edit-channel = சேனலைத் திருத்து
chat-menu-wallpaper-change = வால்பேப்பரை மாற்று
chat-menu-wallpaper-remove = வால்பேப்பரை நீக்கு

## Self-destruct

self-destruct-permanent = நிரந்தரம்
self-destruct-channel = சேனல் டைமர் ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } ஆண்டு
   *[other] { $count } ஆண்டுகள்
}
self-destruct-weeks = { $count ->
    [one] { $count } வாரம்
   *[other] { $count } வாரங்கள்
}
self-destruct-days = { $count ->
    [one] { $count } நாள்
   *[other] { $count } நாட்கள்
}
self-destruct-hours = { $count ->
    [one] { $count } மணிநேரம்
   *[other] { $count } மணிநேரங்கள்
}
self-destruct-minutes = { $count ->
    [one] { $count } நிமிடம்
   *[other] { $count } நிமிடங்கள்
}
self-destruct-seconds = { $count ->
    [one] { $count } வினாடி
   *[other] { $count } வினாடிகள்
}

## Timeline

chat-timeline = செய்திகள்
day-divider = <b>{ $day }</b>, { $time }
history-loading = பழைய செய்திகளை ஏற்றுகிறது…
history-failed = பழைய செய்திகளை ஏற்ற முடியவில்லை
history-retry = மீண்டும் முயல்
chat-unread-divider = புதியவை
chat-start-channel-title = #{ $name } சேனலுக்கு வரவேற்கிறோம்
chat-start-channel = இது சேனலின் தொடக்கம்.
chat-start-channel-alone = இது சேனலின் மிக ஆரம்பம், வணக்கம் சொல்லுங்கள்! 👋
chat-start-limited = இது உங்கள் வரலாற்றின் தொடக்கம்.
chat-start-notes = இது உங்கள் குறிப்புகளின் தொடக்கம்.
chat-start-dm = இது உங்கள் உரையாடலின் தொடக்கம்.
unread-jump-lots = படிக்காத வரலாறு நிறைய உள்ளது: தொடர்ந்து ஏற்றவா?
unread-jump-count = { NUMBER($count) }+ புதிய செய்திகள்

## Request

request-title = செய்தி கோரிக்கை
request-load-pictures = மீடியா, சுயவிவரத்தை ஏற்ற ஏற்றுக்கொள்ளுங்கள்
request-load = மீடியாவை ஏற்ற ஏற்றுக்கொள்ளுங்கள்
request-block = பிளாக்
request-accept = ஏற்றுக்கொள்
emoji-why-cancelled = ரத்துசெய்யப்பட்டது
emoji-why-not-found = கிடைக்கவில்லை
emoji-why-invalid = தவறான படம்
emoji-why-too-large = படம் மிகப் பெரியது
emoji-why-no-cache = கேஷ் அடைவு இல்லை
emoji-why-bad-url = தவறான எமோஜி URL
emoji-why-integrity = படம் ஒருமைப்பாட்டுச் சரிபார்ப்பில் தோல்வியடைந்தது
wallpaper-blur = மங்கல்
wallpaper-brightness = பிரகாசம்

## Reactions

react-by-1 = { $a } எதிர்வினையாற்றினார்
react-by-2 = { $a }, { $b } எதிர்வினையாற்றினர்
react-by-3 = { $a }, { $b }, { $c } எதிர்வினையாற்றினர்
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } மற்றும் மேலும் { $count } பேர் எதிர்வினையாற்றினர்
   *[other] { $a }, { $b }, { $c } மற்றும் மேலும் { $count } பேர் எதிர்வினையாற்றினர்
}
react-details = விவரங்களுக்கு வலது கிளிக் செய்யுங்கள்

## Jump

jump-present = சமீபத்தியதற்குச் செல்
jump-new = { $count ->
    [one] { $count } புதிய செய்தி
   *[other] { $count } புதிய செய்திகள்
}
jump-new-many = 99+ புதிய செய்திகள்
share-choose-chat = அனுப்ப ஓர் அரட்டையைத் தேர்ந்தெடுங்கள்
