### mr: machine-drafted, awaiting review by native speakers.

command-text-arg = रंगवायचा संदेश
command-message-arg = त्याआधी काय म्हणायचे
command-rainbow = तुमचा संदेश इंद्रधनुष्याच्या रंगांत पाठवा
command-gradient = तुमचा संदेश एका रंगातून दुसऱ्या रंगात फिका करा
command-gradient-from = सुरुवातीचा रंग: नाव किंवा #hex
command-gradient-to = शेवटचा रंग: नाव किंवा #hex
command-colour = तुमचा संदेश एका रंगात पाठवा
command-colour-arg = त्याचा रंग: नाव किंवा #hex
command-time = प्रत्येकाला आपापल्या वेळक्षेत्रात दिसणारी वेळ
command-time-arg = जसे “friday 8pm” किंवा “in 2 hours”
command-face = तुमच्या संदेशात { $face } जोडा
command-coinflip = नाणे उडवा: छापा किंवा काटा
command-coinflip-heads = 🪙 नाणेफेक: **छापा**
command-coinflip-tails = 🪙 नाणेफेक: **काटा**

command-arg-too-long = "{ $name }" खूप मोठे आहे (कमाल 1024 अक्षरे)
command-arg-whole-number = "{ $name }" पूर्ण संख्या असली पाहिजे
command-arg-number = "{ $name }" संख्या असली पाहिजे
command-arg-bool = "{ $name }" true किंवा false असले पाहिजे
command-arg-user = "{ $name }" वापरकर्ता (npub) असला पाहिजे
command-arg-choice = "{ $name }" पैकी एक असले पाहिजे: { $choices }
command-arg-colour = "{ $name }" रंगाचे नाव किंवा #hex असले पाहिजे
command-arg-missing = आवश्यक आर्ग्युमेंट "{ $name }" नाही
command-unclosed-quote = /{ $command } मध्ये अवतरण चिन्ह बंद केलेले नाही
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } बॉट लोड होत आहे…
   *[other] { $count } बॉट लोड होत आहेत…
}
command-finding-bots = बॉट शोधत आहे…
command-recent = अलीकडे वापरलेले
command-checking-updates = अपडेट तपासत आहे
command-using = <bot>{ $bot }</bot> सोबत <b>{ $command }</b> वापरत आहे
