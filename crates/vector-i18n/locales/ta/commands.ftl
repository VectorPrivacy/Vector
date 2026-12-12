### ta: machine-drafted, awaiting review by native speakers.

command-text-arg = வண்ணமாக்க வேண்டிய செய்தி
command-message-arg = அதற்கு முன் சொல்ல வேண்டியது
command-rainbow = உங்கள் செய்தியை வானவில் வண்ணங்களில் அனுப்பு
command-gradient = உங்கள் செய்தியை ஒரு வண்ணத்திலிருந்து மற்றொன்றுக்கு மாற்றி அனுப்பு
command-gradient-from = தொடங்கும் வண்ணம்: பெயர் அல்லது #hex
command-gradient-to = முடியும் வண்ணம்: பெயர் அல்லது #hex
command-colour = உங்கள் செய்தியை ஒரே வண்ணத்தில் அனுப்பு
command-colour-arg = அதன் வண்ணம்: பெயர் அல்லது #hex
command-time = ஒவ்வொருவரும் தங்கள் நேர மண்டலத்தில் காணும் நேரம்
command-time-arg = “friday 8pm” அல்லது “in 2 hours” போல
command-face = உங்கள் செய்தியில் { $face } சேர்
command-coinflip = நாணயம் சுண்டு: தலை அல்லது பூ
command-coinflip-heads = 🪙 நாணயம் சுண்டல்: **தலை**
command-coinflip-tails = 🪙 நாணயம் சுண்டல்: **பூ**

## Argument errors

command-arg-too-long = "{ $name }" மிக நீளமாக உள்ளது (அதிகபட்சம் 1024 எழுத்துகள்)
command-arg-whole-number = "{ $name }" முழு எண்ணாக இருக்க வேண்டும்
command-arg-number = "{ $name }" எண்ணாக இருக்க வேண்டும்
command-arg-bool = "{ $name }" true அல்லது false ஆக இருக்க வேண்டும்
command-arg-user = "{ $name }" ஒரு பயனராக (npub) இருக்க வேண்டும்
command-arg-choice = "{ $name }" இவற்றில் ஒன்றாக இருக்க வேண்டும்: { $choices }
command-arg-colour = "{ $name }" ஒரு வண்ணப் பெயர் அல்லது #hex ஆக இருக்க வேண்டும்
command-arg-missing = தேவையான மதிப்புரு "{ $name }" இல்லை
command-unclosed-quote = /{ $command }-இல் மேற்கோள் மூடப்படவில்லை
command-error = /{ $command }: { $error }

## The picker

command-loading-bots = { $count ->
    [one] { $count } போட் ஏற்றப்படுகிறது…
   *[other] { $count } போட்கள் ஏற்றப்படுகின்றன…
}
command-finding-bots = போட்களைத் தேடுகிறது…
command-recent = சமீபத்தில் பயன்படுத்தியவை
command-checking-updates = புதுப்பிப்புகளைச் சரிபார்க்கிறது
command-using = <bot>{ $bot }</bot> உடன் <b>{ $command }</b> பயன்படுத்துகிறீர்கள்
