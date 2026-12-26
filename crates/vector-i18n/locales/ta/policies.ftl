### ta: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = மென்மையானது
    .desc = ஒரே மெசேஜில் இரண்டு முறை வந்தால் மட்டுமே எச்சரிக்கும், குறைந்த உறுதியுடன்.
policies-balanced = நடுநிலை
    .desc = ஒரு முறை வந்தாலே போதும், இந்த டெம்ப்ளேட்டின் வழக்கமான உறுதியுடன்.
policies-strict = கடுமையானது
    .desc = ஒரு முறை வந்தாலே போதும், அதிக உறுதியுடன்.
policies-sensitivity = கடுமை அளவு
policies-sensitivity-intro = ஒரு நிபந்தனை செயல்பட எவ்வளவு தேவை, முடிவு எவ்வளவு உறுதியானது என்பதை இது தீர்மானிக்கும்.
policies-sensitivity-relaxed = மென்மையானது: ஒரே மெசேஜில் இரண்டு முறை, குறைந்த உறுதியுடன்.
policies-sensitivity-balanced = நடுநிலை: ஒரு முறை, டெம்ப்ளேட்டின் வழக்கமான உறுதியுடன்.
policies-sensitivity-strict = கடுமையானது: ஒரு முறை, அதிக உறுதியுடன்.

## Why a policy can't be previewed yet

policies-not-ready = இந்த விதி இன்னும் தயாராகவில்லை.
policies-no-rules = முன்னோட்டம் பார்க்க, முதலில் குறைந்தது ஒரு நிபந்தனையைச் சேருங்கள்.
policies-no-domains = உங்கள் நிபந்தனை ஒன்றில் டொமைன் எதுவும் இல்லை.
policies-no-words = உங்கள் நிபந்தனை ஒன்றில் வார்த்தை எதுவும் இல்லை.
policies-invalid = இந்த விதி சரியாக இல்லை.
policies-save-failed = விதியைச் சேமிக்க முடியவில்லை

## The policy list

policies-builtin = Vector-இன் இயல்புநிலை விதி
policies-builtin-running = ரெய்டுகளைக் கண்காணிக்கிறது · இயங்குகிறது
policies-builtin-replaced = இதற்குப் பதில் கீழே உள்ள உங்கள் பதிப்பு இயங்குகிறது.
policies-inspect = நிபந்தனைகளைப் பார்
policies-active = { $count ->
    [one] { $count } நிபந்தனை · ஆன்
   *[other] { $count } நிபந்தனைகள் · ஆன்
}
policies-paused = { $count ->
    [one] { $count } நிபந்தனை · நிறுத்தியுள்ளது
   *[other] { $count } நிபந்தனைகள் · நிறுத்தியுள்ளது
}
policies-not-running = இயங்கவில்லை: { $reason }
policies-not-running-invalid = இயங்கவில்லை: சரியாக இல்லை

## Templates and the editor

policies-templates = டெம்ப்ளேட்டிலிருந்து தொடங்கு
policies-catches = பிடிப்பது: { $example }
policies-after-another = வேறொரு நிபந்தனை செயல்பட்ட பிறகு மட்டும்
policies-no-channels = இந்தச் சமூகத்தில் சேனல்கள் இல்லை.
policies-loading-channels = சேனல்களை ஏற்றுகிறது…
policies-words-placeholder = ஒரு வரிக்கு ஒரு வார்த்தை
policies-spoiler-placeholder = ஸ்பாய்லர் ஃபில்டர்

## The preview

policies-preview-failed = இன்னும் தயாராகவில்லை: { $reason }
policies-preview-head = இது இருந்திருந்தால், கடந்த 7 நாட்களில் { $count ->
    [one] <b>{ $count }</b> உறுப்பினர்
   *[other] <b>{ $count }</b> உறுப்பினர்கள்
} பிடிபட்டிருப்பார்கள், { $cited ->
    [one] <b>{ $cited }</b> மெசேஜ்
   *[other] <b>{ $cited }</b> மெசேஜ்கள்
} ஆதாரமாகக் காட்டப்பட்டிருக்கும்.
policies-preview-nothing = { $count ->
    [one] { $count } மெசேஜில் சோதித்தோம், எதுவும் சிக்கவில்லை. பொதுவாக இது நல்ல விஷயம்தான், ஆனால் இந்த நிபந்தனை சரியாக வேலை செய்கிறதா என்று முன்னோட்டம் சொல்ல முடியாது. யாராவது பயன்படுத்தியதாக உங்களுக்குத் தெரிந்த வார்த்தையைப் போட்டுப் பாருங்கள்.
   *[other] { $count } மெசேஜ்களில் சோதித்தோம், எதுவும் சிக்கவில்லை. பொதுவாக இது நல்ல விஷயம்தான், ஆனால் இந்த நிபந்தனை சரியாக வேலை செய்கிறதா என்று முன்னோட்டம் சொல்ல முடியாது. யாராவது பயன்படுத்தியதாக உங்களுக்குத் தெரிந்த வார்த்தையைப் போட்டுப் பாருங்கள்.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } மெசேஜ்)
   *[other] { $name } ({ $count } மெசேஜ்கள்)
}
policies-shielded = { $count ->
    [one] நம்பகமான { $count } உறுப்பினரும் இதில் சிக்கினார், நம்பகமானவர் என்பதால் மட்டுமே தப்பித்தார்: { $names }. இது ரெய்டு செய்பவர்களுக்கானது என்றால், சாதாரணப் பேச்சையும் பிடிக்கிறது.
   *[other] நம்பகமான { $count } உறுப்பினர்களும் இதில் சிக்கினர், நம்பகமானவர்கள் என்பதால் மட்டுமே தப்பித்தனர்: { $names }. இது ரெய்டு செய்பவர்களுக்கானது என்றால், சாதாரணப் பேச்சையும் பிடிக்கிறது.
}
policies-unchecked = இங்கே சரிபார்க்கப்படவில்லை: { $rules }
policies-suspected = { $score } · சந்தேகம்
policies-provable = { $score } · ஆதாரம் உண்டு
policies-checking = பழைய மெசேஜ்களில் சோதிக்கிறது…
policies-preview = பழைய மெசேஜ்களில் முன்னோட்டம்
policies-enable = இந்த விதியை ஆன் செய்
policies-preview-first = ஆன் செய்வதற்கு முன் முன்னோட்டம் பார்
