### mr: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = मॉडरेशन
moderation-unnamed = कम्युनिटी
moderation-epoch = इपॉक { $epoch }
moderation-close = बंद करा
moderation-tab-members = सदस्य
moderation-tab-policies = धोरणे
moderation-search = सदस्य शोधा...

## Lengths of time, written short

moderation-ago-unknown = अज्ञात
moderation-ago-seconds = { $count } से.
moderation-ago-minutes = { $count } मि.
moderation-ago-hours = { $count } ता.
moderation-ago-days = { $count } दि.
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } व.

## The raid warning

moderation-raid = { $count ->
    [one] रेड: { $count } खाते चिन्हांकित.
   *[other] रेड: { $count } खाती चिन्हांकित.
}
moderation-raid-cohort = { $count } जणांनी “{ $sample }” पोस्ट केले.
moderation-raid-burst = { $count } जण एकमेकांपासून { $span } च्या आत सामील झाले.
moderation-raid-unticked = ते निवड रद्द केलेले सुरू होतात, म्हणजे तेच काढले जात आहेत.
moderation-publishing = प्रकाशित करत आहे. पूर्ण होईपर्यंत हे उघडे ठेवा.

## Counts across the top

moderation-stat-members = सदस्य
moderation-stat-trusted = विश्वासू
moderation-stat-staff = स्टाफ
moderation-stat-flagged = चिन्हांकित

## The member list

moderation-filter-all = सर्वजण
moderation-filter-removing = काढले जाणारे
moderation-filter-staying = राहणारे
moderation-kept-note = डीफॉल्टनुसार सर्वजण राहतात. पुढील रोटेशनला एखाद्याला तोडण्यासाठी त्यांची निवड रद्द करा.
moderation-no-match = कोणताही सदस्य जुळत नाही.
moderation-protected = संरक्षित
moderation-badge-owner = मालक
moderation-badge-you = तुम्ही
moderation-badge-staff = स्टाफ
moderation-badge-regular = नियमित
moderation-badge-check = तपासा
moderation-meta-here = येथे <b>{ $age }</b>
moderation-meta-age-unknown = कालावधी अज्ञात
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> संदेश
   *[other] <b>{ $count }</b> संदेश
}
moderation-meta-distinct = <b>{ $count }</b> वेगवेगळे
moderation-meta-via = { $label } मार्फत

## The footer

moderation-staying = <b>{ $count }</b> राहणार
moderation-removing = <b>{ $count }</b> काढणार
moderation-banlist = बॅन यादी { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } आमंत्रण रद्द करा
   *[other] { $count } आमंत्रणे रद्द करा
}
moderation-no-invites = आमंत्रण लिंक नाहीत
moderation-remove-rotate = { $count } ना काढा आणि रोटेट करा
moderation-rotate = कुंजी रोटेट करा
moderation-ban-rotate-count = { $count } ना बॅन करा आणि रोटेट करा
moderation-ban-rotate = बॅन करा आणि रोटेट करा
moderation-banlist-full = { $room ->
    [one] बॅन यादीत { $max } बसतात; फक्त { $room } जागा मोकळी आहे. त्याऐवजी रोटेट करा: त्याला मर्यादा नाही.
   *[other] बॅन यादीत { $max } बसतात; फक्त { $room } जागा मोकळ्या आहेत. त्याऐवजी रोटेट करा: त्याला मर्यादा नाही.
}

## Confirming an action

