### ta: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = மேலோட்டம்
community-settings-page-relays = ரிலேக்கள்
community-settings-page-roles = பங்குகள்
community-settings-page-bans = தடைகள்
community-settings-page-audit = தணிக்கைப் பதிவு

## Sections

community-settings-section-identity = ஐகான் & பெயர்
    .keys = ஐகான் அவதார் லோகோ படம் பெயர் தலைப்பு மறுபெயர் icon avatar logo picture image name title rename
community-settings-section-banner = பேனர்
    .keys = பேனர் அட்டை தலைப்பு பின்னணி படம் banner cover header art background picture image
community-settings-section-description = விளக்கம்
    .keys = விளக்கம் பற்றி சுயவிவரம் சுருக்கம் description about bio summary
community-settings-section-system-messages = சிஸ்டம் செய்திகள்
    .keys = சிஸ்டம் செய்திகள் சேர் வெளியேறு வரவேற்பு சேனல் system messages join leave joined left welcome channel
community-settings-section-landing-channel = தொடக்கச் சேனல்
    .keys = தொடக்கம் சேனல் முதல் புதிய உறுப்பினர்கள் விதிகள் வரவேற்பு சரிபார்ப்பு landing channel first start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = ஹோஸ்டிங் ரிலேக்கள்
    .keys = ரிலேக்கள் சேவையகங்கள் ஹோஸ்டிங் வலையமைப்பு nostr relays servers hosting network
community-settings-section-voice-relays = குரல் ரிலேக்கள்
    .keys = குரல் ரிலேக்கள் அழைப்புகள் ஆடியோ voice relays iroh calls audio
community-settings-section-ban-list = தடை செய்யப்பட்ட உறுப்பினர்கள்
    .keys = தடை தடை பட்டியல் தடையை நீக்கு நீக்கப்பட்டவர் bans banned unban blocked removed
community-settings-section-audit-list = தணிக்கைப் பதிவு
    .keys = தணிக்கை பதிவு வரலாறு மாற்றங்கள் செயல்கள் யார் எப்போது audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = இது ரிலே முகவரி அல்ல.
community-settings-relay-scheme = wss:// பயன்படுத்தவும்; .onion அல்லது .i2p முகவரிக்கு ws:// பயன்படுத்தலாம்.
community-settings-relay-listed = அந்த ரிலே ஏற்கனவே பட்டியலில் உள்ளது.
community-settings-voice-relay-scheme = குரல் ரிலே என்பது https:// முகவரி.
community-settings-voice-relays-max = { $count ->
    [one] அதிகபட்சம் { $count } குரல் ரிலே.
   *[other] அதிகபட்சம் { $count } குரல் ரிலேக்கள்.
}

## Overview

community-settings-new = புதியது
community-settings-add-banner = பேனரைச் சேர்
community-settings-no-banner = பேனர் இல்லை
community-settings-change-icon = ஐகானை மாற்று
community-settings-change-banner = பேனரை மாற்று
community-settings-remove = நீக்கு
community-settings-remove-banner = பேனரை நீக்கு
community-settings-name = சமூகத்தின் பெயர்
community-settings-icon-hint = ஐகான் பட்டையிலும் ஒவ்வொரு அழைப்பின் அருகிலும் தெரியும். சதுரப் படங்கள் சிறப்பாக வெட்டப்படும்.
community-settings-description-hint = இந்தச் சமூகம் எதைப் பற்றியது
community-settings-system-messages = சேர்தல் & வெளியேறுதல் செய்திகள்
community-settings-system-messages-hint = தனியார் சேனலில், அதைப் படிக்கக்கூடிய உறுப்பினர்கள் மட்டுமே அவற்றைக் காண்பார்கள்.
community-settings-landing = புதிய உறுப்பினர்கள் எங்கே தொடங்குவார்கள்
community-settings-landing-hint = சேர்ந்தபின் முதலில் இது திறக்கும்; அவர்கள் வேறு சேனலைத் தேர்ந்தெடுக்கும் வரை.
community-settings-landing-first = அவர்கள் படிக்கக்கூடிய முதல் சேனல்
community-settings-system-messages-off = அணைப்பு

## Relays

community-settings-auth-tip = AUTH என்றால் என்ன
community-settings-add = சேர்
community-settings-no-relays = இந்தச் சமூகத்துக்கு ரிலேக்கள் பதிவாகவில்லை.
community-settings-iroh-relays = n0 நடத்தும் iroh-இன் பொது ரிலேக்களைப் பயன்படுத்துகிறது.
community-settings-learn-more = மேலும் அறிக
community-settings-relays-lede = இந்தச் சமூகத்தின் ஒவ்வொரு செய்தியும், சேனலும், உறுப்பினர் பட்டியலும் முழுமையாகக் குறியாக்கப்பட்டு இந்த ரிலேக்களில் இருக்கும்.
community-settings-relays-hint = புதிய ரிலே சரிபார்க்கப்பட்டு, யாரும் அதற்கு மாறும் முன் இந்தச் சமூகத்தின் முழு வரலாறும் அதற்கு வழங்கப்படும்; பழைய ரிலேக்கள் எல்லோரும் எங்கு சென்றனர் என்பதை உறுப்பினர்களுக்குச் சொல்லும்.
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = குரல் சேனல்கள் முழுமையான குறியாக்கத்துடன் இந்த ரிலேக்கள் வழியாக இணையும். அழைப்பவர்கள் எங்கிருந்து இணைகிறார்கள் என்பதை ஒவ்வொரு ரிலேயும் காணும்.

