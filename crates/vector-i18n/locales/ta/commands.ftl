### ta: machine-drafted, awaiting review by native speakers.

command-text-arg = { $colour } வண்ணத்தில் அனுப்ப வேண்டிய மெசேஜ்
command-message-arg = அதற்கு முன் என்ன சொல்ல வேண்டும்
command-rainbow = உங்கள் மெசேஜை வானவில் { $colours } நிறங்களில் அனுப்பு
command-gradient = ஒரு { $colour } நிறத்திலிருந்து இன்னொன்றுக்கு மாறும்படி மெசேஜை அனுப்பு
command-gradient-from = தொடங்கும் { $colour }: பெயர் அல்லது #hex
command-gradient-to = முடியும் { $colour }: பெயர் அல்லது #hex
command-colour = உங்கள் மெசேஜை ஒரே { $colour } நிறத்தில் அனுப்பு
command-colour-arg = அதன் { $colour }: பெயர் அல்லது #hex
command-time = ஒவ்வொருவருக்கும் அவரவர் ஊர் நேரத்தில் தெரியும் நேரம்
command-time-arg = ஆங்கிலத்தில் எழுதுங்கள்: “friday 8pm” அல்லது “in 2 hours” போல
command-face = உங்கள் மெசேஜில் { $face } சேர்
command-coinflip = காசு சுண்டு: தலையா பூவா
command-coinflip-heads = 🪙 காசு சுண்டியதில்: **தலை**
command-coinflip-tails = 🪙 காசு சுண்டியதில்: **பூ**
command-translate = மெசேஜை மொழிபெயர்த்து, அனுப்பும் முன் திருத்துங்கள்
command-translate-language = ஒரு மொழி அல்லது அதன் குறியீடு, உதாரணமாக “ja” அல்லது “German”
command-translate-text = எதை மொழிபெயர்க்க வேண்டும்
command-translate-unknown = /translate: “{ $language }” என்ற மொழிக்கு Vector-ஆல் மொழிபெயர்க்க முடியாது

## Argument errors

command-arg-too-long = “{ $name }” மிக நீளமாக உள்ளது (அதிகபட்சம் 1024 எழுத்துகள்)
command-arg-whole-number = “{ $name }” முழு எண்ணாக இருக்க வேண்டும்
command-arg-number = “{ $name }” எண்ணாக இருக்க வேண்டும்
command-arg-bool = “{ $name }” true அல்லது false ஆக இருக்க வேண்டும்
command-arg-user = “{ $name }” ஒரு பயனராக (npub) இருக்க வேண்டும்
command-arg-choice = “{ $name }” இவற்றில் ஒன்றாக இருக்க வேண்டும்: { $choices }
command-arg-colour = “{ $name }” ஒரு { $colour } பெயராகவோ #hex ஆகவோ இருக்க வேண்டும்
command-arg-missing = “{ $name }” தேவை, ஆனால் கொடுக்கப்படவில்லை
command-unclosed-quote = /{ $command } கட்டளையில் மேற்கோள் குறி மூடப்படவில்லை
command-error = /{ $command }: { $error }

## The picker

command-loading-bots = { $count ->
    [one] { $count } பாட் ஏற்றப்படுகிறது…
   *[other] { $count } பாட்கள் ஏற்றப்படுகின்றன…
}
command-finding-bots = பாட்களைத் தேடுகிறது…
command-recent = சமீபத்தில் பயன்படுத்தியவை
command-checking-updates = புதுப்பிப்புகளைச் சரிபார்க்கிறது...
command-using = <bot>{ $bot }</bot> பாட்டின் <b>{ $command }</b> கட்டளையைப் பயன்படுத்துகிறீர்கள்
