### mr: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = ओव्हरव्ह्यू
community-settings-page-relays = रिले
community-settings-page-roles = रोल
community-settings-page-bans = बॅन
community-settings-page-audit = ऑडिट लॉग

## Sections

community-settings-section-identity = आयकॉन आणि नाव
    .keys = आयकॉन लोगो फोटो इमेज नाव शीर्षक नाव बदला icon avatar logo picture image name title rename
community-settings-section-banner = बॅनर
    .keys = बॅनर कव्हर हेडर बॅकग्राउंड फोटो इमेज banner cover header art background picture image
community-settings-section-description = वर्णन
    .keys = वर्णन माहिती परिचय description about bio summary
community-settings-section-system-messages = सिस्टम मेसेज
    .keys = सिस्टम मेसेज सामील आले गेले बाहेर पडले स्वागत चॅनल system messages join leave joined left welcome channel
community-settings-section-landing-channel = सुरुवातीचे चॅनल
    .keys = सुरुवातीचे चॅनल पहिले नवीन सदस्य नियम स्वागत पडताळणी landing channel first start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = होस्टिंग रिले
    .keys = रिले सर्व्हर होस्टिंग नेटवर्क relays servers hosting network nostr
community-settings-section-voice-relays = व्हॉइस रिले
    .keys = व्हॉइस रिले कॉल ऑडिओ voice relays iroh calls audio
community-settings-section-ban-list = बॅन केलेले सदस्य
    .keys = बॅन बॅन काढा ब्लॉक काढलेले सदस्य bans banned unban blocked removed
community-settings-section-audit-list = ऑडिट लॉग
    .keys = ऑडिट लॉग इतिहास बदल कृती कोणी केव्हा नोंद audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = हा रिलेचा पत्ता नाही.
community-settings-relay-scheme = wss:// वापरा. .onion किंवा .i2p पत्त्यासाठी ws:// वापरा.
community-settings-relay-listed = हा रिले आधीच यादीत आहे.
community-settings-voice-relay-scheme = व्हॉइस रिलेचा पत्ता https:// ने सुरू होतो.
community-settings-voice-relays-max = { $count ->
    [one] जास्तीत जास्त { $count } व्हॉइस रिले.
   *[other] जास्तीत जास्त { $count } व्हॉइस रिले.
}

## Overview

community-settings-new = नवीन
community-settings-add-banner = बॅनर जोडा
community-settings-no-banner = बॅनर नाही
community-settings-change-icon = आयकॉन बदला
community-settings-change-banner = बॅनर बदला
community-settings-remove = काढा
community-settings-remove-banner = बॅनर काढा
community-settings-name = कम्युनिटीचे नाव
community-settings-icon-hint = आयकॉन साइडबारमध्ये आणि प्रत्येक आमंत्रणाशेजारी दिसतो. चौकोनी इमेज सर्वात छान दिसते.
community-settings-description-hint = ही कम्युनिटी कशाबद्दल आहे
community-settings-system-messages = सदस्य आल्या-गेल्याचे मेसेज
community-settings-system-messages-hint = खाजगी चॅनलमध्ये असतील, तर ते चॅनल वाचू शकणाऱ्या सदस्यांनाच हे मेसेज दिसतात.
community-settings-landing = नवीन सदस्यांना आधी काय दिसेल
community-settings-landing-hint = सामील झाल्यावर, दुसरे चॅनल निवडेपर्यंत, सदस्यांना हे चॅनल आधी दिसते.
community-settings-landing-first = त्यांना वाचता येणारे पहिले चॅनल
community-settings-system-messages-off = बंद

## Relays

