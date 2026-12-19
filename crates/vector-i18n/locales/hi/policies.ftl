### hi: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = ढीला
    .desc = कुछ कहने से पहले एक मैसेज में दो हिट, कम कॉन्फ़िडेंस के साथ।
policies-balanced = संतुलित
    .desc = एक हिट काफ़ी है, इस टेम्पलेट के अपने कॉन्फ़िडेंस पर।
policies-strict = सख़्त
    .desc = एक हिट काफ़ी है, ज़्यादा कॉन्फ़िडेंस के साथ।
policies-sensitivity = संवेदनशीलता
policies-sensitivity-intro = संवेदनशीलता तय करती है कि नियम लगने के लिए कितना चाहिए, और नतीजे पर कितना भरोसा है।
policies-sensitivity-relaxed = ढीला: एक मैसेज में दो हिट, कम कॉन्फ़िडेंस के साथ।
policies-sensitivity-balanced = संतुलित: एक हिट, टेम्पलेट के अपने कॉन्फ़िडेंस पर।
policies-sensitivity-strict = सख़्त: एक हिट, ज़्यादा कॉन्फ़िडेंस के साथ।

## Why a policy can't be previewed yet

policies-not-ready = यह पॉलिसी अभी तैयार नहीं है।
policies-no-rules = प्रीव्यू से पहले कम से कम एक नियम जोड़ें।
policies-no-domains = आपके एक नियम में कोई डोमेन नहीं है।
policies-no-words = आपके एक नियम में कोई शब्द नहीं है।
policies-invalid = यह पॉलिसी मान्य नहीं है।
policies-save-failed = पॉलिसी सेव नहीं हो सकी

## The policy list

policies-builtin = Vector के डिफ़ॉल्ट
policies-builtin-running = रेड की लहरों पर नज़र · चालू
policies-builtin-replaced = नीचे आपके अपने वर्शन से बदला गया।
policies-inspect = नियम देखें
policies-active = { $count ->
    [one] { $count } नियम · सक्रिय
   *[other] { $count } नियम · सक्रिय
}
policies-paused = { $count ->
    [one] { $count } नियम · रुका हुआ
   *[other] { $count } नियम · रुके हुए
}
policies-not-running = चालू नहीं: { $reason }
policies-not-running-invalid = चालू नहीं: अमान्य

## Templates and the editor

policies-templates = टेम्पलेट से शुरू करें
policies-catches = पकड़ता है: { $example }
policies-after-another = सिर्फ़ किसी दूसरे नियम के लगने के बाद
policies-no-channels = इस कम्युनिटी में कोई चैनल नहीं है।
policies-loading-channels = चैनल लोड हो रहे हैं…
policies-words-placeholder = हर लाइन में एक शब्द
policies-spoiler-placeholder = स्पॉइलर फ़िल्टर

## The preview

policies-preview-failed = तैयार नहीं: { $reason }
policies-preview-head = पिछले 7 दिनों में यह { $count ->
    [one] <b>{ $count }</b> सदस्य
   *[other] <b>{ $count }</b> सदस्यों
} को फ़्लैग करता और { $cited ->
    [one] <b>{ $cited }</b> मैसेज
   *[other] <b>{ $cited }</b> मैसेज
} का हवाला देता।
policies-preview-nothing = { $count ->
    [one] { $count } मैसेज के विरुद्ध जाँचा गया, और कुछ भी इस नियम में नहीं फँसा। यह आम तौर पर अच्छी खबर है, पर इसका मतलब यह भी है कि प्रीव्यू नहीं बता सकता कि नियम काम करता है या नहीं। कोई ऐसा शब्द आज़माएँ जो किसी ने इस्तेमाल किया हो।
   *[other] { $count } मैसेज के विरुद्ध जाँचा गया, और कुछ भी इस नियम में नहीं फँसा। यह आम तौर पर अच्छी खबर है, पर इसका मतलब यह भी है कि प्रीव्यू नहीं बता सकता कि नियम काम करता है या नहीं। कोई ऐसा शब्द आज़माएँ जो किसी ने इस्तेमाल किया हो।
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } मैसेज)
   *[other] { $name } ({ $count } मैसेज)
}
policies-shielded = { $count ->
    [one] { $count } भरोसेमंद सदस्य भी इस नियम से मेल खाया और सिर्फ़ अपनी साख की वजह से बचा: { $names }। अगर यह नियम रेडर के लिए है, तो यह आम बातचीत को पकड़ रहा है।
   *[other] { $count } भरोसेमंद सदस्य भी इस नियम से मेल खाए और सिर्फ़ अपनी साख की वजह से बचे: { $names }। अगर यह नियम रेडर के लिए है, तो यह आम बातचीत को पकड़ रहा है।
}
policies-unchecked = यहाँ जाँचा नहीं गया: { $rules }
policies-suspected = { $score } · संदिग्ध
policies-provable = { $score } · प्रमाणित
policies-checking = असली इतिहास जाँचा जा रहा है…
policies-preview = असली इतिहास पर प्रीव्यू
policies-enable = यह पॉलिसी चालू करें
policies-preview-first = चालू करने से पहले प्रीव्यू करें
