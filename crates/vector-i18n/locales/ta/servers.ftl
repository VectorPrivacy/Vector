### ta: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector-ஆல் சமீபத்தில் இந்தச் சர்வரை அணுக முடியவில்லை. அது மீண்டும் பதிலளிக்கும் வரை பதிவேற்றங்கள் வேறு சர்வருக்குப் போகும்.
server-notice-maxed = இந்தச் சர்வரில் உங்களுக்கான அளவு தீர்ந்துவிட்டது. மீண்டும் இடம் கிடைக்கும் வரை பதிவேற்றங்கள் வேறு சர்வருக்குப் போகும்.
server-notice-no-access = இந்தச் சர்வர் உங்கள் கணக்கிலிருந்து பதிவேற்றங்களை ஏற்பதில்லை.
server-notice-disabled = ஆஃபில் உள்ளது. பதிவேற்றங்கள் இங்கே வராது.
server-remove = நீக்கு
server-add-failed = சர்வரைச் சேர்க்க முடியவில்லை
server-disable = ஆஃப் செய்
server-enable = ஆன் செய்
server-latency = தாமதம்
server-upload = பதிவேற்றம்
server-best = மிகச் சிறந்தது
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
server-meter-of = மொத்தம் { $size }
server-accepts-up-to = { $size } வரையுள்ள கோப்புகளை ஏற்கும்.
server-no-access = அணுகல் இல்லை
server-member = உறுப்பினர்
server-your-plan = உங்கள் பிளான்
server-per-file = ஒரு கோப்புக்கு
server-storage = இடம்
server-files = { $count ->
    [one] { $count } கோப்பு
   *[other] { $count } கோப்புகள்
}
server-today = இன்று
server-resets = 00:00 UTC-க்கு மீண்டும் தொடங்கும்
server-caps-title = இதுவரை தெரிந்தது
server-caps-blurb = எதை ஏற்கும் என்று இந்தச் சர்வர் சொல்வதில்லை. அதனால் நீங்கள் அனுப்பும்போது Vector கற்றுக்கொள்கிறது: ஒவ்வொரு வகையிலும் அது ஏற்ற மிகப் பெரிய கோப்பு எது, எந்த வகைகளை மறுத்தது என்று. பதிவேற்றங்கள் எப்போதும் மிகப் பொருத்தமான சர்வருக்குத் தானாகவே போகும்.
server-caps-loading = ஏற்றுகிறது…
server-caps-error = சர்வர் எதை ஏற்கும் என்ற தகவலை ஏற்ற முடியவில்லை.
server-caps-none = இன்னும் எந்தத் தகவலும் இல்லை. நீங்கள் கோப்புகளை அனுப்பும்போது, ஒவ்வொரு சர்வரும் எந்த வகைகளை, எவ்வளவு பெரிய கோப்புகளை ஏற்கும் என்று Vector கற்றுக்கொள்ளும்.
server-caps-accepts = ஏற்பவை
server-caps-limited = அளவு வரம்புள்ளவை
server-caps-rejects = மறுப்பவை
server-cap-encrypted = என்கிரிப்ட் செய்தது
    .tip = என்கிரிப்ட் செய்த சாட் கோப்புகளைக் கொண்டு சோதிக்கப்பட்டது
server-cap-public = பொது
    .tip = பொதுவான பதிவேற்றங்களைக் கொண்டு (புரொஃபைல் படம், பேனர் போன்றவை) சோதிக்கப்பட்டது
server-cap-max = அதிகபட்சம் { $size }
server-cap-rejects-from = { $size } அல்லது அதற்கு மேல் ஏற்காது

## Why a media server couldn't be added or changed

server-exists = இந்தச் சர்வர் ஏற்கனவே உள்ளது
server-not-found = சர்வர் கிடைக்கவில்லை
server-is-default = இயல்புநிலை சர்வரைத் தனியாகச் சேர்க்க முடியாது
