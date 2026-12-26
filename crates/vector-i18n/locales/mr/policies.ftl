### mr: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = सौम्य
    .desc = एका मेसेजमध्ये दोन गोष्टी जुळल्यावरच इशारा देतो, आणि खात्री कमी मानतो.
policies-balanced = संतुलित
    .desc = एक गोष्ट जुळली तरी पुरे; खात्री टेम्पलेटमध्ये ठरलेली.
policies-strict = कडक
    .desc = एक गोष्ट जुळली तरी पुरे; खात्री जास्त मानतो.
policies-sensitivity = संवेदनशीलता
policies-sensitivity-intro = अट लागू होण्यासाठी किती गोष्टी जुळाव्या लागतात आणि निकाल किती खात्रीचा मानायचा, हे संवेदनशीलता ठरवते.
policies-sensitivity-relaxed = सौम्य: एका मेसेजमध्ये दोन गोष्टी जुळाव्यात, खात्री कमी.
policies-sensitivity-balanced = संतुलित: एक गोष्ट जुळावी, खात्री टेम्पलेटमध्ये ठरलेली.
policies-sensitivity-strict = कडक: एक गोष्ट जुळावी, खात्री जास्त.

## Why a policy can't be previewed yet

policies-not-ready = हा नियम अजून तयार नाही.
policies-no-rules = प्रीव्ह्यू पाहण्यापूर्वी किमान एक अट जोडा.
policies-no-domains = तुमच्या एका अटीत एकही डोमेन नाही.
policies-no-words = तुमच्या एका अटीत एकही शब्द नाही.
policies-invalid = हा नियम चुकीचा आहे.
policies-save-failed = नियम सेव्ह करता आला नाही

## The policy list

policies-builtin = Vector चे डीफॉल्ट नियम
policies-builtin-running = रेडवर लक्ष ठेवत आहे · सुरू
policies-builtin-replaced = याऐवजी खाली दिलेले तुमचे स्वतःचे व्हर्जन वापरले जाते.
policies-inspect = अटी पाहा
policies-active = { $count ->
    [one] { $count } अट · सुरू
   *[other] { $count } अटी · सुरू
}
policies-paused = { $count ->
    [one] { $count } अट · थांबवलेला
   *[other] { $count } अटी · थांबवलेला
}
policies-not-running = सुरू नाही: { $reason }
policies-not-running-invalid = सुरू नाही: नियम चुकीचा आहे

## Templates and the editor

policies-templates = टेम्पलेटपासून सुरू करा
policies-catches = हे पकडतो: { $example }
policies-after-another = दुसरी अट लागू झाल्यावरच
policies-no-channels = या कम्युनिटीत एकही चॅनल नाही.
policies-loading-channels = चॅनल लोड होत आहेत…
policies-words-placeholder = प्रत्येक ओळीत एक शब्द
policies-spoiler-placeholder = स्पॉइलर फिल्टर

## The preview

policies-preview-failed = तयार नाही: { $reason }
policies-preview-head = गेल्या 7 दिवसांत यामुळे { $count ->
    [one] <b>{ $count }</b> सदस्य फ्लॅग झाला असता
   *[other] <b>{ $count }</b> सदस्य फ्लॅग झाले असते
} आणि { $cited ->
    [one] <b>{ $cited }</b> मेसेज पुरावा म्हणून दाखवला गेला असता
   *[other] <b>{ $cited }</b> मेसेज पुरावा म्हणून दाखवले गेले असते
}.
policies-preview-nothing = { $count ->
    [one] { $count } मेसेज तपासला, पण ही अट कुठेच लागू झाली नाही. बहुतेक वेळा ही चांगलीच बातमी असते, पण त्यामुळे अट काम करते की नाही हे प्रीव्ह्यूवरून कळत नाही. कोणीतरी नक्की वापरलेला एखादा शब्द घालून पाहा.
   *[other] { $count } मेसेज तपासले, पण ही अट कुठेच लागू झाली नाही. बहुतेक वेळा ही चांगलीच बातमी असते, पण त्यामुळे अट काम करते की नाही हे प्रीव्ह्यूवरून कळत नाही. कोणीतरी नक्की वापरलेला एखादा शब्द घालून पाहा.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } मेसेज)
   *[other] { $name } ({ $count } मेसेज)
}
policies-shielded = { $count ->
    [one] { $count } विश्वासू सदस्यही या अटीत सापडला, पण केवळ विश्वासू असल्याने वाचला: { $names }. ही अट रेड करणाऱ्यांसाठी असेल, तर ती साधे संभाषणही पकडत आहे.
   *[other] { $count } विश्वासू सदस्यही या अटीत सापडले, पण केवळ विश्वासू असल्याने वाचले: { $names }. ही अट रेड करणाऱ्यांसाठी असेल, तर ती साधे संभाषणही पकडत आहे.
}
policies-unchecked = येथे न तपासलेले: { $rules }
policies-suspected = { $score } · संशय
policies-provable = { $score } · पुराव्यासह
policies-checking = जुने मेसेज तपासत आहे…
policies-preview = जुन्या मेसेजवर प्रीव्ह्यू पाहा
policies-enable = हा नियम सुरू करा
policies-preview-first = सुरू करण्यापूर्वी प्रीव्ह्यू पाहा
