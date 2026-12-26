### mr: machine-drafted, awaiting review by native speakers.

command-text-arg = रंगवायचा मेसेज
command-message-arg = त्याआधी काय लिहायचे
command-rainbow = तुमचा मेसेज इंद्रधनुष्याच्या रंगांत पाठवा
command-gradient = मेसेजचा रंग एकातून दुसऱ्यात हळूहळू बदलत पाठवा
command-gradient-from = सुरुवातीचा रंग: नाव किंवा #hex
command-gradient-to = शेवटचा रंग: नाव किंवा #hex
command-colour = तुमचा मेसेज एका रंगात पाठवा
command-colour-arg = त्याचा रंग: नाव किंवा #hex
command-time = प्रत्येकाला त्यांच्या टाइम झोननुसार दिसणारी वेळ
command-time-arg = उदा. “friday 8pm” किंवा “in 2 hours”
command-face = तुमच्या मेसेजमध्ये { $face } जोडा
command-coinflip = नाणे उडवा: छापा किंवा काटा
command-coinflip-heads = 🪙 नाणेफेक: **छापा**
command-coinflip-tails = 🪙 नाणेफेक: **काटा**
command-translate = मेसेजचे भाषांतर करा आणि पाठवण्याआधी एडिट करा
command-translate-language = भाषा किंवा तिचा कोड, उदा. “ja” किंवा “German”
command-translate-text = कशाचे भाषांतर करायचे
command-translate-unknown = /translate: Vector “{ $language }” मध्ये भाषांतर करू शकत नाही

command-arg-too-long = "{ $name }" खूप लांब आहे (जास्तीत जास्त 1024 अक्षरे)
command-arg-whole-number = "{ $name }" पूर्ण संख्या हवी
command-arg-number = "{ $name }" संख्या हवी
command-arg-bool = "{ $name }" साठी true किंवा false लिहा
command-arg-user = "{ $name }" साठी व्यक्तीचा npub हवा
command-arg-choice = "{ $name }" साठी यांपैकी एक निवडा: { $choices }
command-arg-colour = "{ $name }" साठी रंगाचे नाव किंवा #hex हवा
command-arg-missing = "{ $name }" भरणे आवश्यक आहे
command-unclosed-quote = /{ $command } मध्ये अवतरण चिन्ह बंद केलेले नाही
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } बॉट लोड होत आहे…
   *[other] { $count } बॉट लोड होत आहेत…
}
command-finding-bots = बॉट शोधत आहे…
command-recent = अलीकडे वापरलेले
command-checking-updates = अपडेट आहे का ते तपासत आहे
command-using = <bot>{ $bot }</bot> सोबत <b>{ $command }</b> वापरत आहे
