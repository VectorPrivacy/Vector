### hi: machine-drafted, awaiting review by native speakers.

command-text-arg = वह मैसेज जिसे { $colour } करना है
command-message-arg = इसके पहले क्या कहना है
command-rainbow = अपना मैसेज इंद्रधनुष के { $colours } में भेजें
command-gradient = अपने मैसेज को एक { $colour } से दूसरे में बदलें
command-gradient-from = शुरुआती { $colour }: नाम या #hex
command-gradient-to = आख़िरी { $colour }: नाम या #hex
command-colour = अपना मैसेज एक { $colour } में भेजें
command-colour-arg = उसका { $colour }: नाम या #hex
command-time = ऐसा समय जो हर किसी को उसके अपने टाइम ज़ोन में दिखे
command-time-arg = जैसे “friday 8pm” या “in 2 hours”
command-face = अपने मैसेज में { $face } जोड़ें
command-coinflip = सिक्का उछालें: हेड या टेल
command-coinflip-heads = 🪙 सिक्का उछाला: **हेड**
command-coinflip-tails = 🪙 सिक्का उछाला: **टेल**

command-arg-too-long = "{ $name }" बहुत लंबा है (ज़्यादा से ज़्यादा 1024 अक्षर)
command-arg-whole-number = "{ $name }" पूर्ण संख्या होनी चाहिए
command-arg-number = "{ $name }" संख्या होनी चाहिए
command-arg-bool = "{ $name }" true या false होना चाहिए
command-arg-user = "{ $name }" कोई यूज़र (npub) होना चाहिए
command-arg-choice = "{ $name }" इनमें से एक होना चाहिए: { $choices }
command-arg-colour = "{ $name }" कोई { $colour } का नाम या #hex होना चाहिए
command-arg-missing = ज़रूरी आर्गुमेंट "{ $name }" नहीं मिला
command-unclosed-quote = /{ $command } में कोट बंद नहीं किया गया
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } बॉट लोड हो रहा है…
   *[other] { $count } बॉट लोड हो रहे हैं…
}
command-finding-bots = बॉट ढूँढ रहे हैं…
command-recent = हाल में इस्तेमाल किए
command-checking-updates = अपडेट जाँच रहे हैं
command-using = <bot>{ $bot }</bot> के साथ <b>{ $command }</b> इस्तेमाल हो रहा है
