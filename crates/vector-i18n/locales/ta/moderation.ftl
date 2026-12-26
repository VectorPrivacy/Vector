### ta: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = மாடரேஷன்
moderation-unnamed = சமூகம்
moderation-epoch = எபாக் { $epoch }
moderation-close = மூடு
moderation-tab-members = உறுப்பினர்கள்
moderation-tab-policies = விதிகள்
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
    [one] ரெய்டு: { $count } கணக்கு பிடிபட்டது.
   *[other] ரெய்டு: { $count } கணக்குகள் பிடிபட்டன.
}
moderation-raid-cohort = { $count } பேர் “{ $sample }” என்று போஸ்ட் செய்தனர்.
moderation-raid-burst = { $span } இடைவெளிக்குள் { $count } பேர் சேர்ந்தனர்.
moderation-raid-unticked = இவர்களின் டிக் ஏற்கனவே எடுக்கப்பட்டுள்ளது, அதனால் இவர்கள்தான் நீக்கப்படுவார்கள்.
moderation-publishing = வெளியிடுகிறது. முடியும் வரை இதைத் திறந்தே வையுங்கள்.

## Counts across the top

moderation-stat-members = உறுப்பினர்கள்
moderation-stat-trusted = நம்பகமானவர்
moderation-stat-staff = நிர்வாகம்
moderation-stat-flagged = கவனிக்க வேண்டியவர்

## The member list

moderation-filter-all = அனைவரும்
moderation-filter-removing = நீக்கப்படுபவர்கள்
moderation-filter-staying = இருப்பவர்கள்
moderation-kept-note = எல்லோரும் அப்படியே இருப்பார்கள். ஒருவரை நீக்க அவரின் டிக்கை எடுங்கள், அடுத்த கீ மாற்றத்தில் அவரின் அணுகல் போய்விடும்.
moderation-no-match = எந்த உறுப்பினரும் கிடைக்கவில்லை.
moderation-protected = பாதுகாக்கப்பட்டவர்
moderation-badge-owner = உரிமையாளர்
moderation-badge-you = நீங்கள்
moderation-badge-staff = நிர்வாகம்
moderation-badge-regular = வழக்கமாக வருபவர்
moderation-badge-check = சரிபார்
moderation-meta-here = இங்கே <b>{ $age }</b>
moderation-meta-age-unknown = எப்போது சேர்ந்தார் என்று தெரியவில்லை
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> மெசேஜ்
   *[other] <b>{ $count }</b> மெசேஜ்கள்
}
moderation-meta-distinct = <b>{ $count }</b> வெவ்வேறு
moderation-meta-via = { $label } வழியாக

## The footer

moderation-staying = <b>{ $count }</b> பேர் இருப்பார்கள்
moderation-removing = <b>{ $count }</b> பேர் நீக்கப்படுவார்கள்
moderation-banlist = தடைப் பட்டியல் { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } அழைப்பை ரத்து செய்
   *[other] { $count } அழைப்புகளை ரத்து செய்
}
moderation-no-invites = அழைப்பு லிங்குகள் இல்லை
moderation-remove-rotate = { $count } பேரை நீக்கி கீகளை மாற்று
moderation-rotate = கீகளை மாற்று
moderation-ban-rotate-count = { $count } பேரைத் தடை செய்து கீகளை மாற்று
moderation-ban-rotate = தடை செய்து கீகளை மாற்று
moderation-banlist-full = { $room ->
    [one] தடைப் பட்டியலில் { $max } பேர் வரை இருக்கலாம்; { $room } இடம் மட்டுமே மீதி உள்ளது. அதற்குப் பதில் நீக்கி கீகளை மாற்றுங்கள்: அதற்கு வரம்பு இல்லை.
   *[other] தடைப் பட்டியலில் { $max } பேர் வரை இருக்கலாம்; { $room } இடங்கள் மட்டுமே மீதி உள்ளன. அதற்குப் பதில் நீக்கி கீகளை மாற்றுங்கள்: அதற்கு வரம்பு இல்லை.
}

## Confirming an action

