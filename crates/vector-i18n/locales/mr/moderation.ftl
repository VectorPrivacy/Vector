### mr: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = मॉडरेशन
moderation-unnamed = कम्युनिटी
moderation-epoch = की आवृत्ती { $epoch }
moderation-close = बंद करा
moderation-tab-members = सदस्य
moderation-tab-policies = नियम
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
    [one] रेड: { $count } खाते फ्लॅग केले आहे.
   *[other] रेड: { $count } खाती फ्लॅग केली आहेत.
}
moderation-raid-cohort = { $count } जणांनी “{ $sample }” हे पोस्ट केले.
moderation-raid-burst = { $span } च्या आत { $count } जण सामील झाले.
moderation-raid-unticked = त्यांच्यावरील टिक आधीच काढलेली आहे, म्हणजे त्यांनाच काढून टाकले जाईल.
moderation-publishing = बदल पाठवत आहे. पूर्ण होईपर्यंत हे उघडे ठेवा.

## Counts across the top

moderation-stat-members = सदस्य
moderation-stat-trusted = विश्वासू
moderation-stat-staff = स्टाफ
moderation-stat-flagged = फ्लॅग केलेले

## The member list

moderation-filter-all = सर्वजण
moderation-filter-removing = काढले जाणारे
moderation-filter-staying = राहणारे
moderation-kept-note = आधी सर्वजण राहणार असेच धरले जाते. ज्यांना काढायचे आहे त्यांच्यावरील टिक काढा; पुढच्या वेळी की बदलल्यावर त्यांचा प्रवेश बंद होईल.
moderation-no-match = असा सदस्य सापडला नाही.
moderation-protected = संरक्षित
moderation-badge-owner = मालक
moderation-badge-you = तुम्ही
moderation-badge-staff = स्टाफ
moderation-badge-regular = नेहमीचे
moderation-badge-check = तपासा
moderation-meta-here = <b>{ $age }</b> पासून येथे
moderation-meta-age-unknown = केव्हापासून ते माहीत नाही
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> मेसेज
   *[other] <b>{ $count }</b> मेसेज
}
moderation-meta-distinct = <b>{ $count }</b> वेगवेगळे
moderation-meta-via = { $label } वरून

## The footer

moderation-staying = <b>{ $count }</b> राहतील
moderation-removing = <b>{ $count }</b> काढले जातील
moderation-banlist = बॅन यादी { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } आमंत्रण रद्द करा
   *[other] { $count } आमंत्रणे रद्द करा
}
moderation-no-invites = आमंत्रण लिंक नाहीत
moderation-remove-rotate = { $count } जणांना काढा आणि की बदला
moderation-rotate = की बदला
moderation-ban-rotate-count = { $count } जणांना बॅन करा आणि की बदला
moderation-ban-rotate = बॅन करा आणि की बदला
moderation-banlist-full = { $room ->
    [one] बॅन यादीत { $max } जण मावतात; फक्त { $room } जागा शिल्लक आहे. त्याऐवजी की बदला: त्याला मर्यादा नाही.
   *[other] बॅन यादीत { $max } जण मावतात; फक्त { $room } जागा शिल्लक आहेत. त्याऐवजी की बदला: त्याला मर्यादा नाही.
}

## Confirming an action

