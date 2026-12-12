### ta: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector சமீபத்தில் இந்தச் சேவையகத்தை அடைய முடியவில்லை. அது மீண்டும் பதிலளிக்கும் வரை பதிவேற்றங்கள் வேறிடத்துக்கு அனுப்பப்படும்.
server-notice-maxed = இந்தச் சேவையகத்தில் ஒரு ஒதுக்கீடு தீர்ந்துவிட்டது. அது விடுவிக்கப்படும் வரை பதிவேற்றங்கள் வேறிடத்துக்கு அனுப்பப்படும்.
server-notice-no-access = இந்தச் சேவையகம் உங்கள் கணக்கிலிருந்து பதிவேற்றங்களை ஏற்காது.
server-notice-disabled = முடக்கப்பட்டது — பதிவேற்றங்கள் இங்கே அனுப்பப்படாது.
server-remove = நீக்கு
server-add-failed = சேவையகத்தைச் சேர்க்க முடியவில்லை
server-disable = முடக்கு
server-enable = இயக்கு
server-latency = தாமதம்
server-upload = பதிவேற்றம்
server-best = சிறந்தது
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } பதிவேற்றம்
   *[other] { $count } பதிவேற்றங்கள்
}
server-speed-of-last = { $count ->
    [one] உங்கள் கடைசிப் பதிவேற்றத்தின் வேகம்
   *[other] உங்கள் கடைசி { $count } பதிவேற்றங்களின் வேகம்
}
server-meter-of = { $size }-இல்
server-accepts-up-to = { $size } வரையிலான கோப்புகளை ஏற்கும்.
server-no-access = அணுகல் இல்லை
server-member = உறுப்பினர்
server-your-plan = உங்கள் திட்டம்
server-per-file = ஒரு கோப்புக்கு
server-storage = சேமிப்பகம்
server-files = { $count ->
    [one] { $count } கோப்பு
   *[other] { $count } கோப்புகள்
}
server-today = இன்று
server-resets = 00:00 UTC-க்கு மீட்டமையும்
server-caps-title = நாம் அறிந்தவை
server-caps-blurb = இந்தச் சேவையகம் எதை ஏற்கும் என்று சொல்வதில்லை; எனவே நீங்கள் அனுப்பும்போது Vector கற்றுக்கொள்கிறது: ஒவ்வொரு வகையிலும் அது ஏற்ற மிகப் பெரிய கோப்பு, மறுத்த வகைகள். பதிவேற்றங்கள் மிகப் பொருத்தமான சேவையகத்துக்குத் தானாக அனுப்பப்படும்.
server-caps-loading = ஏற்றுகிறது…
server-caps-error = திறன் தரவை ஏற்ற முடியவில்லை.
server-caps-none = திறன் தரவு இன்னும் இல்லை. நீங்கள் கோப்புகளை அனுப்பும்போது ஒவ்வொரு சேவையகத்தின் கோப்பு வகை, அளவு வரம்புகளை Vector கற்றுக்கொள்கிறது.
server-caps-accepts = ஏற்பவை
server-caps-limited = அளவு வரம்புள்ளவை
server-caps-rejects = மறுப்பவை
server-cap-encrypted = குறியாக்கப்பட்டது
    .tip = குறியாக்கப்பட்ட அரட்டைத் தரவுடன் சோதிக்கப்பட்டது
server-cap-public = பொது
    .tip = பொதுப் பதிவேற்றங்களுடன் (அவதார், பேனர் போன்றவை) சோதிக்கப்பட்டது
server-cap-max = அதிகபட்சம் { $size }
server-cap-rejects-from = ≥ { $size } மறுக்கும்

## Why a media server couldn't be added or changed

server-exists = சேவையகம் ஏற்கனவே உள்ளது
server-not-found = சேவையகம் கிடைக்கவில்லை
server-is-default = இயல்புநிலைச் சேவையகத்தைத் தனிப்பயனாகச் சேர்க்க முடியாது
