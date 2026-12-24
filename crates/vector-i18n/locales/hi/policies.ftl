### hi: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = हल्की
    .desc = एक मैसेज में दो चीज़ें मिलने पर ही कुछ कहता है, और कम भरोसे के साथ।
policies-balanced = सामान्य
    .desc = एक चीज़ मिलना काफ़ी है, भरोसा उतना ही जितना इस टेम्पलेट में तय है।
policies-strict = सख्त
    .desc = एक चीज़ मिलना काफ़ी है, और ज़्यादा भरोसे के साथ।
policies-sensitivity = सख्ती
policies-sensitivity-intro = सख्ती से तय होता है कि कोई शर्त कितने में लागू होगी, और नतीजे पर कितना भरोसा किया जाएगा।
policies-sensitivity-relaxed = हल्की: एक मैसेज में दो चीज़ें मिलने पर, कम भरोसे के साथ।
policies-sensitivity-balanced = सामान्य: एक चीज़ मिलने पर, टेम्पलेट में तय भरोसे के साथ।
policies-sensitivity-strict = सख्त: एक चीज़ मिलने पर, ज़्यादा भरोसे के साथ।

## Why a policy can't be previewed yet

policies-not-ready = यह नियम अभी तैयार नहीं है।
policies-no-rules = प्रीव्यू देखने से पहले कम से कम एक शर्त जोड़ें।
policies-no-domains = आपकी एक शर्त में कोई डोमेन नहीं है।
policies-no-words = आपकी एक शर्त में कोई शब्द नहीं है।
policies-invalid = इस नियम में कुछ गलत है।
policies-save-failed = नियम सेव नहीं हो सका

## The policy list

policies-builtin = Vector के डिफ़ॉल्ट नियम
policies-builtin-running = रेड पर नज़र रख रहा है · चालू
policies-builtin-replaced = इसकी जगह नीचे वाला आपका अपना वर्शन चल रहा है।
policies-inspect = शर्तें देखें
policies-active = { $count ->
    [one] { $count } शर्त · चालू
   *[other] { $count } शर्तें · चालू
}
policies-paused = { $count ->
    [one] { $count } शर्त · रुका हुआ
   *[other] { $count } शर्तें · रुका हुआ
}
policies-not-running = चालू नहीं है: { $reason }
policies-not-running-invalid = चालू नहीं है: नियम में गलती है

## Templates and the editor

policies-templates = टेम्पलेट से शुरू करें
policies-catches = क्या पकड़ता है: { $example }
policies-after-another = सिर्फ़ कोई दूसरी शर्त लागू होने के बाद
policies-no-channels = इस कम्युनिटी में कोई चैनल नहीं है।
policies-loading-channels = चैनल लोड हो रहे हैं…
policies-words-placeholder = हर लाइन में एक शब्द
policies-spoiler-placeholder = स्पॉइलर फ़िल्टर

## The preview

policies-preview-failed = तैयार नहीं है: { $reason }
policies-preview-head = यह नियम पिछले 7 दिनों में { $count ->
    [one] <b>{ $count }</b> सदस्य
   *[other] <b>{ $count }</b> सदस्यों
} को पकड़ता, { $cited ->
    [one] <b>{ $cited }</b> मैसेज
   *[other] <b>{ $cited }</b> मैसेज
} के आधार पर।
policies-preview-nothing = { $count ->
    [one] { $count } मैसेज जाँचा गया और इस शर्त में कुछ नहीं फँसा। आम तौर पर यह अच्छी बात है, पर इससे यह पता नहीं चलता कि शर्त ठीक से काम करती है या नहीं। कोई ऐसा शब्द डालकर देखें जो यहाँ किसी ने लिखा हो।
   *[other] { $count } मैसेज जाँचे गए और इस शर्त में कुछ नहीं फँसा। आम तौर पर यह अच्छी बात है, पर इससे यह पता नहीं चलता कि शर्त ठीक से काम करती है या नहीं। कोई ऐसा शब्द डालकर देखें जो यहाँ किसी ने लिखा हो।
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } मैसेज)
   *[other] { $name } ({ $count } मैसेज)
}
policies-shielded = { $count ->
    [one] { $count } भरोसेमंद सदस्य भी इस शर्त में फँसे और सिर्फ़ भरोसेमंद होने की वजह से बचे: { $names }। अगर यह शर्त रेड करने वालों के लिए है, तो यह आम बातचीत को भी पकड़ रही है।
   *[other] { $count } भरोसेमंद सदस्य भी इस शर्त में फँसे और सिर्फ़ भरोसेमंद होने की वजह से बचे: { $names }। अगर यह शर्त रेड करने वालों के लिए है, तो यह आम बातचीत को भी पकड़ रही है।
}
policies-unchecked = यहाँ नहीं जाँची गईं: { $rules }
policies-suspected = { $score } · शक है
policies-provable = { $score } · पक्का
policies-checking = असली मैसेज जाँचे जा रहे हैं…
policies-preview = असली मैसेज पर प्रीव्यू
policies-enable = यह नियम चालू करें
policies-preview-first = चालू करने से पहले प्रीव्यू देखें
