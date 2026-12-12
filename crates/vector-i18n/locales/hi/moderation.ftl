### hi: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = मॉडरेशन
moderation-unnamed = कम्युनिटी
moderation-epoch = एपॉक { $epoch }
moderation-close = बंद करें
moderation-tab-members = सदस्य
moderation-tab-policies = पॉलिसी
moderation-search = सदस्य खोजें...

## Lengths of time

moderation-ago-unknown = अज्ञात
moderation-ago-seconds = { $count } से.
moderation-ago-minutes = { $count } मि.
moderation-ago-hours = { $count } घं.
moderation-ago-days = { $count } दिन
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } वर्ष

## The raid warning

moderation-raid = { $count ->
    [one] रेड: { $count } अकाउंट फ़्लैग किया गया।
   *[other] रेड: { $count } अकाउंट फ़्लैग किए गए।
}
moderation-raid-cohort = { $count } ने “{ $sample }” पोस्ट किया।
moderation-raid-burst = { $count } एक-दूसरे के { $span } के भीतर जुड़े।
moderation-raid-unticked = ये बिना टिक के शुरू होते हैं, यानी इन्हीं को हटाया जा रहा है।
moderation-publishing = पब्लिश हो रहा है। पूरा होने तक इसे खुला रखें।

## Counts across the top

moderation-stat-members = सदस्य
moderation-stat-trusted = भरोसेमंद
moderation-stat-staff = स्टाफ़
moderation-stat-flagged = फ़्लैग किए गए

## The member list

moderation-filter-all = सब
moderation-filter-removing = हटाए जा रहे
moderation-filter-staying = रहने वाले
moderation-kept-note = डिफ़ॉल्ट रूप से सब रखे जाते हैं। अगली रोटेशन पर किसी को अलग करने के लिए उसका टिक हटाएँ।
moderation-no-match = कोई सदस्य मेल नहीं खाता।
moderation-protected = सुरक्षित
moderation-badge-owner = ओनर
moderation-badge-you = आप
moderation-badge-staff = स्टाफ़
moderation-badge-regular = नियमित
moderation-badge-check = जाँचें
moderation-meta-here = यहाँ <b>{ $age }</b> से
moderation-meta-age-unknown = अवधि अज्ञात
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> मैसेज
   *[other] <b>{ $count }</b> मैसेज
}
moderation-meta-distinct = <b>{ $count }</b> अलग-अलग
moderation-meta-via = { $label } के ज़रिए

## The footer

moderation-staying = <b>{ $count }</b> रहेंगे
moderation-removing = <b>{ $count }</b> हटेंगे
moderation-banlist = बैनलिस्ट { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } इन्वाइट रद्द करें
   *[other] { $count } इन्वाइट रद्द करें
}
moderation-no-invites = कोई इन्वाइट लिंक नहीं
moderation-remove-rotate = { $count } को हटाएँ और रोटेट करें
moderation-rotate = कुंजियाँ रोटेट करें
moderation-ban-rotate-count = { $count } को बैन करें और रोटेट करें
moderation-ban-rotate = बैन करें और रोटेट करें
moderation-banlist-full = { $room ->
    [one] बैनलिस्ट में { $max } की जगह है; सिर्फ़ { $room } जगह खाली है। इसकी जगह रोटेट करें: उसकी कोई सीमा नहीं है।
   *[other] बैनलिस्ट में { $max } की जगह है; सिर्फ़ { $room } जगहें खाली हैं। इसकी जगह रोटेट करें: उसकी कोई सीमा नहीं है।
}

## Confirming an action

