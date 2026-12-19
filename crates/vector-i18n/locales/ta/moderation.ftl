### ta: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = மதிப்பீடு
moderation-unnamed = சமூகம்
moderation-epoch = எபாக் { $epoch }
moderation-close = மூடு
moderation-tab-members = உறுப்பினர்கள்
moderation-tab-policies = கொள்கைகள்
moderation-search = உறுப்பினர்களைத் தேடு...

## Lengths of time, written short

moderation-ago-unknown = தெரியவில்லை
moderation-ago-seconds = { $count }வி
moderation-ago-minutes = { $count }நி
moderation-ago-hours = { $count }ம
moderation-ago-days = { $count }நா
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }ஆ

## The raid warning

moderation-raid = { $count ->
    [one] ரெய்டு: { $count } கணக்கு குறிக்கப்பட்டது.
   *[other] ரெய்டு: { $count } கணக்குகள் குறிக்கப்பட்டன.
}
moderation-raid-cohort = { $count } பேர் “{ $sample }” என்று இட்டனர்.
moderation-raid-burst = { $count } பேர் ஒருவருக்கொருவர் { $span }-க்குள் சேர்ந்தனர்.
moderation-raid-unticked = இவர்கள் தேர்வு செய்யப்படாமல் தொடங்குவார்கள்; அவர்களே நீக்கப்படுபவர்கள்.
moderation-publishing = வெளியிடுகிறது. முடியும் வரை இதைத் திறந்தே வைக்கவும்.

## Counts across the top

moderation-stat-members = உறுப்பினர்கள்
moderation-stat-trusted = நம்பகமானவர்
moderation-stat-staff = பணியாளர்
moderation-stat-flagged = குறிக்கப்பட்டவர்

## The member list

moderation-filter-all = அனைவரும்
moderation-filter-removing = நீக்கப்படுபவர்
moderation-filter-staying = தொடர்பவர்
moderation-kept-note = இயல்பாக எல்லோரும் வைக்கப்படுவார்கள். அடுத்த சுழற்சியில் ஒருவரைத் துண்டிக்க அவரது தேர்வை நீக்கவும்.
moderation-no-match = பொருந்தும் உறுப்பினர்கள் இல்லை.
moderation-protected = பாதுகாக்கப்பட்டவர்
moderation-badge-owner = உரிமையாளர்
moderation-badge-you = நீங்கள்
moderation-badge-staff = பணியாளர்
moderation-badge-regular = வழக்கமானவர்
moderation-badge-check = சரிபார்
moderation-meta-here = இங்கே <b>{ $age }</b>
moderation-meta-age-unknown = காலம் தெரியவில்லை
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> செய்தி
   *[other] <b>{ $count }</b> செய்திகள்
}
moderation-meta-distinct = <b>{ $count }</b> வேறுபட்டவை
moderation-meta-via = { $label } வழியாக

## The footer

moderation-staying = <b>{ $count }</b> தொடர்கிறார்கள்
moderation-removing = <b>{ $count }</b> நீக்கப்படுகிறார்கள்
moderation-banlist = தடை பட்டியல் { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } அழைப்பை ரத்து செய்
   *[other] { $count } அழைப்புகளை ரத்து செய்
}
moderation-no-invites = அழைப்பு இணைப்புகள் இல்லை
moderation-remove-rotate = { $count } பேரை நீக்கி சுழற்று
moderation-rotate = விசைகளைச் சுழற்று
moderation-ban-rotate-count = { $count } பேரைத் தடை செய்து சுழற்று
moderation-ban-rotate = தடை செய்து சுழற்று
moderation-banlist-full = { $room ->
    [one] தடை பட்டியல் { $max } வரை வைக்கும்; { $room } இடம் மட்டுமே காலியாக உள்ளது. பதிலாக சுழற்றவும்: அதற்கு உச்சவரம்பு இல்லை.
   *[other] தடை பட்டியல் { $max } வரை வைக்கும்; { $room } இடங்கள் மட்டுமே காலியாக உள்ளன. பதிலாக சுழற்றவும்: அதற்கு உச்சவரம்பு இல்லை.
}

## Confirming an action

