### ta: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = இந்த இணைப்புக்கு லேபிள் இடுங்கள்
invite-label-text = விருப்பத்துக்குரியது. மக்கள் எந்த இணைப்பு வழியாகச் சேர்கிறார்கள் என்பதை லேபிள் காட்டும் (எ.கா. "Reddit", "Twitter"). தவிர்க்க காலியாக விடவும்.
invite-label-create = இணைப்பை உருவாக்கு
invite-label-placeholder = லேபிள் (விருப்பம்)

## Progress

invite-creating = இணைப்பை உருவாக்குகிறது...
invite-revoking = ரத்து செய்கிறது…
invite-privatizing = சமூகத்தைத் தனியாராக்குகிறது
invite-privatized = சமூகம் இப்போது தனியார்
invite-privatize-failed = தனியாராக்க இயலவில்லை

## Making a community public or private through its links

invite-public-title = சமூகத்தைப் பொதுவாக்கவா?
invite-public-text = அழைப்பு இணைப்பை உருவாக்கினால் இந்தச் சமூகம் <b>பொதுவாகும்</b>: இணைப்பு உள்ள எவரும் சேரலாம். எல்லா இணைப்புகளையும் ரத்து செய்து பின்னர் மீண்டும் தனியாராக்கலாம்.
invite-public-confirm = பொதுவாக்கு
invite-private-title = சமூகத்தைத் தனியாராக்கவா?
invite-private-text = கடைசி அழைப்பு இணைப்பை ரத்து செய்தால் இந்தச் சமூகம் மீண்டும் <b>தனியாராகும்</b>. இதற்குச் சில வினாடிகள் ஆகலாம்.
invite-private-confirm = தனியாராக்கு

## Inviting people directly

invite-sending = { $count ->
    [one] { $count } நபரை அழைக்கிறது…
   *[other] { $count } பேரை அழைக்கிறது…
}
invite-sent = { $count ->
    [one] { $count } நபர் அழைக்கப்பட்டார்!
   *[other] { $count } பேர் அழைக்கப்பட்டனர்!
}
invite-partial = { $ok } பேர் அழைக்கப்பட்டனர், { $failed } தோல்வி.

## A community link's visibility tag

invite-public = பொது
invite-private = தனியார்

## The invite screen

invite-public-tip = இணைப்பு உள்ள எவரும் சேரலாம்
invite-private-tip = அழைப்பு மட்டும் — பொது இணைப்புகள் இல்லை
invite-view-others = { $count ->
    [one] மற்றொரு { $count } அழைப்பைக் காண்
   *[other] மற்ற { $count } அழைப்புகளைக் காண்
}
invite-member-links = { $count ->
    [one] { $name } பெயரில் { $count } செயலில் உள்ள அழைப்பு இணைப்பு உள்ளது
   *[other] { $name } பெயரில் { $count } செயலில் உள்ள அழைப்பு இணைப்புகள் உள்ளன
}
invite-none-yet = செயலில் உள்ள இணைப்புகள் இன்னும் இல்லை. அழைக்கத் தொடங்க ஒன்றை உருவாக்கவும்.
invite-none-own = உங்களுக்கென இணைப்புகள் இன்னும் இல்லை. அழைக்கத் தொடங்க ஒன்றை உருவாக்கவும்.
invite-links-title = அழைப்பு இணைப்புகள்
invite-links-text = இணைப்பு உள்ள எவரும் சேரலாம். மீண்டும் தனியாராக எல்லா இணைப்புகளையும் ரத்து செய்யவும்.
invite-link-unlabelled = அழைப்பு · { $tail }
invite-link-joins = { $count ->
    [one] { $count } உறுப்பினர் இந்த இணைப்பு வழியாகச் சேர்ந்தார்
   *[other] { $count } உறுப்பினர்கள் இந்த இணைப்பு வழியாகச் சேர்ந்தனர்
}
invite-copy-link = இணைப்பை நகலெடு
invite-revoke-link = இணைப்பை ரத்து செய்
invite-creating-short = உருவாக்குகிறது…
invite-create-link = அழைப்பு இணைப்பை உருவாக்கு
invite-title = { $name } சமூகத்துக்கு அழை
invite-lead = மக்களை உங்கள் சமூகத்துக்குள் கொண்டுவாருங்கள்.
invite-direct-title = நேரடி அழைப்புகள்
invite-direct-text = அழைக்க தொடர்புகளைத் தேர்ந்தெடுக்கவும், அல்லது புதியவரைச் சேர்க்க npub-ஐ ஒட்டவும்.
invite-send = { $count } பேரை அழை
invite-done = முடிந்தது