community-settings-auth-tip = AUTH म्हणजे काय
community-settings-add = जोडा
community-settings-no-relays = या कम्युनिटीसाठी कोणत्याही रिलेची नोंद नाही.
community-settings-iroh-relays = n0 चालवत असलेले iroh चे सार्वजनिक रिले वापरले जात आहेत.
community-settings-learn-more = अधिक जाणून घ्या
community-settings-relays-lede = या कम्युनिटीतील प्रत्येक मेसेज, चॅनल आणि सदस्य यादी या रिलेंवर एंड-टू-एंड एन्क्रिप्टेड स्वरूपात असते.
community-settings-relays-hint = नवीन रिले आधी तपासला जातो आणि या कम्युनिटीचा पूर्ण इतिहास त्यावर कॉपी केला जातो, त्यानंतरच सर्वजण तेथे जातात. कम्युनिटी कुठे गेली ते जुने रिले सदस्यांना सांगतात.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = व्हॉइस चॅनल या रिलेमार्फत एंड-टू-एंड एन्क्रिप्टेड पद्धतीने कनेक्ट होतात. कॉलमधील लोक कुठून कनेक्ट होत आहेत ते प्रत्येक रिलेला दिसते.

## Bans

community-settings-no-matches = काही सापडले नाही.
community-settings-no-bans = या कम्युनिटीत कोणालाही बॅन केलेले नाही.
community-settings-select-all = सर्व निवडा ({ $count })
community-settings-deselect-all = सर्वांची निवड काढा ({ $count })
community-settings-select-matches = सापडलेले निवडा ({ $count })
community-settings-deselect-matches = सापडलेल्यांची निवड काढा ({ $count })
community-settings-bans-lede = बॅन केलेल्या सदस्याचे मेसेज या कम्युनिटीत कुठेही दिसत नाहीत आणि बॅन काढेपर्यंत त्यांना पुन्हा सामील होता येत नाही.
community-settings-bans-count = { $max } पैकी { $count }
community-settings-unban-all = सर्वांचा बॅन काढा
community-settings-unban = { $count } जणांचा बॅन काढा
community-settings-unbanning = { $count } जणांचा बॅन काढत आहे...
community-settings-selected = { $count ->
    [one] { $count } सदस्य निवडला
   *[other] { $count } सदस्य निवडले
}
community-settings-clear = निवड काढा

## Audit Log

community-settings-audit-reading = या कम्युनिटीचा इतिहास वाचत आहे…
community-settings-audit-empty = येथे अजून काहीही झालेले नाही.
community-settings-show-more = अधिक दाखवा
community-settings-audit-compacted = की बदलण्याआधीचा काही इतिहास या डिव्हाइसवर वाचता येत नाही, कारण तेव्हा हे डिव्हाइस कम्युनिटीत नव्हते.
community-settings-sync-report = सिंक रिपोर्ट
community-settings-refresh = रिफ्रेश करा
community-settings-audit-lede = या कम्युनिटीतील प्रत्येक बदल, तो करणाऱ्याच्या सहीसह.

## The save bar

community-settings-saving-progress = सेव्ह होत आहे { $percent }%
community-settings-saving = सेव्ह होत आहे...
community-settings-save-before-closing = बंद करण्याआधी बदल सेव्ह करा किंवा रीसेट करा
community-settings-unsaved = तुम्ही केलेले बदल अजून सेव्ह झालेले नाहीत
community-settings-reset = रीसेट करा
community-settings-save = बदल सेव्ह करा

community-settings-unnamed = कम्युनिटी

## Sync Report

community-settings-report-reading = कम्युनिटीची माहिती वाचत आहे…
community-settings-report-flagged = लक्ष द्यावे असे
community-settings-report-full = पूर्ण रिपोर्ट
community-settings-report-lede = हे डिव्हाइस कम्युनिटी कशी वाचते ते येथे दिसते. यात फक्त आवृत्त्या आणि छोटे ID आहेत, त्यामुळे शेअर करायला हरकत नाही.
community-settings-report-close = बंद करा
community-settings-report-copy = रिपोर्ट कॉपी करा

## Leaving or deleting a community

community-settings-not-deleted = हटवली नाही
community-settings-not-deleted-text = नाव जुळले नाही, त्यामुळे काहीही बदलले नाही.
community-settings-delete-failed = हटवता आले नाही
community-settings-leave-failed = बाहेर पडता आले नाही

## Relays

community-settings-auth-title = हा रिले AUTH वापरतो
community-settings-auth-text = AUTH रिले प्रत्येक अ‍ॅपला त्याच्या Nostr की वापरून साइन इन करायला सांगतात. Vector तुमच्या नावाने साइन इन करते, त्यामुळे तुम्ही कनेक्ट होता तेव्हा तुमचा npub या कम्युनिटीत आहे हे रिलेला कळू शकते. AUTH नसेल, तर रिलेला फक्त Concord च्या निनावी की दिसतात.

    जलद कनेक्शन आणि अधिक गोपनीयतेसाठी AUTH नसलेले रिले वापरा.