moderation-revoke-title = ஒவ்வொரு அழைப்பு இணைப்பையும் ரத்து செய்
moderation-revoke-text = { $count ->
    [one] பொது அழைப்பு இணைப்பை நிறுத்தவா? அதை வைத்திருக்கும் எவரும் இனி சேர முடியாது. தற்போதைய உறுப்பினர்கள் பாதிக்கப்பட மாட்டார்கள்.
   *[other] { $count } பொது அழைப்பு இணைப்புகளையும் நிறுத்தவா? அவற்றை வைத்திருக்கும் எவரும் இனி சேர முடியாது. தற்போதைய உறுப்பினர்கள் பாதிக்கப்பட மாட்டார்கள்.
}
moderation-remove-title = உறுப்பினர்களை நீக்கிச் சுழற்று
moderation-remove-text = { $count ->
    [one] { $count } உறுப்பினரைச் சமூகத்திலிருந்து நீக்கி, மீதமுள்ள { $kept } பேர் மட்டுமே பின்தொடரக்கூடிய புதிய எபாக்கை உருவாக்கும். அவர் எல்லோரின் உறுப்பினர் பட்டியலிலிருந்தும் நீக்கப்பட்டு அணுகலை இழப்பார், ஆனால் தடை செய்யப்பட மாட்டார்.
   *[other] { $count } உறுப்பினர்களைச் சமூகத்திலிருந்து நீக்கி, மீதமுள்ள { $kept } பேர் மட்டுமே பின்தொடரக்கூடிய புதிய எபாக்கை உருவாக்கும். அவர்கள் எல்லோரின் உறுப்பினர் பட்டியலிலிருந்தும் நீக்கப்பட்டு அணுகலை இழப்பார்கள், ஆனால் தடை செய்யப்பட மாட்டார்கள்.
}
moderation-remove-slow = இது ஒரு உறுப்பினருக்கு ஒரு நீக்கமாக வெளியிடுகிறது; எனவே { $count } பேருக்கு சிறிது நேரம் ஆகும்.
moderation-rotate-title = விசைகளைச் சுழற்று
moderation-rotate-text = தற்போது சமூகத்தில் உள்ள அனைவருக்கும் புதிய எபாக்கை உருவாக்கும். அழைப்பு இணைப்பு கசிந்துவிட்டது, ஆனால் உறுப்பினர்கள் அனைவரும் உண்மையானவர்கள் என்றால் இதைப் பயன்படுத்தவும்.
moderation-links-live = { $count ->
    [one] 1 அழைப்பு இணைப்பு இன்னும் செயலில் உள்ளது. அதை வைத்திருக்கும் எவரும் இதற்குப் பின் உடனே மீண்டும் சேரலாம். முதலில் அதை ரத்து செய்யவும்.
   *[other] { $count } அழைப்பு இணைப்புகள் இன்னும் செயலில் உள்ளன. அவற்றை வைத்திருக்கும் எவரும் இதற்குப் பின் உடனே மீண்டும் சேரலாம். முதலில் அவற்றை ரத்து செய்யவும்.
}
moderation-ban-title = தடை செய்து சுழற்று
moderation-ban-text = { $count ->
    [one] { $count } உறுப்பினரைத் தடை செய்து அவரைச் சுற்றி விசைகளைச் சுழற்றும். அவர் தடை பட்டியலில் சேர்க்கப்பட்டு, எல்லாப் பங்குகளும் நீக்கப்பட்டு, தடை நீக்கப்படும் வரை மீண்டும் சேர முடியாது.
   *[other] { $count } உறுப்பினர்களைத் தடை செய்து அவர்களைச் சுற்றி விசைகளைச் சுழற்றும். அவர்கள் தடை பட்டியலில் சேர்க்கப்பட்டு, எல்லாப் பங்குகளும் நீக்கப்பட்டு, தடை நீக்கப்படும் வரை மீண்டும் சேர முடியாது.
}

## Progress and results

moderation-revoking = அழைப்பு இணைப்புகளை ரத்து செய்கிறது…
moderation-revoked = { $count ->
    [one] { $count } அழைப்பு இணைப்பு ரத்து செய்யப்பட்டது
   *[other] { $count } அழைப்பு இணைப்புகள் ரத்து செய்யப்பட்டன
}
moderation-revoked-some = { $count } ரத்து செய்யப்பட்டன, { $failed } தோல்வி
moderation-revoke-failed = ரத்து செய்ய இயலவில்லை
moderation-banning = { $count } பேரைத் தடை செய்கிறது…
moderation-removing-progress = நீக்குகிறது { $done }/{ $total }
moderation-removing-percent = { $percent }% — முடியும் வரை இதைத் திறந்தே வைக்கவும்.
moderation-rotating = விசைகளைச் சுழற்றுகிறது…
moderation-banned = { $count } பேர் தடை செய்யப்பட்டு சுழற்றப்பட்டது.
moderation-removed = { $count } பேர் நீக்கப்பட்டு சுழற்றப்பட்டது.
moderation-removed-refused = { $count } பேர் நீக்கப்பட்டு சுழற்றப்பட்டது. { $refused } பேர் மறுத்தனர்.
moderation-rotated = விசைகள் சுழற்றப்பட்டன.
moderation-ban-failed = தடை செய்ய இயலவில்லை
moderation-ban-unrotated = தடை செய்யப்பட்டது, ஆனால் விசைகள் சுழற்றப்படவில்லை
moderation-ban-unrotated-text = { $count ->
    [one] { $count } கணக்கு தடை செய்யப்பட்டது, இடுகையிட முடியாது. அது இன்னும் தற்போதைய விசையை வைத்திருக்கிறது; சுழற்சி வரும் வரை படிக்க முடியும். முடிக்க விசைகளைச் சுழற்று என்பதைப் பயன்படுத்தவும்.
   *[other] { $count } கணக்குகள் தடை செய்யப்பட்டன, இடுகையிட முடியாது. அவை இன்னும் தற்போதைய விசையை வைத்திருக்கின்றன; சுழற்சி வரும் வரை படிக்க முடியும். முடிக்க விசைகளைச் சுழற்று என்பதைப் பயன்படுத்தவும்.
}
moderation-remove-failed = நீக்கத்தை முடிக்க இயலவில்லை
moderation-no-data = மதிப்பீட்டுத் தரவு இல்லை.
