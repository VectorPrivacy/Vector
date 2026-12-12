### mr: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector अलीकडे या सर्व्हरपर्यंत पोहोचू शकले नाही. तो पुन्हा उत्तर देईपर्यंत अपलोड इतरत्र पाठवले जातात.
server-notice-maxed = या सर्व्हरवरील एक मर्यादा संपली आहे. ती मोकळी होईपर्यंत अपलोड इतरत्र पाठवले जातात.
server-notice-no-access = हा सर्व्हर तुमच्या खात्यावरून अपलोड स्वीकारणार नाही.
server-notice-disabled = बंद केलेले — अपलोड येथे पाठवले जात नाहीत.
server-remove = काढा
server-add-failed = सर्व्हर जोडता आला नाही
server-disable = बंद करा
server-enable = सुरू करा
server-latency = लेटन्सी
server-upload = अपलोड
server-best = सर्वोत्तम
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } अपलोड
   *[other] { $count } अपलोड
}
server-speed-of-last = { $count ->
    [one] तुमच्या शेवटच्या अपलोडचा वेग
   *[other] तुमच्या शेवटच्या { $count } अपलोडचा वेग
}
server-meter-of = { $size } पैकी
server-accepts-up-to = { $size } पर्यंतच्या फाइल स्वीकारतो.
server-no-access = प्रवेश नाही
server-member = सदस्य
server-your-plan = तुमचा प्लॅन
server-per-file = प्रति फाइल
server-storage = स्टोरेज
server-files = { $count ->
    [one] { $count } फाइल
   *[other] { $count } फाइल
}
server-today = आज
server-resets = 00:00 UTC ला रीसेट होते
server-caps-title = आम्ही काय शिकलो
server-caps-blurb = हा सर्व्हर तो काय स्वीकारतो ते सांगत नाही, त्यामुळे तुम्ही पाठवत जाता तसे Vector शिकते: प्रत्येक प्रकारची त्याने स्वीकारलेली सर्वात मोठी फाइल आणि त्याने नाकारलेले प्रकार. अपलोड आपोआप सर्वात योग्य सर्व्हरकडे पाठवले जातात.
server-caps-loading = लोड होत आहे…
server-caps-error = क्षमता डेटा लोड करता आला नाही.
server-caps-none = अजून क्षमता डेटा नाही. तुम्ही फाइल पाठवत जाता तसे Vector प्रत्येक सर्व्हरच्या फाइल प्रकार आणि आकार मर्यादा शिकते.
server-caps-accepts = स्वीकारतो
server-caps-limited = आकार मर्यादित
server-caps-rejects = नाकारतो
server-cap-encrypted = एन्क्रिप्टेड
    .tip = एन्क्रिप्टेड चॅट डेटासह तपासले
server-cap-public = सार्वजनिक
    .tip = सार्वजनिक अपलोडसह तपासले (अवतार, बॅनर इ.)
server-cap-max = कमाल { $size }
server-cap-rejects-from = ≥ { $size } नाकारतो

## Why a media server couldn't be added or changed

server-exists = सर्व्हर आधीच अस्तित्वात आहे
server-not-found = सर्व्हर सापडला नाही
server-is-default = डीफॉल्ट सर्व्हर कस्टम म्हणून जोडता येत नाही