moderation-revoke-title = प्रत्येक आमंत्रण लिंक रद्द करा
moderation-revoke-text = { $count ->
    [one] सार्वजनिक आमंत्रण लिंक निवृत्त करायची? ती असलेला कोणीही यापुढे सामील होऊ शकत नाही. विद्यमान सदस्यांवर परिणाम होत नाही.
   *[other] सर्व { $count } सार्वजनिक आमंत्रण लिंक निवृत्त करायच्या? त्यातील एखादी असलेला कोणीही यापुढे सामील होऊ शकत नाही. विद्यमान सदस्यांवर परिणाम होत नाही.
}
moderation-remove-title = सदस्यांना काढा आणि रोटेट करा
moderation-remove-text = { $count ->
    [one] { $count } सदस्याला कम्युनिटीतून काढा, मग उरलेले { $kept } जणच अनुसरू शकतील असा नवीन इपॉक तयार करा. त्यांना सर्वांच्या सदस्य यादीतून वगळले जाते आणि बॅन न करता प्रवेश गमवावा लागतो.
   *[other] { $count } सदस्यांना कम्युनिटीतून काढा, मग उरलेले { $kept } जणच अनुसरू शकतील असा नवीन इपॉक तयार करा. त्यांना सर्वांच्या सदस्य यादीतून वगळले जाते आणि बॅन न करता प्रवेश गमवावा लागतो.
}
moderation-remove-slow = यामुळे प्रत्येक सदस्यासाठी एक काढण्याची नोंद प्रकाशित होते, त्यामुळे { $count } साठी थोडा वेळ लागेल.
moderation-rotate-title = कुंजी रोटेट करा
moderation-rotate-text = सध्या कम्युनिटीतील सर्वांसाठी नवीन इपॉक तयार करा. आमंत्रण लिंक लीक झाली पण सदस्य सर्व खरे आहेत तेव्हा हे वापरा.
moderation-links-live = { $count ->
    [one] 1 आमंत्रण लिंक अजूनही सुरू आहे. ती असलेला कोणीही यानंतर लगेच पुन्हा सामील होऊ शकतो. आधी ती रद्द करा.
   *[other] { $count } आमंत्रण लिंक अजूनही सुरू आहेत. त्यातील एखादी असलेला कोणीही यानंतर लगेच पुन्हा सामील होऊ शकतो. आधी त्या रद्द करा.
}
moderation-ban-title = बॅन करा आणि रोटेट करा
moderation-ban-text = { $count ->
    [one] { $count } सदस्याला बॅन करा आणि त्याच्याभोवती कुंजी रोटेट करा. त्याला बॅन यादीत टाकले जाते, सर्व रोल काढले जातात आणि बॅन हटवेपर्यंत तो पुन्हा सामील होऊ शकत नाही.
   *[other] { $count } सदस्यांना बॅन करा आणि त्यांच्याभोवती कुंजी रोटेट करा. त्यांना बॅन यादीत टाकले जाते, सर्व रोल काढले जातात आणि बॅन हटवेपर्यंत ते पुन्हा सामील होऊ शकत नाहीत.
}

## Progress and results

moderation-revoking = आमंत्रण लिंक रद्द करत आहे…
moderation-revoked = { $count ->
    [one] { $count } आमंत्रण लिंक रद्द केली
   *[other] { $count } आमंत्रण लिंक रद्द केल्या
}
moderation-revoked-some = { $count } रद्द केल्या, { $failed } अयशस्वी
moderation-revoke-failed = रद्द करता आले नाही
moderation-banning = { $count } ना बॅन करत आहे…
moderation-removing-progress = काढत आहे { $done }/{ $total }
moderation-removing-percent = { $percent }% — पूर्ण होईपर्यंत हे उघडे ठेवा.
moderation-rotating = कुंजी रोटेट करत आहे…
moderation-banned = { $count } ना बॅन केले आणि रोटेट केले.
moderation-removed = { $count } ना काढले आणि रोटेट केले.
moderation-removed-refused = { $count } ना काढले आणि रोटेट केले. { $refused } नाकारले.
moderation-rotated = कुंजी रोटेट केल्या.
moderation-ban-failed = बॅन करता आले नाही
moderation-ban-unrotated = बॅन केले, पण कुंजी रोटेट झाल्या नाहीत
moderation-ban-unrotated-text = { $count ->
    [one] { $count } खाते बॅन केले आहे आणि ते पोस्ट करू शकत नाही. त्याच्याकडे अजूनही सध्याची कुंजी आहे आणि रोटेशन होईपर्यंत ते वाचू शकते. पूर्ण करण्यासाठी कुंजी रोटेट करा वापरा.
   *[other] { $count } खाती बॅन केली आहेत आणि ती पोस्ट करू शकत नाहीत. त्यांच्याकडे अजूनही सध्याची कुंजी आहे आणि रोटेशन होईपर्यंत ती वाचू शकतात. पूर्ण करण्यासाठी कुंजी रोटेट करा वापरा.
}
moderation-remove-failed = काढणे पूर्ण करता आले नाही
moderation-no-data = मॉडरेशन डेटा नाही.
