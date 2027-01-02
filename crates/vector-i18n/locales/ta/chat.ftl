### ta: machine-drafted, awaiting review by native speakers.

day-today = இன்று
day-yesterday = நேற்று

## Typing

typing-dm = டைப் செய்கிறார்...

typing-group = { $count ->
    [1] { $first } டைப் செய்கிறார்...
    [2] { $first }, { $second } டைப் செய்கிறார்கள்...
    [3] { $first }, { $second }, { $third } டைப் செய்கிறார்கள்...
   *[other] பலர் டைப் செய்கிறார்கள்...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> டைப் செய்கிறார்
    [2] <b>{ $first }</b>, <b>{ $second }</b> டைப் செய்கிறார்கள்
    [3] <b>{ $first }</b>, <b>{ $second }</b>, <b>{ $third }</b> டைப் செய்கிறார்கள்
   *[other] { $count } பேர் டைப் செய்கிறார்கள்
}
doing-recording = <b>{ $name }</b> வாய்ஸ் மெசேஜ் ரெக்கார்ட் செய்கிறார்
doing-recording-short = <b>{ $name }</b> ரெக்கார்ட் செய்கிறார்
doing-sending-file = <b>{ $name }</b> கோப்பு அனுப்புகிறார்
doing-sending-image = <b>{ $name }</b> படம் அனுப்புகிறார்
doing-sending-video = <b>{ $name }</b> வீடியோ அனுப்புகிறார்
doing-sending-audio = <b>{ $name }</b> ஆடியோ கோப்பு அனுப்புகிறார்
doing-sending-voice = <b>{ $name }</b> வாய்ஸ் மெசேஜ் அனுப்புகிறார்
doing-and-others = { $said }, { $count ->
    [one] மேலும் { $count } பேர் டைப் செய்கிறார்
   *[other] மேலும் { $count } பேர் டைப் செய்கிறார்கள்
}
doing-as-yapping = <b>{ $name }</b> வளவளக்கிறார்
doing-as-scribing = <b>{ $name }</b> கல்வெட்டு எழுதுகிறார்
doing-as-pondering = <b>{ $name }</b> ஆழ்ந்து யோசிக்கிறார்
doing-as-waffling = <b>{ $name }</b> இழுத்தடிக்கிறார்
doing-as-spilling-tea = <b>{ $name }</b> கிசுகிசு சொல்கிறார்
doing-as-ranting = <b>{ $name }</b> பொங்குகிறார்
doing-as-cooking = <b>{ $name }</b> ஏதோ சமைக்கிறார்
doing-as-scheming = <b>{ $name }</b> சதி செய்கிறார்
doing-as-strongly-debating = <b>{ $name }</b> காரசார வாதம்
doing-as-daydreaming = <b>{ $name }</b> பகல்கனவு காண்கிறார்
doing-as-overthinking = <b>{ $name }</b> ஓவரா யோசிக்கிறார்
doing-as-typing-with-paws = <b>{ $name }</b> பாதத்தால் தட்டுகிறார்
doing-words-typing = டைப் செய்கிறார்
doing-words-yapping = வளவளக்கிறார்
doing-words-scribing = கல்வெட்டு எழுதுகிறார்
doing-words-pondering = ஆழ்ந்து யோசிக்கிறார்
doing-words-waffling = இழுத்தடிக்கிறார்
doing-words-spilling-tea = கிசுகிசு சொல்கிறார்
doing-words-ranting = பொங்குகிறார்
doing-words-cooking = ஏதோ சமைக்கிறார்
doing-words-scheming = சதி செய்கிறார்
doing-words-strongly-debating = காரசார வாதம்
doing-words-daydreaming = பகல்கனவு காண்கிறார்
doing-words-overthinking = ஓவரா யோசிக்கிறார்
doing-words-typing-with-paws = பாதத்தால் தட்டுகிறார்
doing-own-hint = பழிவாங்கத் திட்டமிடுகிறார்
doing-preview-recording = வாய்ஸ் மெசேஜ் ரெக்கார்ட் செய்கிறார்...
doing-preview-file = கோப்பு அனுப்புகிறார்...
doing-preview-image = படம் அனுப்புகிறார்...
doing-preview-video = வீடியோ அனுப்புகிறார்...
doing-preview-audio = ஆடியோ கோப்பு அனுப்புகிறார்...
doing-preview-voice = வாய்ஸ் மெசேஜ் அனுப்புகிறார்...

## Collapsed messages

hidden-blocked = பிளாக் செய்தவரின் மெசேஜ்
hidden-unauthorized = அனுப்ப அனுமதி இல்லாதவர்
hidden-no-send = அனுப்ப அனுமதி இல்லாத இடத்தில் போஸ்ட் செய்தார்
hidden-timed-out = டைம்அவுட்டில் இருக்கும்போது அனுப்பியது
hidden-blocked-run = { $count ->
    [one] பிளாக் செய்தவரின் { $count } மெசேஜ்
   *[other] பிளாக் செய்தவர்களின் { $count } மெசேஜ்கள்
}
hidden-hide = { $what } · மறை

