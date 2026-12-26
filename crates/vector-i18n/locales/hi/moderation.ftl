### hi: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = मॉडरेशन
moderation-unnamed = कम्युनिटी
moderation-epoch = एपॉक { $epoch }
moderation-close = बंद करें
moderation-tab-members = सदस्य
moderation-tab-policies = नियम
moderation-search = सदस्य खोजें...

## Lengths of time

moderation-ago-unknown = पता नहीं
moderation-ago-seconds = { $count } से.
moderation-ago-minutes = { $count } मि.
moderation-ago-hours = { $count } घं.
moderation-ago-days = { $count } दिन
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } साल

## The raid warning

moderation-raid = { $count ->
    [one] रेड: { $count } अकाउंट पर शक है।
   *[other] रेड: { $count } अकाउंट पर शक है।
}
moderation-raid-cohort = { $count } ने “{ $sample }” पोस्ट किया।
moderation-raid-burst = { $count } अकाउंट { $span } के अंदर ही एक के बाद एक जुड़े।
moderation-raid-unticked = इन पर शुरू से टिक नहीं है, यानी यही लोग हटाए जाएँगे।
moderation-publishing = पब्लिश हो रहा है। पूरा होने तक इसे बंद न करें।

## Counts across the top

moderation-stat-members = सदस्य
moderation-stat-trusted = भरोसेमंद
moderation-stat-staff = स्टाफ़
moderation-stat-flagged = संदिग्ध

## The member list

moderation-filter-all = सब
moderation-filter-removing = हटाए जाएँगे
moderation-filter-staying = बने रहेंगे
moderation-kept-note = शुरू में सबको रखा गया है। जिसे हटाना हो, उसका टिक हटाएँ: अगली बार कीज़ बदलने पर उसका एक्सेस खत्म हो जाएगा।
moderation-no-match = ऐसा कोई सदस्य नहीं मिला।
moderation-protected = सुरक्षित
moderation-badge-owner = ओनर
moderation-badge-you = आप
moderation-badge-staff = स्टाफ़
moderation-badge-regular = नियमित सदस्य
moderation-badge-check = जाँच लें
moderation-meta-here = <b>{ $age }</b> से यहाँ
moderation-meta-age-unknown = कब से हैं, पता नहीं
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> मैसेज
   *[other] <b>{ $count }</b> मैसेज
}
moderation-meta-distinct = <b>{ $count }</b> अलग-अलग मैसेज
moderation-meta-via = लिंक: { $label }

## The footer

moderation-staying = <b>{ $count }</b> रहेंगे
moderation-removing = <b>{ $count }</b> हटाए जाएँगे
moderation-banlist = बैन लिस्ट { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } इन्वाइट रद्द करें
   *[other] { $count } इन्वाइट रद्द करें
}
moderation-no-invites = कोई इन्वाइट लिंक नहीं
moderation-remove-rotate = { $count } को हटाएँ और कीज़ बदलें
moderation-rotate = कीज़ बदलें
moderation-ban-rotate-count = { $count } को बैन करें और कीज़ बदलें
moderation-ban-rotate = बैन करें और कीज़ बदलें
moderation-banlist-full = { $room ->
    [one] बैन लिस्ट में { $max } लोग ही आ सकते हैं और अब सिर्फ़ { $room } जगह बची है। इसकी जगह कीज़ बदलें, उसमें कोई सीमा नहीं है।
   *[other] बैन लिस्ट में { $max } लोग ही आ सकते हैं और अब सिर्फ़ { $room } जगहें बची हैं। इसकी जगह कीज़ बदलें, उसमें कोई सीमा नहीं है।
}

## Confirming an action