community-settings-relays-max = जास्तीत जास्त { $max } रिले चालतील.
community-settings-relays-checking = नवीन रिले तपासत आहे
community-settings-relay-refused = या रिलेवर कम्युनिटी ठेवता येणार नाही
community-settings-relay-cant-hold = { $relay } वर ही कम्युनिटी ठेवता येणार नाही.
community-settings-move-title = ही कम्युनिटी हलवण्यापूर्वी
community-settings-move-text = { $cautions }<br><br>तरीही हलवायचे?
community-settings-move-anyway = तरीही हलवा
community-settings-moving = नवीन रिलेंवर हलवत आहे
community-settings-moved = सर्वजण कम्युनिटीसोबत आपोआप नवीन रिलेंवर जातील
community-settings-moved-gaps = हलवली, पण काही गोष्टी राहिल्या
community-settings-unban-failed = बॅन काढता आला नाही
community-settings-report-copied = सिंक रिपोर्ट कॉपी केला
community-settings-report-unread = रिपोर्ट वाचता आला नाही.
community-settings-audit-unread = ऑडिट लॉग वाचता आला नाही.

## What could go wrong moving to these relays

community-settings-caution-throttled = { $relays }: चाचणीचे काही मेसेज पटापट पाठवले असता वेग कमी केला गेला. अशा रिलेवर कम्युनिटीत गर्दी असताना पोस्ट हरवू शकतात आणि सिंक बिघडू शकते.
community-settings-caution-tor = { $count ->
    [one] { $relays } फक्त Tor वरून गाठता येतो. Vector सामान्य नेटवर्कवर किंवा I2P वर वापरणारे सदस्य तेथे पोहोचू शकणार नाहीत.
   *[other] { $relays } फक्त Tor वरून गाठता येतात. Vector सामान्य नेटवर्कवर किंवा I2P वर वापरणारे सदस्य तेथे पोहोचू शकणार नाहीत.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } फक्त Tor वरून गाठता येतो. Vector सामान्य नेटवर्कवर किंवा I2P वर वापरणारे सदस्य तेथे पोहोचू शकणार नाहीत, आणि दुसरा रिले नसल्याने ही कम्युनिटी त्यांच्या हातून जाईल.
   *[other] { $relays } फक्त Tor वरून गाठता येतात. Vector सामान्य नेटवर्कवर किंवा I2P वर वापरणारे सदस्य तेथे पोहोचू शकणार नाहीत, आणि दुसरा रिले नसल्याने ही कम्युनिटी त्यांच्या हातून जाईल.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } फक्त I2P वरून गाठता येतो. Vector सामान्य नेटवर्कवर किंवा Tor वर वापरणारे सदस्य तेथे पोहोचू शकणार नाहीत.
   *[other] { $relays } फक्त I2P वरून गाठता येतात. Vector सामान्य नेटवर्कवर किंवा Tor वर वापरणारे सदस्य तेथे पोहोचू शकणार नाहीत.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } फक्त I2P वरून गाठता येतो. Vector सामान्य नेटवर्कवर किंवा Tor वर वापरणारे सदस्य तेथे पोहोचू शकणार नाहीत, आणि दुसरा रिले नसल्याने ही कम्युनिटी त्यांच्या हातून जाईल.
   *[other] { $relays } फक्त I2P वरून गाठता येतात. Vector सामान्य नेटवर्कवर किंवा Tor वर वापरणारे सदस्य तेथे पोहोचू शकणार नाहीत, आणि दुसरा रिले नसल्याने ही कम्युनिटी त्यांच्या हातून जाईल.
}

## Changing a community's icon or banner

community-art-upload-stopped = अपलोड मध्येच थांबले
community-art-icon-failed = आयकॉन अपडेट करता आला नाही
community-art-pick-icon = कम्युनिटी आयकॉन निवडा
community-art-pick-image = इमेज निवडा
community-art-unreadable = ती इमेज वाचता आली नाही