## Membership events

system-left = <b>{ $name }</b> வெளியேறினார்
system-joined = <b>{ $name }</b> சேர்ந்தார்
system-joined-via = <b>{ $name }</b> { $link } மூலம் சேர்ந்தார்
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
system-hide-title = { $count ->
    [one] இந்த சிஸ்டம் மெசேஜை மறைக்கவா?
   *[other] இந்த { $count } சிஸ்டம் மெசேஜ்களை மறைக்கவா?
}
system-hide-text = { $count ->
    [one] சமூகத்தில் உள்ள எல்லோருக்கும் இந்த சிஸ்டம் மெசேஜ் நிரந்தரமாக மறைக்கப்படும். இதை மாற்ற முடியாது.
   *[other] சமூகத்தில் உள்ள எல்லோருக்கும் இந்த சிஸ்டம் மெசேஜ்கள் நிரந்தரமாக மறைக்கப்படும். இதை மாற்ற முடியாது.
}
system-timer-set = <b>{ $name }</b> தானே அழியும் டைமரை { $duration } என மாற்றினார்
system-timer-off = <b>{ $name }</b> தானே அழியும் டைமரை ஆஃப் செய்தார்
system-via-tip = { $name } உருவாக்கிய அழைப்பு லிங்க்

## Composer locks

compose-lock-blocked = மெசேஜ் அனுப்ப பிளாக்கை நீக்குங்கள்
compose-lock-dissolved = இந்தச் சமூகம் கலைக்கப்பட்டுவிட்டது.
compose-lock-no-permission = இந்தச் சேனலில் நீங்கள் மெசேஜ் அனுப்ப முடியாது
compose-lock-key-pending = இங்கே போஸ்ட் செய்வதற்கான உங்கள் கீ வந்துகொண்டிருக்கிறது
compose-lock-timed-out = { $until } வரை நீங்கள் டைம்அவுட்டில் உள்ளீர்கள்

## Timeline end

chat-end-blocked = பிளாக் செய்யப்பட்டது: இவரிடமிருந்து புதிய மெசேஜ்கள் வராது
chat-end-dissolved = உரிமையாளர் இந்தச் சமூகத்தைக் கலைத்துவிட்டார்.
chat-end-dissolved-named = உரிமையாளர் { $name } சமூகத்தைக் கலைத்துவிட்டார்.

## Wallpaper

wallpaper-remove-title = வால்பேப்பரை நீக்கவா?
wallpaper-remove-text = வால்பேப்பர் நீக்கப்பட்டு வழக்கமான தீம் வரும். இந்த மாற்றம் நீங்கள் சாட் செய்பவருக்கும் உங்கள் மற்ற சாதனங்களுக்கும் போகும்.
wallpaper-uploading = பதிவேற்றுகிறது…
wallpaper-uploading-percent = பதிவேற்றுகிறது… { $percent }%

## Blocking

block-user-title = பயனரை பிளாக் செய்
block-user-text = இவரை பிளாக் செய்ய வேண்டுமா? இனி இவரிடமிருந்து நேரடி மெசேஜ்கள் வராது.

## Notification failures

chat-notify-failed = அறிவிப்பு அமைப்புகள்
chat-mute-failed = மியூட் செய்

## Unread jump

unread-jump-syncing = ஒத்திசைக்கிறது…
unread-jump-syncing-percent = ஒத்திசைக்கிறது… { $percent }%
unread-jump-unreachable = படிக்காத முதல் மெசேஜுக்குப் போக முடியவில்லை.

## Custom emoji

emoji-unavailable-title = எமோஜி கிடைக்கவில்லை
emoji-unavailable-text = இந்த எமோஜியை ஏற்ற முடியவில்லை (சர்வர் ஆஃப்லைனில் இருக்கலாம், அல்லது கோப்பு நீக்கப்பட்டிருக்கலாம்).
emoji-unavailable-why = இந்த எமோஜியை ஏற்ற முடியவில்லை ({ $why }).

## Block toasts

