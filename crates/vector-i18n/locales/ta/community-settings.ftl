### ta: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = மேலோட்டம்
community-settings-page-relays = ரிலேக்கள்
community-settings-page-roles = ரோல்கள்
community-settings-page-bans = தடைகள்
community-settings-page-audit = ஆடிட் லாக்

## Sections

community-settings-section-identity = ஐகான் & பெயர்
    .keys = ஐகான் அவதார் லோகோ படம் பெயர் icon avatar logo picture image name title rename
community-settings-section-banner = பேனர்
    .keys = பேனர் அட்டை தலைப்பு பின்னணி படம் banner cover header art background picture image
community-settings-section-description = விளக்கம்
    .keys = விளக்கம் பற்றி சுருக்கம் description about bio summary
community-settings-section-system-messages = சிஸ்டம் மெசேஜ்கள்
    .keys = சிஸ்டம் மெசேஜ்கள் சேர்ந்தார் வெளியேறினார் வரவேற்பு சேனல் system messages join leave joined left welcome channel
community-settings-section-landing-channel = தொடக்கச் சேனல்
    .keys = தொடக்கம் சேனல் முதல் புதிய உறுப்பினர்கள் விதிகள் வரவேற்பு சரிபார்ப்பு landing channel first start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = ஹோஸ்டிங் ரிலேக்கள்
    .keys = ரிலேக்கள் சர்வர்கள் ஹோஸ்டிங் நெட்வொர்க் nostr relays servers hosting network
community-settings-section-voice-relays = குரல் ரிலேக்கள்
    .keys = குரல் ரிலேக்கள் அழைப்புகள் ஆடியோ voice relays iroh calls audio
community-settings-section-ban-list = தடை செய்யப்பட்ட உறுப்பினர்கள்
    .keys = தடை தடையை நீக்கு bans banned unban blocked removed
community-settings-section-audit-list = ஆடிட் லாக்
    .keys = தணிக்கை பதிவு வரலாறு மாற்றங்கள் செயல்கள் யார் எப்போது audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = இது ரிலே முகவரி அல்ல.
community-settings-relay-scheme = wss:// பயன்படுத்தவும். .onion அல்லது .i2p முகவரி என்றால் ws:// பயன்படுத்தலாம்.
community-settings-relay-listed = அந்த ரிலே ஏற்கனவே பட்டியலில் உள்ளது.
community-settings-voice-relay-scheme = குரல் ரிலேயின் முகவரி https:// என்று தொடங்க வேண்டும்.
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
community-settings-icon-hint = ஐகான் பக்கப்பட்டியிலும் ஒவ்வொரு அழைப்பிலும் தெரியும். சதுரமான படங்கள் நன்றாக இருக்கும்.
community-settings-description-hint = இந்தச் சமூகம் எதைப் பற்றியது
community-settings-system-messages = சேர்ந்தார், வெளியேறினார் மெசேஜ்கள்
community-settings-system-messages-hint = தனிப்பட்ட சேனலில், அதைப் படிக்க முடிந்த உறுப்பினர்களுக்கு மட்டுமே அவை தெரியும்.
community-settings-landing = புதிய உறுப்பினர்கள் எங்கே தொடங்குவார்கள்
community-settings-landing-hint = சேர்ந்ததும் முதலில் இது திறக்கும், அவர்கள் வேறு சேனலைத் தேர்ந்தெடுக்கும் வரை.
community-settings-landing-first = அவர்களால் படிக்க முடிந்த முதல் சேனல்
community-settings-system-messages-off = ஆஃப்

## Relays

community-settings-auth-tip = AUTH என்றால் என்ன
community-settings-add = சேர்
community-settings-no-relays = இந்தச் சமூகத்துக்கு ரிலேக்கள் எதுவும் பதிவாகவில்லை.
community-settings-iroh-relays = n0 நடத்தும் iroh-இன் பொது ரிலேக்கள் பயன்படுத்தப்படுகின்றன.
community-settings-learn-more = மேலும் தெரிந்துகொள்ள
community-settings-relays-lede = இந்தச் சமூகத்தின் எல்லா மெசேஜ்களும் சேனல்களும் உறுப்பினர் பட்டியல்களும் எண்டு-டு-எண்டு என்கிரிப்ட் செய்யப்பட்டு இந்த ரிலேக்களில் இருக்கும்.
community-settings-relays-hint = யாரும் மாறுவதற்கு முன்பே புதிய ரிலே சோதிக்கப்பட்டு, சமூகத்தின் பழைய மெசேஜ்கள் எல்லாம் அதற்குக் கொடுக்கப்படும். எல்லோரும் எங்கே போனார்கள் என்பதைப் பழைய ரிலேக்கள் உறுப்பினர்களுக்குச் சொல்லும்.
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = குரல் சேனல்கள் எண்டு-டு-எண்டு என்கிரிப்ட் செய்யப்பட்டு இந்த ரிலேக்கள் வழியாக இணைகின்றன. அழைப்பவர்கள் எங்கிருந்து இணைகிறார்கள் என்பது ஒவ்வொரு ரிலேக்கும் தெரியும்.