moderation-revoke-title = सारे इन्वाइट लिंक रद्द करें
moderation-revoke-text = { $count ->
    [one] पब्लिक इन्वाइट लिंक बंद करें? जिनके पास यह लिंक है, वे अब इससे नहीं जुड़ सकेंगे। मौजूदा सदस्यों पर कोई असर नहीं पड़ेगा।
   *[other] सभी { $count } पब्लिक इन्वाइट लिंक बंद करें? जिनके पास ये लिंक हैं, वे अब इनसे नहीं जुड़ सकेंगे। मौजूदा सदस्यों पर कोई असर नहीं पड़ेगा।
}
moderation-remove-title = सदस्यों को हटाएँ और कीज़ बदलें
moderation-remove-text = { $count ->
    [one] { $count } सदस्य को कम्युनिटी से हटाएँ और नई कीज़ बनाएँ, जो सिर्फ़ बचे हुए { $kept } सदस्यों को मिलेंगी। हटाए गए सदस्य किसी की भी सदस्य सूची में नहीं दिखेंगे और उनका एक्सेस खत्म हो जाएगा, पर वे बैन नहीं होंगे।
   *[other] { $count } सदस्यों को कम्युनिटी से हटाएँ और नई कीज़ बनाएँ, जो सिर्फ़ बचे हुए { $kept } सदस्यों को मिलेंगी। हटाए गए सदस्य किसी की भी सदस्य सूची में नहीं दिखेंगे और उनका एक्सेस खत्म हो जाएगा, पर वे बैन नहीं होंगे।
}
moderation-remove-slow = हर सदस्य को एक-एक करके हटाया जाता है, इसलिए { $count } सदस्यों में थोड़ा समय लगेगा।
moderation-rotate-title = कीज़ बदलें
moderation-rotate-text = कम्युनिटी के सभी मौजूदा सदस्यों के लिए नई कीज़ बनाएँ। यह तब करें जब कोई इन्वाइट लिंक गलत हाथों में चला गया हो, पर सारे सदस्य असली हों।
moderation-links-live = { $count ->
    [one] 1 इन्वाइट लिंक अभी भी चालू है। जिसके पास वह लिंक है, वह इसके तुरंत बाद दोबारा जुड़ सकता है। पहले उसे रद्द करें।
   *[other] { $count } इन्वाइट लिंक अभी भी चालू हैं। जिनके पास ये लिंक हैं, वे इसके तुरंत बाद दोबारा जुड़ सकते हैं। पहले इन्हें रद्द करें।
}
moderation-ban-title = बैन करें और कीज़ बदलें
moderation-ban-text = { $count ->
    [one] { $count } सदस्य को बैन करें और कम्युनिटी की कीज़ बदलें। उनका नाम बैन लिस्ट में जुड़ जाएगा, सारे रोल हट जाएँगे, और बैन हटने तक वे दोबारा नहीं जुड़ सकेंगे।
   *[other] { $count } सदस्यों को बैन करें और कम्युनिटी की कीज़ बदलें। उनके नाम बैन लिस्ट में जुड़ जाएँगे, सारे रोल हट जाएँगे, और बैन हटने तक वे दोबारा नहीं जुड़ सकेंगे।
}

## Progress and results

moderation-revoking = इन्वाइट लिंक रद्द किए जा रहे हैं…
moderation-revoked = { $count ->
    [one] { $count } इन्वाइट लिंक रद्द किया गया
   *[other] { $count } इन्वाइट लिंक रद्द किए गए
}
moderation-revoked-some = { $count } रद्द हो गए, { $failed } नहीं हो सके
moderation-revoke-failed = रद्द नहीं हो सका
moderation-banning = { $count } को बैन किया जा रहा है…
moderation-removing-progress = हटाए जा रहे हैं: { $done }/{ $total }
moderation-removing-percent = { $percent }%। पूरा होने तक इसे बंद न करें।
moderation-rotating = कीज़ बदली जा रही हैं…
moderation-banned = { $count } को बैन किया और कीज़ बदल दीं।
moderation-removed = { $count } को हटाया और कीज़ बदल दीं।
moderation-removed-refused = { $count } को हटाया और कीज़ बदल दीं। { $refused } को हटाया नहीं जा सका।
moderation-rotated = कीज़ बदल गईं।
moderation-ban-failed = बैन नहीं हो सका
moderation-ban-unrotated = बैन हो गया, पर कीज़ नहीं बदलीं
moderation-ban-unrotated-text = { $count ->
    [one] { $count } अकाउंट बैन है और पोस्ट नहीं कर सकता। लेकिन मौजूदा एन्क्रिप्शन की अभी भी उसके पास है, इसलिए कीज़ बदलने तक वह मैसेज पढ़ सकता है। काम पूरा करने के लिए “कीज़ बदलें” चुनें।
   *[other] { $count } अकाउंट बैन हैं और पोस्ट नहीं कर सकते। लेकिन मौजूदा एन्क्रिप्शन की अभी भी उनके पास है, इसलिए कीज़ बदलने तक वे मैसेज पढ़ सकते हैं। काम पूरा करने के लिए “कीज़ बदलें” चुनें।
}
moderation-remove-failed = सदस्यों को हटाने का काम पूरा नहीं हो सका
moderation-no-data = मॉडरेशन का कोई डेटा नहीं है।