## Bans

community-settings-no-matches = பொருத்தம் இல்லை.
community-settings-no-bans = இந்தச் சமூகத்தில் யாரும் தடை செய்யப்படவில்லை.
community-settings-select-all = அனைத்தையும் தேர்ந்தெடு ({ $count })
community-settings-deselect-all = அனைத்தையும் தேர்வுநீக்கு ({ $count })
community-settings-select-matches = பொருத்தங்களைத் தேர்ந்தெடு ({ $count })
community-settings-deselect-matches = பொருத்தங்களைத் தேர்வுநீக்கு ({ $count })
community-settings-bans-lede = தடை செய்யப்பட்ட உறுப்பினர் இந்தச் சமூகம் முழுவதும் ஒலியடக்கப்படுவார்; தடை நீக்கப்படும் வரை மீண்டும் சேர முடியாது.
community-settings-bans-count = { $max }-இல் { $count }
community-settings-unban-all = அனைவரின் தடையையும் நீக்கு
community-settings-unban = { $count } பேரின் தடையை நீக்கு
community-settings-unbanning = { $count } பேரின் தடையை நீக்குகிறது...
community-settings-selected = { $count ->
    [one] { $count } உறுப்பினர் தேர்ந்தெடுக்கப்பட்டார்
   *[other] { $count } உறுப்பினர்கள் தேர்ந்தெடுக்கப்பட்டனர்
}
community-settings-clear = அழி

## Audit Log

community-settings-audit-reading = இந்தச் சமூகத்தின் வரலாற்றைப் படிக்கிறது…
community-settings-audit-empty = இங்கே இன்னும் எதுவும் நடக்கவில்லை.
community-settings-show-more = மேலும் காட்டு
community-settings-audit-compacted = இந்தச் சாதனம் கடந்து வராத விசை சுழற்சிக்கு முந்தைய சில வரலாற்றை மீண்டும் படிக்க முடியாது.
community-settings-sync-report = ஒத்திசைவு அறிக்கை
community-settings-refresh = புதுப்பி
community-settings-audit-lede = இந்தச் சமூகத்தில் நடந்த ஒவ்வொரு மாற்றமும், அதைச் செய்தவரால் கையொப்பமிடப்பட்டது.

## The save bar

community-settings-saving-progress = சேமிக்கிறது { $percent }%
community-settings-saving = சேமிக்கிறது...
community-settings-save-before-closing = மூடும் முன் மாற்றங்களைச் சேமிக்கவும் அல்லது மீட்டமைக்கவும்
community-settings-unsaved = சேமிக்கப்படாத மாற்றங்கள் உள்ளன
community-settings-reset = மீட்டமை
community-settings-save = மாற்றங்களைச் சேமி

community-settings-unnamed = சமூகம்

## Sync Report

community-settings-report-reading = கட்டுப்பாட்டுத் தளத்தைப் படிக்கிறது…
community-settings-report-flagged = கவனிக்கத்தக்கவை
community-settings-report-full = முழு அறிக்கை
community-settings-report-lede = இந்தச் சாதனம் சமூகத்தை எப்படிப் படிக்கிறது. பதிப்புகளும் குறுகிய ID-களும் மட்டுமே, பகிர பாதுகாப்பானது.
community-settings-report-close = மூடு
community-settings-report-copy = அறிக்கையை நகலெடு

## Leaving or deleting a community

community-settings-not-deleted = நீக்கப்படவில்லை
community-settings-not-deleted-text = பெயர் பொருந்தவில்லை, எனவே எதுவும் மாற்றப்படவில்லை.
community-settings-delete-failed = நீக்க இயலவில்லை
community-settings-leave-failed = வெளியேற இயலவில்லை

## Relays

community-settings-auth-title = இந்த ரிலே AUTH பயன்படுத்துகிறது
community-settings-auth-text = AUTH ரிலேக்கள் ஒவ்வொரு ஆப்பையும் அதன் Nostr விசையால் உள்நுழையக் கேட்கும். Vector உங்களாக உள்நுழைகிறது; எனவே நீங்கள் இணையும் ஒவ்வொரு முறையும் ரிலே உங்கள் npub-ஐ இந்தச் சமூகத்துடன் இணைக்க முடியும். AUTH இல்லாமல், ரிலே இந்தச் சமூகத்தை Concord-இன் அநாமதேய விசைகள் மூலம் மட்டுமே காணும்.

    வேகமான இணைப்புகளுக்கும் அதிகத் தனியுரிமைக்கும் AUTH இல்லாத ரிலேக்களைப் பயன்படுத்தவும்.