moderation-revoke-title = सर्व आमंत्रण लिंक रद्द करा
moderation-revoke-text = { $count ->
    [one] सार्वजनिक आमंत्रण लिंक रद्द करायची? ती असलेले कोणीही यापुढे सामील होऊ शकणार नाही. सध्याच्या सदस्यांवर परिणाम होणार नाही.
   *[other] सर्व { $count } सार्वजनिक आमंत्रण लिंक रद्द करायच्या? त्या असलेले कोणीही यापुढे सामील होऊ शकणार नाही. सध्याच्या सदस्यांवर परिणाम होणार नाही.
}
moderation-remove-title = सदस्यांना काढा आणि की बदला
moderation-remove-text = { $count ->
    [one] { $count } सदस्याला कम्युनिटीतून काढा आणि उरलेल्या { $kept } जणांनाच मिळेल अशी नवीन की तयार करा. बॅन न करता त्यांचा प्रवेश बंद होतो आणि ते सर्वांच्या सदस्य यादीतून निघून जातात.
   *[other] { $count } सदस्यांना कम्युनिटीतून काढा आणि उरलेल्या { $kept } जणांनाच मिळेल अशी नवीन की तयार करा. बॅन न करता त्यांचा प्रवेश बंद होतो आणि ते सर्वांच्या सदस्य यादीतून निघून जातात.
}
moderation-remove-slow = प्रत्येक सदस्याला वेगळे काढावे लागते, त्यामुळे { $count } जणांसाठी थोडा वेळ लागेल.
moderation-rotate-title = की बदला
moderation-rotate-text = सध्या कम्युनिटीत असलेल्या सर्वांसाठी नवीन की तयार करा. आमंत्रण लिंक चुकीच्या हाती गेली, पण सर्व सदस्य खरे असतील तेव्हा हे वापरा.
moderation-links-live = { $count ->
    [one] 1 आमंत्रण लिंक अजून सुरू आहे. ती असलेले कोणीही यानंतर लगेच पुन्हा सामील होऊ शकते. आधी ती रद्द करा.
   *[other] { $count } आमंत्रण लिंक अजून सुरू आहेत. त्या असलेले कोणीही यानंतर लगेच पुन्हा सामील होऊ शकते. आधी त्या रद्द करा.
}
moderation-ban-title = बॅन करा आणि की बदला
moderation-ban-text = { $count ->
    [one] { $count } सदस्याला बॅन करा आणि इतर सर्वांसाठी की बदला. त्यांचे नाव बॅन यादीत जाईल, सर्व रोल काढले जातील आणि बॅन काढेपर्यंत त्यांना पुन्हा सामील होता येणार नाही.
   *[other] { $count } सदस्यांना बॅन करा आणि इतर सर्वांसाठी की बदला. त्यांची नावे बॅन यादीत जातील, सर्व रोल काढले जातील आणि बॅन काढेपर्यंत त्यांना पुन्हा सामील होता येणार नाही.
}

## Progress and results

moderation-revoking = आमंत्रण लिंक रद्द करत आहे…
moderation-revoked = { $count ->
    [one] { $count } आमंत्रण लिंक रद्द केली
   *[other] { $count } आमंत्रण लिंक रद्द केल्या
}
moderation-revoked-some = { $count } रद्द केल्या, { $failed } रद्द करता आल्या नाहीत
moderation-revoke-failed = रद्द करता आले नाही
moderation-banning = { $count } जणांना बॅन करत आहे…
moderation-removing-progress = काढत आहे: { $done }/{ $total }
moderation-removing-percent = { $percent }%. पूर्ण होईपर्यंत हे उघडे ठेवा.
moderation-rotating = की बदलत आहे…
moderation-banned = { $count } जणांना बॅन केले आणि की बदलल्या.
moderation-removed = { $count } जणांना काढले आणि की बदलल्या.
moderation-removed-refused = { $count } जणांना काढले आणि की बदलल्या. { $refused } जणांना काढता आले नाही.
moderation-rotated = की बदलल्या.
moderation-ban-failed = बॅन करता आले नाही
moderation-ban-unrotated = बॅन केले, पण की बदलल्या गेल्या नाहीत
moderation-ban-unrotated-text = { $count ->
    [one] { $count } खाते बॅन केले आहे आणि ते पोस्ट करू शकत नाही. पण त्याच्याकडे सध्याची की अजून आहे, त्यामुळे की बदलेपर्यंत ते मेसेज वाचू शकते. काम पूर्ण करण्यासाठी “की बदला” वापरा.
   *[other] { $count } खाती बॅन केली आहेत आणि ती पोस्ट करू शकत नाहीत. पण त्यांच्याकडे सध्याची की अजून आहे, त्यामुळे की बदलेपर्यंत ती मेसेज वाचू शकतात. काम पूर्ण करण्यासाठी “की बदला” वापरा.
}
moderation-remove-failed = सदस्यांना काढणे पूर्ण झाले नाही
moderation-no-data = मॉडरेशनची माहिती नाही.
