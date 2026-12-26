### ta: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = இந்த லிங்குக்குப் பெயர் வையுங்கள்
invite-label-text = விருப்பம் இருந்தால் மட்டும். எந்த லிங்க் மூலம் சேர்ந்தார்கள் என்று தெரிய பெயர் உதவும் (எ.கா. “Reddit”, “Twitter”). வேண்டாமென்றால் காலியாக விடுங்கள்.
invite-label-create = லிங்கை உருவாக்கு
invite-label-placeholder = பெயர் (விருப்பம்)

## Progress

invite-creating = லிங்கை உருவாக்குகிறது...
invite-revoking = ரத்து செய்கிறது…
invite-privatizing = சமூகத்தைத் தனிப்பட்டதாக மாற்றுகிறது
invite-privatized = சமூகம் இப்போது தனிப்பட்டது
invite-privatize-failed = தனிப்பட்டதாக மாற்ற முடியவில்லை

## Making a community public or private through its links

invite-public-title = சமூகத்தைப் பொதுவாக மாற்றவா?
invite-public-text = அழைப்பு லிங்கை உருவாக்கினால் இந்தச் சமூகம் <b>பொதுச் சமூகம்</b> ஆகிவிடும்: லிங்க் உள்ள யாரும் சேரலாம். பிறகு எல்லா லிங்குகளையும் ரத்து செய்து மீண்டும் தனிப்பட்டதாக மாற்றலாம்.
invite-public-confirm = பொதுவாக மாற்று
invite-private-title = சமூகத்தைத் தனிப்பட்டதாக மாற்றவா?
invite-private-text = கடைசி அழைப்பு லிங்கை ரத்து செய்தால் இந்தச் சமூகம் மீண்டும் <b>தனிப்பட்டது</b> ஆகிவிடும். இதற்குச் சில வினாடிகள் ஆகலாம்.
invite-private-confirm = தனிப்பட்டதாக மாற்று

## Inviting people directly

invite-sending = { $count ->
    [one] { $count } நபரை அழைக்கிறது…
   *[other] { $count } பேரை அழைக்கிறது…
}
invite-sent = { $count ->
    [one] { $count } நபர் அழைக்கப்பட்டார்!
   *[other] { $count } பேர் அழைக்கப்பட்டனர்!
}
invite-partial = { $ok } பேர் அழைக்கப்பட்டனர், { $failed } பேரை அழைக்க முடியவில்லை.

## A community link's visibility tag

invite-public = பொது
invite-private = தனிப்பட்ட

## The invite screen

invite-public-tip = லிங்க் உள்ள யாரும் சேரலாம்
invite-private-tip = அழைப்பவர்கள் மட்டும், பொது லிங்குகள் இல்லை
invite-view-others = { $count ->
    [one] இன்னும் { $count } அழைப்பைப் பார்
   *[other] இன்னும் { $count } அழைப்புகளைப் பார்
}
invite-member-links = { $count ->
    [one] { $name } உருவாக்கிய { $count } அழைப்பு லிங்க் செயலில் உள்ளது
   *[other] { $name } உருவாக்கிய { $count } அழைப்பு லிங்குகள் செயலில் உள்ளன
}
invite-none-yet = செயலில் உள்ள லிங்குகள் இன்னும் இல்லை. நண்பர்களை அழைக்க ஒன்றை உருவாக்குங்கள்.
invite-none-own = நீங்கள் இன்னும் லிங்க் எதுவும் உருவாக்கவில்லை. நண்பர்களை அழைக்க ஒன்றை உருவாக்குங்கள்.
invite-links-title = அழைப்பு லிங்குகள்
invite-links-text = லிங்க் உள்ள யாரும் சேரலாம். மீண்டும் தனிப்பட்டதாக மாற்ற எல்லா லிங்குகளையும் ரத்து செய்யுங்கள்.
invite-link-unlabelled = அழைப்பு · { $tail }
invite-link-joins = { $count ->
    [one] இந்த லிங்க் மூலம் { $count } உறுப்பினர் சேர்ந்தார்
   *[other] இந்த லிங்க் மூலம் { $count } உறுப்பினர்கள் சேர்ந்தனர்
}
invite-copy-link = லிங்கை நகலெடு
invite-revoke-link = லிங்கை ரத்து செய்
invite-creating-short = உருவாக்குகிறது…
invite-create-link = அழைப்பு லிங்கை உருவாக்கு
invite-title = { $name } சமூகத்துக்கு அழை
invite-lead = உங்கள் சமூகத்துக்கு நண்பர்களை அழைத்து வாருங்கள்.
invite-direct-title = நேரடி அழைப்புகள்
invite-direct-text = அழைக்க வேண்டியவர்களைத் தேர்ந்தெடுங்கள், அல்லது புதியவரைச் சேர்க்க அவரின் npub-ஐ ஒட்டுங்கள்.
invite-send = { $count } பேரை அழை
invite-done = முடிந்தது