## Bans

community-settings-no-matches = எதுவும் கிடைக்கவில்லை.
community-settings-no-bans = இந்தச் சமூகத்தில் யாரும் தடை செய்யப்படவில்லை.
community-settings-select-all = அனைத்தையும் தேர்ந்தெடு ({ $count })
community-settings-deselect-all = அனைத்தையும் தேர்வுநீக்கு ({ $count })
community-settings-select-matches = கிடைத்தவற்றைத் தேர்ந்தெடு ({ $count })
community-settings-deselect-matches = கிடைத்தவற்றைத் தேர்வுநீக்கு ({ $count })
community-settings-bans-lede = தடை செய்யப்பட்டவர் இந்தச் சமூகத்தில் எங்கும் பேச முடியாது. தடை நீங்கும் வரை மீண்டும் சேரவும் முடியாது.
community-settings-bans-count = { $max }-இல் { $count }
community-settings-unban-all = அனைவரின் தடையையும் நீக்கு
community-settings-unban = { $count } பேரின் தடையை நீக்கு
community-settings-unbanning = { $count } பேரின் தடையை நீக்குகிறது...
community-settings-selected = { $count ->
    [one] { $count } உறுப்பினர் தேர்ந்தெடுக்கப்பட்டார்
   *[other] { $count } உறுப்பினர்கள் தேர்ந்தெடுக்கப்பட்டனர்
}
community-settings-clear = நீக்கு

## Audit Log

community-settings-audit-reading = இந்தச் சமூகத்தின் வரலாற்றைப் படிக்கிறது…
community-settings-audit-empty = இங்கே இன்னும் எதுவும் நடக்கவில்லை.
community-settings-show-more = மேலும் காட்டு
community-settings-audit-compacted = இந்தச் சாதனம் வருவதற்கு முன் கீகள் மாறியதால், அதற்கு முந்தைய சில வரலாற்றைப் படிக்க முடியாது.
community-settings-sync-report = ஒத்திசைவு அறிக்கை
community-settings-refresh = புதுப்பி
community-settings-audit-lede = இந்தச் சமூகத்தில் நடந்த ஒவ்வொரு மாற்றமும், அதைச் செய்தவரின் கையொப்பத்துடன்.

## The save bar

community-settings-saving-progress = சேமிக்கிறது { $percent }%
community-settings-saving = சேமிக்கிறது...
community-settings-save-before-closing = மூடுவதற்கு முன் மாற்றங்களைச் சேமிக்கவும் அல்லது பழையபடி மாற்றவும்
community-settings-unsaved = நீங்கள் சேமிக்காத மாற்றங்கள் உள்ளன
community-settings-reset = பழையபடி மாற்று
community-settings-save = மாற்றங்களைச் சேமி

community-settings-unnamed = சமூகம்

## Sync Report

community-settings-report-reading = கண்ட்ரோல் பிளேனைப் படிக்கிறது…
community-settings-report-flagged = கவனிக்க வேண்டியவை
community-settings-report-full = முழு அறிக்கை
community-settings-report-lede = இந்தச் சாதனத்துக்குச் சமூகம் எப்படித் தெரிகிறது. பதிப்புகளும் சுருக்கமான ஐடிகளும் மட்டுமே உள்ளன, தயங்காமல் பகிரலாம்.
community-settings-report-close = மூடு
community-settings-report-copy = அறிக்கையை நகலெடு

## Leaving or deleting a community

community-settings-not-deleted = நீக்கப்படவில்லை
community-settings-not-deleted-text = பெயர் பொருந்தவில்லை, அதனால் எதுவும் மாறவில்லை.
community-settings-delete-failed = நீக்க முடியவில்லை
community-settings-leave-failed = வெளியேற முடியவில்லை

## Relays

community-settings-auth-title = இந்த ரிலே AUTH பயன்படுத்துகிறது
community-settings-auth-text = AUTH ரிலேக்கள் ஒவ்வொரு ஆப்பையும் அதன் Nostr கீயுடன் உள்நுழையச் சொல்லும். Vector உங்கள் கணக்கில் உள்நுழைவதால், நீங்கள் இணையும் ஒவ்வொரு முறையும் உங்கள் npub இந்தச் சமூகத்தைச் சேர்ந்தது என்று ரிலேக்குத் தெரியும். AUTH இல்லாவிட்டால், Concord-இன் அடையாளம் தெரியாத கீகள் மட்டுமே ரிலேக்குத் தெரியும்.

    வேகமான இணைப்புகளுக்கும் அதிகத் தனியுரிமைக்கும் AUTH இல்லாத ரிலேக்களைப் பயன்படுத்தவும்.