moderation-revoke-title = எல்லா அழைப்பு லிங்குகளையும் ரத்து செய்
moderation-revoke-text = { $count ->
    [one] பொது அழைப்பு லிங்கை ரத்து செய்யவா? அது கையில் உள்ளவர்கள் இனி சேர முடியாது. ஏற்கனவே உள்ள உறுப்பினர்களுக்கு எந்த மாற்றமும் இல்லை.
   *[other] { $count } பொது அழைப்பு லிங்குகளையும் ரத்து செய்யவா? அவை கையில் உள்ளவர்கள் இனி சேர முடியாது. ஏற்கனவே உள்ள உறுப்பினர்களுக்கு எந்த மாற்றமும் இல்லை.
}
moderation-remove-title = உறுப்பினர்களை நீக்கி கீகளை மாற்று
moderation-remove-text = { $count ->
    [one] { $count } உறுப்பினர் சமூகத்திலிருந்து நீக்கப்படுவார், பிறகு மீதி { $kept } பேருக்கு மட்டுமே கிடைக்கும் புதிய கீகள் உருவாகும். அவர் எல்லோரின் உறுப்பினர் பட்டியலிலிருந்தும் நீங்கி அணுகலை இழப்பார், ஆனால் தடை செய்யப்பட மாட்டார்.
   *[other] { $count } உறுப்பினர்கள் சமூகத்திலிருந்து நீக்கப்படுவார்கள், பிறகு மீதி { $kept } பேருக்கு மட்டுமே கிடைக்கும் புதிய கீகள் உருவாகும். அவர்கள் எல்லோரின் உறுப்பினர் பட்டியலிலிருந்தும் நீங்கி அணுகலை இழப்பார்கள், ஆனால் தடை செய்யப்பட மாட்டார்கள்.
}
moderation-remove-slow = ஒவ்வொரு உறுப்பினராக நீக்கப்படுவதால், { $count } பேருக்குச் சிறிது நேரம் ஆகும்.
moderation-rotate-title = கீகளை மாற்று
moderation-rotate-text = இப்போது சமூகத்தில் உள்ள எல்லோருக்கும் புதிய கீகள் உருவாகும். அழைப்பு லிங்க் வெளியே பரவிவிட்டது, ஆனால் உறுப்பினர்கள் எல்லோரும் உண்மையானவர்கள் என்றால் இதைப் பயன்படுத்துங்கள்.
moderation-links-live = { $count ->
    [one] 1 அழைப்பு லிங்க் இன்னும் செயலில் உள்ளது. அது கையில் உள்ளவர்கள் இதற்குப் பிறகு உடனே மீண்டும் சேரலாம். முதலில் அதை ரத்து செய்யுங்கள்.
   *[other] { $count } அழைப்பு லிங்குகள் இன்னும் செயலில் உள்ளன. அவை கையில் உள்ளவர்கள் இதற்குப் பிறகு உடனே மீண்டும் சேரலாம். முதலில் அவற்றை ரத்து செய்யுங்கள்.
}
moderation-ban-title = தடை செய்து கீகளை மாற்று
moderation-ban-text = { $count ->
    [one] { $count } உறுப்பினர் தடை செய்யப்பட்டு, அவர் இல்லாமல் கீகள் மாற்றப்படும். அவர் தடைப் பட்டியலில் சேர்க்கப்படுவார், எல்லா ரோல்களும் எடுக்கப்படும், தடை நீங்கும் வரை மீண்டும் சேர முடியாது.
   *[other] { $count } உறுப்பினர்கள் தடை செய்யப்பட்டு, அவர்கள் இல்லாமல் கீகள் மாற்றப்படும். அவர்கள் தடைப் பட்டியலில் சேர்க்கப்படுவார்கள், எல்லா ரோல்களும் எடுக்கப்படும், தடை நீங்கும் வரை மீண்டும் சேர முடியாது.
}

## Progress and results

moderation-revoking = அழைப்பு லிங்குகளை ரத்து செய்கிறது…
moderation-revoked = { $count ->
    [one] { $count } அழைப்பு லிங்க் ரத்து செய்யப்பட்டது
   *[other] { $count } அழைப்பு லிங்குகள் ரத்து செய்யப்பட்டன
}
moderation-revoked-some = { $count } ரத்து செய்யப்பட்டன, { $failed } முடியவில்லை
moderation-revoke-failed = ரத்து செய்ய முடியவில்லை
moderation-banning = { $count } பேரைத் தடை செய்கிறது…
moderation-removing-progress = நீக்குகிறது: { $done }/{ $total }
moderation-removing-percent = { $percent }%. முடியும் வரை இதைத் திறந்தே வையுங்கள்.
moderation-rotating = கீகளை மாற்றுகிறது…
moderation-banned = { $count } பேர் தடை செய்யப்பட்டனர், கீகள் மாற்றப்பட்டன.
moderation-removed = { $count } பேர் நீக்கப்பட்டனர், கீகள் மாற்றப்பட்டன.
moderation-removed-refused = { $count } பேர் நீக்கப்பட்டனர், கீகள் மாற்றப்பட்டன. { $refused } பேரை நீக்க முடியவில்லை.
moderation-rotated = கீகள் மாற்றப்பட்டன.
moderation-ban-failed = தடை செய்ய முடியவில்லை
moderation-ban-unrotated = தடை செய்யப்பட்டது, ஆனால் கீகள் மாறவில்லை
moderation-ban-unrotated-text = { $count ->
    [one] { $count } கணக்கு தடை செய்யப்பட்டுள்ளது, அதனால் போஸ்ட் செய்ய முடியாது. ஆனால் இப்போதைய கீ அதனிடம் இன்னும் இருப்பதால், கீகள் மாறும் வரை அது படிக்க முடியும். முடிக்க “கீகளை மாற்று” என்பதைப் பயன்படுத்துங்கள்.
   *[other] { $count } கணக்குகள் தடை செய்யப்பட்டுள்ளன, அதனால் போஸ்ட் செய்ய முடியாது. ஆனால் இப்போதைய கீ அவற்றிடம் இன்னும் இருப்பதால், கீகள் மாறும் வரை அவை படிக்க முடியும். முடிக்க “கீகளை மாற்று” என்பதைப் பயன்படுத்துங்கள்.
}
moderation-remove-failed = நீக்கி முடிக்க முடியவில்லை
moderation-no-data = மாடரேஷன் தகவல் எதுவும் இல்லை.
