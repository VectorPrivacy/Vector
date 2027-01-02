### hi: machine-drafted, awaiting review by native speakers.

command-text-arg = वह मैसेज जिसे रंगना है
command-message-arg = इससे पहले क्या लिखना है
command-rainbow = अपना मैसेज इंद्रधनुषी रंगों में भेजें
command-gradient = मैसेज का रंग एक से दूसरे में धीरे-धीरे बदलता जाए
command-gradient-from = शुरुआती रंग: नाम या #hex
command-gradient-to = आखिरी रंग: नाम या #hex
command-colour = अपना मैसेज किसी एक रंग में भेजें
command-colour-arg = मैसेज का रंग: नाम या #hex
command-time = ऐसा समय जो हर किसी को अपने टाइम ज़ोन के हिसाब से दिखे
command-time-arg = जैसे “friday 8pm” या “in 2 hours”
command-face = अपने मैसेज में { $face } जोड़ें
command-coinflip = सिक्का उछालें: चित या पट
command-coinflip-heads = 🪙 सिक्का उछाला: **चित**
command-coinflip-tails = 🪙 सिक्का उछाला: **पट**
command-translate = अपने मैसेज का अनुवाद करें, फिर भेजने से पहले उसे एडिट करें
command-translate-language = कोई भाषा या उसका कोड, जैसे “ja” या “German”
command-translate-text = किसका अनुवाद करना है
command-translate-unknown = /translate: Vector “{ $language }” में अनुवाद नहीं कर सकता

command-arg-too-long = “{ $name }” बहुत लंबा है (ज़्यादा से ज़्यादा 1024 अक्षर हो सकते हैं)
command-arg-whole-number = “{ $name }” पूरी संख्या होनी चाहिए, दशमलव वाली नहीं
command-arg-number = “{ $name }” संख्या होनी चाहिए
command-arg-bool = “{ $name }” में true या false लिखें
command-arg-user = “{ $name }” में किसी यूज़र का npub लिखें
command-arg-choice = “{ $name }” में इनमें से कोई एक लिखें: { $choices }
command-arg-colour = “{ $name }” में किसी रंग का अंग्रेज़ी नाम या #hex लिखें
command-arg-missing = “{ $name }” भरना ज़रूरी है
command-unclosed-quote = /{ $command } में खुला हुआ कोट (") बंद नहीं किया गया
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } बॉट लोड हो रहा है…
   *[other] { $count } बॉट लोड हो रहे हैं…
}
command-finding-bots = बॉट ढूँढे जा रहे हैं…
command-recent = हाल ही में इस्तेमाल किए गए
command-checking-updates = अपडेट की जाँच हो रही है
command-using = <bot>{ $bot }</bot> के साथ <b>{ $command }</b> इस्तेमाल हो रहा है