block-user-done = பயனர் பிளாக் செய்யப்பட்டார்
unblock-user-done = பயனரின் பிளாக் நீக்கப்பட்டது
unblock-user-title = பயனர் மீதான பிளாக்கை நீக்கு
unblock-user-text = { $name } மீதான பிளாக்கை நீக்க வேண்டுமா?
request-accept-failed = ஏற்க முடியவில்லை
wallpaper-remove-failed = வால்பேப்பர் நீக்கப்படவில்லை
self-destruct-share-failed = தானே அழியும் டைமர் மாறவில்லை
self-destruct-unshared = { $name } கடைசியாக அனுப்பிய மெசேஜ் மறையும்படி அமைக்கப்படவில்லை. அவரின் ஆப்பில் இந்த டைமர் இன்னும் இல்லாமல் இருக்கலாம்.
wallpaper-processing = படத்தைத் தயார் செய்கிறது...
wallpaper-bad-image = அந்தப் படத்தைப் பயன்படுத்த முடியவில்லை
wallpaper-edit-mode = திருத்தும் மோட் ஆனில் உள்ளது
wallpaper-static-title = அசையாத வால்பேப்பர்கள் மட்டும்
wallpaper-static-text = Vector வால்பேப்பர்கள் அசையாது. அதனால் உங்கள் படத்தின் முதல் பிரேமை எடுத்துப் பயன்படுத்தியுள்ளோம்.
wallpaper-hidden-title = பின்னணி வால்பேப்பர்
wallpaper-hidden-text = உங்கள் வால்பேப்பர் அமைக்கப்பட்டது. அது தெரிய வேண்டுமென்றால் <b>அமைப்புகள் → காட்சி → பின்னணி வால்பேப்பர்</b> என்பதை ஆன் செய்யுங்கள்.
wallpaper-not-sent = வால்பேப்பர் அனுப்பப்படவில்லை

## Header

chat-notes = குறிப்புகள்
chat-notes-subtitle = உங்களுக்கான என்கிரிப்ட் செய்த குறிப்புகள்
chat-call = அழை
chat-options = சாட் விருப்பங்கள்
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
   *[other] { $count } மணிநேரம்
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

chat-timeline = மெசேஜ்கள்
day-divider = <b>{ $day }</b>, { $time }
history-loading = பழைய மெசேஜ்களை ஏற்றுகிறது…
history-failed = பழைய மெசேஜ்களை ஏற்ற முடியவில்லை
history-retry = மீண்டும் முயல்
chat-unread-divider = புதியது
chat-start-channel-title = #{ $name } சேனலுக்கு வரவேற்கிறோம்
chat-start-channel = சேனல் இங்கிருந்துதான் தொடங்குகிறது.
chat-start-channel-alone = சேனல் இங்கிருந்துதான் தொடங்குகிறது, ஒரு ஹலோ சொல்லுங்கள்! 👋
chat-start-limited = உங்கள் சாட் இங்கிருந்துதான் தொடங்குகிறது.
chat-start-notes = உங்கள் குறிப்புகள் இங்கிருந்துதான் தொடங்குகின்றன.
chat-start-dm = உங்கள் உரையாடல் இங்கிருந்துதான் தொடங்குகிறது.
unread-jump-lots = படிக்காத மெசேஜ்கள் நிறைய உள்ளன: தொடர்ந்து ஏற்றவா?
unread-jump-count = { NUMBER($count) }+ புதிய மெசேஜ்கள்

## Request

request-title = மெசேஜ் கோரிக்கை
request-load-pictures = மீடியாவும் புரொஃபைலும் தெரிய ஏற்றுக்கொள்ளுங்கள்
request-load = மீடியா தெரிய ஏற்றுக்கொள்ளுங்கள்
request-block = பிளாக் செய்
request-accept = ஏற்றுக்கொள்
emoji-why-cancelled = ரத்து செய்யப்பட்டது
emoji-why-not-found = கிடைக்கவில்லை
emoji-why-invalid = படம் சரியாக இல்லை
emoji-why-too-large = படம் மிகப் பெரியது
emoji-why-no-cache = கேஷ் கோப்புறை இல்லை
emoji-why-bad-url = எமோஜி URL சரியாக இல்லை
emoji-why-integrity = படம் சிதைந்துள்ளது அல்லது மாற்றப்பட்டுள்ளது
wallpaper-blur = மங்கலாக்கு
wallpaper-brightness = வெளிச்சம்

## Reactions

react-by-1 = { $a } ரியாக்ட் செய்தார்
react-by-2 = { $a }, { $b } ரியாக்ட் செய்தனர்
react-by-3 = { $a }, { $b }, { $c } ரியாக்ட் செய்தனர்
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c }, இன்னும் { $count } பேர் ரியாக்ட் செய்தனர்
   *[other] { $a }, { $b }, { $c }, இன்னும் { $count } பேர் ரியாக்ட் செய்தனர்
}
react-details = விவரங்களுக்கு ரைட்-கிளிக் செய்யவும்

## Jump

jump-present = புதிய மெசேஜ்களுக்குப் போ
jump-new = { $count ->
    [one] { $count } புதிய மெசேஜ்
   *[other] { $count } புதிய மெசேஜ்கள்
}
jump-new-many = 99+ புதிய மெசேஜ்கள்
share-choose-chat = யாருக்கு அனுப்ப வேண்டும் என்று தேர்ந்தெடுங்கள்
