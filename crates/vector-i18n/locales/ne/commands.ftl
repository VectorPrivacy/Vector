### ne: machine-drafted, awaiting review by native speakers.

command-text-arg = रङ लगाउने सन्देश

command-message-arg = त्यसअघि लेख्ने कुरा

command-rainbow = सन्देश इन्द्रेणी रङमा पठाउनुहोस्

command-gradient = सन्देशलाई एउटा रङबाट अर्कोमा बदलिँदै जाने बनाउनुहोस्

command-gradient-from = सुरुको रङ: नाम वा #hex

command-gradient-to = अन्त्यको रङ: नाम वा #hex

command-colour = सन्देश एउटै रङमा पठाउनुहोस्

command-colour-arg = रङ: नाम वा #hex

command-time = सबैले आफ्नै टाइमजोनमा देख्ने समय

command-time-arg = जस्तै “friday 8pm” वा “in 2 hours”

command-face = सन्देशमा { $face } थप्नुहोस्

command-coinflip = सिक्का उछाल्नुहोस्: हेड कि टेल

command-coinflip-heads = 🪙 सिक्का उछालियो: **हेड**

command-coinflip-tails = 🪙 सिक्का उछालियो: **टेल**

command-translate = सन्देश अनुवाद गर्नुहोस्, अनि पठाउनुअघि सम्पादन गर्नुहोस्

command-translate-language = भाषाको नाम वा कोड, जस्तै “ja” वा “German”

command-translate-text = के अनुवाद गर्ने

command-translate-unknown = /translate: Vector ले “{ $language }” मा अनुवाद गर्न सक्दैन

command-arg-too-long = “{ $name }” धेरै लामो छ (बढीमा १०२४ अक्षर)

command-arg-whole-number = “{ $name }” पूर्णाङ्क हुनुपर्छ

command-arg-number = “{ $name }” सङ्ख्या हुनुपर्छ

command-arg-bool = “{ $name }” true वा false हुनुपर्छ

command-arg-user = “{ $name }” प्रयोगकर्ता (npub) हुनुपर्छ

command-arg-choice = “{ $name }” यीमध्ये एक हुनुपर्छ: { $choices }

command-arg-colour = “{ $name }” रङको नाम वा #hex हुनुपर्छ

command-arg-missing = “{ $name }” दिनैपर्छ

command-unclosed-quote = /{ $command } मा उद्धरण चिह्न बन्द गरिएको छैन

command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } वटा बोट लोड हुँदै छ…
   *[other] { $count } वटा बोट लोड हुँदै छन्…
}

command-finding-bots = बोट खोज्दै…

command-recent = भर्खरै प्रयोग गरिएका

command-checking-updates = अपडेट जाँच्दै

command-using = <bot>{ $bot }</bot> को <b>{ $command }</b> चलाउँदै