community-settings-relays-max = அதிகபட்சம் { $max } ரிலேக்கள்.
community-settings-relays-checking = புதிய ரிலேக்களைச் சரிபார்க்கிறது
community-settings-relay-refused = இந்த ரிலேயால் சமூகத்தை ஹோஸ்ட் செய்ய முடியாது
community-settings-relay-cant-hold = { $relay } இந்தச் சமூகத்தைத் தாங்க முடியாது.
community-settings-move-title = இந்தச் சமூகம் நகரும் முன்
community-settings-move-text = { $cautions }<br><br>இருந்தாலும் நகர்த்தவா?
community-settings-move-anyway = இருந்தாலும் நகர்த்து
community-settings-moving = புதிய ரிலேக்களுக்கு நகர்கிறது
community-settings-moved = எல்லோரும் சமூகத்தைப் பின்தொடர்ந்து அதன் புதிய ரிலேக்களுக்கு வருவார்கள்
community-settings-moved-gaps = நகர்த்தப்பட்டது, சில இடைவெளிகளுடன்
community-settings-unban-failed = தடையை நீக்க இயலவில்லை
community-settings-report-copied = ஒத்திசைவு அறிக்கை நகலெடுக்கப்பட்டது
community-settings-report-unread = அறிக்கையைப் படிக்க முடியவில்லை.
community-settings-audit-unread = தணிக்கைப் பதிவைப் படிக்க முடியவில்லை.

## What could go wrong moving to these relays.

community-settings-caution-throttled = { $relays } குறுகிய சோதனை நிகழ்வுகளின் வெடிப்பை மெதுவாக்கின. வேக வரம்புள்ள ரிலேயில் உள்ள சமூகம் பரபரப்பாக இருக்கும்போது இடுகைகளை இழந்து ஒத்திசைவிலிருந்து விலகலாம்.
community-settings-caution-tor = { $count ->
    [one] { $relays } Tor வழியாக மட்டுமே அணுக முடியும். Standard அல்லது I2P வழியாக Vector பயன்படுத்தும் உறுப்பினர்களால் அதை அடைய முடியாது.
   *[other] { $relays } Tor வழியாக மட்டுமே அணுக முடியும். Standard அல்லது I2P வழியாக Vector பயன்படுத்தும் உறுப்பினர்களால் அவற்றை அடைய முடியாது.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } Tor வழியாக மட்டுமே அணுக முடியும். Standard அல்லது I2P வழியாக Vector பயன்படுத்தும் உறுப்பினர்களால் அதை அடைய முடியாது; வேறு ரிலே இல்லாததால் அவர்கள் இந்தச் சமூகத்தை இழப்பார்கள்.
   *[other] { $relays } Tor வழியாக மட்டுமே அணுக முடியும். Standard அல்லது I2P வழியாக Vector பயன்படுத்தும் உறுப்பினர்களால் அவற்றை அடைய முடியாது; வேறு ரிலே இல்லாததால் அவர்கள் இந்தச் சமூகத்தை இழப்பார்கள்.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } I2P வழியாக மட்டுமே அணுக முடியும். Standard அல்லது Tor வழியாக Vector பயன்படுத்தும் உறுப்பினர்களால் அதை அடைய முடியாது.
   *[other] { $relays } I2P வழியாக மட்டுமே அணுக முடியும். Standard அல்லது Tor வழியாக Vector பயன்படுத்தும் உறுப்பினர்களால் அவற்றை அடைய முடியாது.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } I2P வழியாக மட்டுமே அணுக முடியும். Standard அல்லது Tor வழியாக Vector பயன்படுத்தும் உறுப்பினர்களால் அதை அடைய முடியாது; வேறு ரிலே இல்லாததால் அவர்கள் இந்தச் சமூகத்தை இழப்பார்கள்.
   *[other] { $relays } I2P வழியாக மட்டுமே அணுக முடியும். Standard அல்லது Tor வழியாக Vector பயன்படுத்தும் உறுப்பினர்களால் அவற்றை அடைய முடியாது; வேறு ரிலே இல்லாததால் அவர்கள் இந்தச் சமூகத்தை இழப்பார்கள்.
}

## Changing a community's icon or banner

community-art-upload-stopped = பதிவேற்றம் நின்றுவிட்டது
community-art-icon-failed = ஐகானைப் புதுப்பிக்க இயலவில்லை
community-art-pick-icon = சமூக ஐகானைத் தேர்ந்தெடுக்கவும்
community-art-pick-image = படத்தைத் தேர்ந்தெடுக்கவும்
community-art-unreadable = அந்தப் படத்தைப் படிக்க முடியவில்லை
