### ta: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = தளர்வு
    .desc = ஏதேனும் சொல்லும் முன் ஒரே செய்தியில் இரண்டு பொருத்தங்கள், குறைந்த நம்பிக்கையுடன்.
policies-balanced = சமநிலை
    .desc = ஒரு பொருத்தம் போதும், இந்த வார்ப்புருவின் சொந்த நம்பிக்கை அளவில்.
policies-strict = கடுமை
    .desc = ஒரு பொருத்தம் போதும், அதிக நம்பிக்கையுடன்.
policies-sensitivity = உணர்திறன்
policies-sensitivity-intro = ஒரு விதியைத் தூண்ட எவ்வளவு தேவை என்பதையும், முடிவு எவ்வளவு நம்பகமானது என்பதையும் உணர்திறன் தீர்மானிக்கிறது.
policies-sensitivity-relaxed = தளர்வு: ஒரே செய்தியில் இரண்டு பொருத்தங்கள், குறைந்த நம்பிக்கையுடன்.
policies-sensitivity-balanced = சமநிலை: ஒரு பொருத்தம், வார்ப்புருவின் சொந்த நம்பிக்கை அளவில்.
policies-sensitivity-strict = கடுமை: ஒரு பொருத்தம், அதிக நம்பிக்கையுடன்.

## Why a policy can't be previewed yet

policies-not-ready = இந்தக் கொள்கை இன்னும் தயாராகவில்லை.
policies-no-rules = முன்னோட்டத்துக்கு முன் குறைந்தது ஒரு விதியைச் சேர்க்கவும்.
policies-no-domains = உங்கள் விதிகளில் ஒன்றில் டொமைன்கள் இல்லை.
policies-no-words = உங்கள் விதிகளில் ஒன்றில் சொற்கள் இல்லை.
policies-invalid = இந்தக் கொள்கை செல்லாதது.
policies-save-failed = கொள்கையைச் சேமிக்க இயலவில்லை

## The policy list

policies-builtin = Vector-இன் இயல்புநிலைகள்
policies-builtin-running = ரெய்டு அலைகளைக் கண்காணிக்கிறது · இயங்குகிறது
policies-builtin-replaced = கீழே உள்ள உங்கள் சொந்தப் பதிப்பால் மாற்றப்பட்டது.
policies-inspect = விதிகளைப் பார்
policies-active = { $count ->
    [one] { $count } விதி · செயலில்
   *[other] { $count } விதிகள் · செயலில்
}
policies-paused = { $count ->
    [one] { $count } விதி · இடைநிறுத்தம்
   *[other] { $count } விதிகள் · இடைநிறுத்தம்
}
policies-not-running = இயங்கவில்லை: { $reason }
policies-not-running-invalid = இயங்கவில்லை: செல்லாதது

## Templates and the editor

policies-templates = வார்ப்புருவிலிருந்து தொடங்கு
policies-catches = பிடிப்பது: { $example }
policies-after-another = வேறொரு விதி தூண்டிய பிறகு மட்டும்
policies-no-channels = இந்தச் சமூகத்தில் சேனல்கள் இல்லை.
policies-loading-channels = சேனல்களை ஏற்றுகிறது…
policies-words-placeholder = ஒரு வரிக்கு ஒரு சொல்
policies-spoiler-placeholder = ஸ்பாய்லர் வடிகட்டி

## The preview

policies-preview-failed = தயாரில்லை: { $reason }
policies-preview-head = கடந்த 7 நாட்களில் இது { $count ->
    [one] <b>{ $count }</b> உறுப்பினரைக்
   *[other] <b>{ $count }</b> உறுப்பினர்களைக்
} குறித்திருக்கும், { $cited ->
    [one] <b>{ $cited }</b> செய்தியை
   *[other] <b>{ $cited }</b> செய்திகளை
} மேற்கோள் காட்டியிருக்கும்.
policies-preview-nothing = { $count ->
    [one] { $count } செய்தியுடன் சரிபார்க்கப்பட்டது; எதுவும் இந்த விதியைத் தூண்டவில்லை. பொதுவாக நல்ல செய்தி, ஆனால் விதி வேலை செய்கிறதா என்பதை முன்னோட்டத்தால் சொல்ல முடியாது என்றும் பொருள். யாரோ பயன்படுத்தியதாக உங்களுக்குத் தெரிந்த சொல்லை முயலவும்.
   *[other] { $count } செய்திகளுடன் சரிபார்க்கப்பட்டது; எதுவும் இந்த விதியைத் தூண்டவில்லை. பொதுவாக நல்ல செய்தி, ஆனால் விதி வேலை செய்கிறதா என்பதை முன்னோட்டத்தால் சொல்ல முடியாது என்றும் பொருள். யாரோ பயன்படுத்தியதாக உங்களுக்குத் தெரிந்த சொல்லை முயலவும்.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } செய்தி)
   *[other] { $name } ({ $count } செய்திகள்)
}
policies-shielded = { $count ->
    [one] { $count } நம்பகமான உறுப்பினரும் இந்த விதிக்குப் பொருந்தினார்; அவரது நிலை மட்டுமே அவரைக் காப்பாற்றியது: { $names }. இந்த விதி ரெய்டு செய்பவர்களுக்கானது என்றால், இது சாதாரண உரையாடலையும் பிடிக்கிறது.
   *[other] { $count } நம்பகமான உறுப்பினர்களும் இந்த விதிக்குப் பொருந்தினர்; அவர்களின் நிலை மட்டுமே அவர்களைக் காப்பாற்றியது: { $names }. இந்த விதி ரெய்டு செய்பவர்களுக்கானது என்றால், இது சாதாரண உரையாடலையும் பிடிக்கிறது.
}
policies-unchecked = இங்கே சரிபார்க்கப்படவில்லை: { $rules }
policies-suspected = { $score } · சந்தேகம்
policies-provable = { $score } · நிரூபிக்கத்தக்கது
policies-checking = உண்மையான வரலாற்றைச் சரிபார்க்கிறது…
policies-preview = உண்மையான வரலாற்றில் முன்னோட்டம்
policies-enable = இந்தக் கொள்கையை இயக்கு
policies-preview-first = இயக்கும் முன் முன்னோட்டம் பார்