community-settings-relays-max = அதிகபட்சம் { $max } ரிலேக்கள்.
community-settings-relays-checking = புதிய ரிலேக்களைச் சரிபார்க்கிறது
community-settings-relay-refused = இந்த ரிலேயில் சமூகத்தை வைக்க முடியாது
community-settings-relay-cant-hold = { $relay } ரிலேயில் இந்தச் சமூகத்தை வைக்க முடியாது.
community-settings-move-title = இந்தச் சமூகம் மாறுவதற்கு முன்
community-settings-move-text = { $cautions }<br><br>இருந்தாலும் மாற்றவா?
community-settings-move-anyway = இருந்தாலும் மாற்று
community-settings-moving = புதிய ரிலேக்களுக்கு மாறுகிறது
community-settings-moved = சமூகத்துடன் சேர்ந்து எல்லோரும் புதிய ரிலேக்களுக்கு வந்துவிடுவார்கள்
community-settings-moved-gaps = மாறியது, ஆனால் சில விடுபட்டுள்ளன
community-settings-unban-failed = தடையை நீக்க முடியவில்லை
community-settings-report-copied = ஒத்திசைவு அறிக்கை நகலெடுக்கப்பட்டது
community-settings-report-unread = அறிக்கையைப் படிக்க முடியவில்லை.
community-settings-audit-unread = ஆடிட் லாகைப் படிக்க முடியவில்லை.

## What could go wrong moving to these relays.

community-settings-caution-throttled = சோதனைக்காக வேகமாக அனுப்பியபோது { $relays } மெதுவாகிவிட்டது. இப்படி வேக வரம்பு உள்ள ரிலேயில் இருக்கும் சமூகம், பரபரப்பான நேரத்தில் போஸ்ட்களை இழக்கலாம், ஒத்திசைவும் தவறலாம்.
community-settings-caution-tor = { $count ->
    [one] { $relays } ரிலேயை Tor வழியாக மட்டுமே அணுக முடியும். வழக்கமான இணைப்பு அல்லது I2P பயன்படுத்தும் உறுப்பினர்களால் அதை அணுக முடியாது.
   *[other] { $relays } ரிலேக்களை Tor வழியாக மட்டுமே அணுக முடியும். வழக்கமான இணைப்பு அல்லது I2P பயன்படுத்தும் உறுப்பினர்களால் அவற்றை அணுக முடியாது.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } ரிலேயை Tor வழியாக மட்டுமே அணுக முடியும். வழக்கமான இணைப்பு அல்லது I2P பயன்படுத்தும் உறுப்பினர்களால் அதை அணுக முடியாது. வேறு ரிலேயும் இல்லாததால் அவர்கள் இந்தச் சமூகத்தை இழந்துவிடுவார்கள்.
   *[other] { $relays } ரிலேக்களை Tor வழியாக மட்டுமே அணுக முடியும். வழக்கமான இணைப்பு அல்லது I2P பயன்படுத்தும் உறுப்பினர்களால் அவற்றை அணுக முடியாது. வேறு ரிலேயும் இல்லாததால் அவர்கள் இந்தச் சமூகத்தை இழந்துவிடுவார்கள்.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } ரிலேயை I2P வழியாக மட்டுமே அணுக முடியும். வழக்கமான இணைப்பு அல்லது Tor பயன்படுத்தும் உறுப்பினர்களால் அதை அணுக முடியாது.
   *[other] { $relays } ரிலேக்களை I2P வழியாக மட்டுமே அணுக முடியும். வழக்கமான இணைப்பு அல்லது Tor பயன்படுத்தும் உறுப்பினர்களால் அவற்றை அணுக முடியாது.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } ரிலேயை I2P வழியாக மட்டுமே அணுக முடியும். வழக்கமான இணைப்பு அல்லது Tor பயன்படுத்தும் உறுப்பினர்களால் அதை அணுக முடியாது. வேறு ரிலேயும் இல்லாததால் அவர்கள் இந்தச் சமூகத்தை இழந்துவிடுவார்கள்.
   *[other] { $relays } ரிலேக்களை I2P வழியாக மட்டுமே அணுக முடியும். வழக்கமான இணைப்பு அல்லது Tor பயன்படுத்தும் உறுப்பினர்களால் அவற்றை அணுக முடியாது. வேறு ரிலேயும் இல்லாததால் அவர்கள் இந்தச் சமூகத்தை இழந்துவிடுவார்கள்.
}

## Changing a community's icon or banner

community-art-upload-stopped = பதிவேற்றம் நின்றுவிட்டது
community-art-icon-failed = ஐகானை மாற்ற முடியவில்லை
community-art-pick-icon = சமூக ஐகானைத் தேர்ந்தெடுங்கள்
community-art-pick-image = படத்தைத் தேர்ந்தெடுங்கள்
community-art-unreadable = அந்தப் படத்தைப் படிக்க முடியவில்லை