moderation-revoke-title = हर इन्वाइट लिंक रद्द करें
moderation-revoke-text = { $count ->
    [one] पब्लिक इन्वाइट लिंक बंद करें? उसे रखने वाला कोई भी अब नहीं जुड़ सकेगा। मौजूदा सदस्यों पर कोई असर नहीं पड़ेगा।
   *[other] सभी { $count } पब्लिक इन्वाइट लिंक बंद करें? उन्हें रखने वाला कोई भी अब नहीं जुड़ सकेगा। मौजूदा सदस्यों पर कोई असर नहीं पड़ेगा।
}
moderation-remove-title = सदस्यों को हटाएँ और रोटेट करें
moderation-remove-text = { $count ->
    [one] { $count } सदस्य को कम्युनिटी से हटाएँ, फिर एक नया एपॉक बनाएँ जिसे सिर्फ़ बचे हुए { $kept } सदस्य फ़ॉलो कर सकें। उन्हें सबकी सदस्य सूची से हटा दिया जाता है और उनकी एक्सेस चली जाती है, बिना बैन हुए।
   *[other] { $count } सदस्यों को कम्युनिटी से हटाएँ, फिर एक नया एपॉक बनाएँ जिसे सिर्फ़ बचे हुए { $kept } सदस्य फ़ॉलो कर सकें। उन्हें सबकी सदस्य सूची से हटा दिया जाता है और उनकी एक्सेस चली जाती है, बिना बैन हुए।
}
moderation-remove-slow = यह हर सदस्य के लिए एक हटाने का इवेंट पब्लिश करता है, इसलिए { $count } में समय लगेगा।
moderation-rotate-title = कुंजियाँ रोटेट करें
moderation-rotate-text = अभी कम्युनिटी में मौजूद सभी के लिए नया एपॉक बनाएँ। इसे तब इस्तेमाल करें जब इन्वाइट लिंक लीक हो गया हो पर सारे सदस्य असली हों।
moderation-links-live = { $count ->
    [one] 1 इन्वाइट लिंक अभी चालू है। उसे रखने वाला कोई भी इसके तुरंत बाद दोबारा जुड़ सकता है। पहले उसे रद्द करें।
   *[other] { $count } इन्वाइट लिंक अभी चालू हैं। उन्हें रखने वाला कोई भी इसके तुरंत बाद दोबारा जुड़ सकता है। पहले उन्हें रद्द करें।
}
moderation-ban-title = बैन करें और रोटेट करें
moderation-ban-text = { $count ->
    [one] { $count } सदस्य को बैन करें और उसके आसपास कुंजियाँ रोटेट करें। उसे बैनलिस्ट में जोड़ा जाता है, कोई भी रोल छीन लिया जाता है, और अनबैन होने तक वह दोबारा नहीं जुड़ सकता।
   *[other] { $count } सदस्यों को बैन करें और उनके आसपास कुंजियाँ रोटेट करें। उन्हें बैनलिस्ट में जोड़ा जाता है, कोई भी रोल छीन लिया जाता है, और अनबैन होने तक वे दोबारा नहीं जुड़ सकते।
}

## Progress and results

moderation-revoking = इन्वाइट लिंक रद्द किए जा रहे हैं…
moderation-revoked = { $count ->
    [one] { $count } इन्वाइट लिंक रद्द किया गया
   *[other] { $count } इन्वाइट लिंक रद्द किए गए
}
moderation-revoked-some = { $count } रद्द किए गए, { $failed } नहीं हो सके
moderation-revoke-failed = रद्द नहीं हो सका
moderation-banning = { $count } को बैन किया जा रहा है…
moderation-removing-progress = { $total } में से { $done } हटाए जा रहे हैं
moderation-removing-percent = { $percent }% — पूरा होने तक इसे खुला रखें।
moderation-rotating = कुंजियाँ रोटेट हो रही हैं…
moderation-banned = { $count } को बैन किया और रोटेट किया।
moderation-removed = { $count } को हटाया और रोटेट किया।
moderation-removed-refused = { $count } को हटाया और रोटेट किया। { $refused } ने मना किया।
moderation-rotated = कुंजियाँ रोटेट हो गईं।
moderation-ban-failed = बैन नहीं हो सका
moderation-ban-unrotated = बैन हो गया, पर कुंजियाँ रोटेट नहीं हुईं
moderation-ban-unrotated-text = { $count ->
    [one] { $count } अकाउंट बैन है और पोस्ट नहीं कर सकता। उसके पास अभी भी मौजूदा कुंजी है और रोटेशन होने तक वह पढ़ सकता है। पूरा करने के लिए कुंजियाँ रोटेट करें इस्तेमाल करें।
   *[other] { $count } अकाउंट बैन हैं और पोस्ट नहीं कर सकते। उनके पास अभी भी मौजूदा कुंजी है और रोटेशन होने तक वे पढ़ सकते हैं। पूरा करने के लिए कुंजियाँ रोटेट करें इस्तेमाल करें।
}
moderation-remove-failed = हटाना पूरा नहीं हो सका
moderation-no-data = कोई मॉडरेशन डेटा नहीं।
