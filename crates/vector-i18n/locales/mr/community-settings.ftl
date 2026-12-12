### mr: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = आढावा
community-settings-page-relays = रिले
community-settings-page-roles = रोल
community-settings-page-bans = बॅन
community-settings-page-audit = ऑडिट लॉग

## Sections

community-settings-section-identity = आयकॉन आणि नाव
    .keys = आयकॉन अवतार लोगो चित्र प्रतिमा नाव शीर्षक नाव बदला icon avatar logo picture image name title rename
community-settings-section-banner = बॅनर
    .keys = बॅनर कव्हर हेडर पार्श्वभूमी चित्र प्रतिमा banner cover header art background picture image
community-settings-section-description = वर्णन
    .keys = वर्णन माहिती परिचय सारांश description about bio summary
community-settings-section-system-messages = सिस्टम संदेश
    .keys = सिस्टम संदेश सामील सोडले स्वागत चॅनेल system messages join leave joined left welcome channel
community-settings-section-landing-channel = सुरुवातीचे चॅनेल
    .keys = सुरुवातीचे चॅनेल पहिले नवीन सदस्य नियम स्वागत पडताळणी landing channel first start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = होस्टिंग रिले
    .keys = रिले सर्व्हर होस्टिंग नेटवर्क relays servers hosting network nostr
community-settings-section-voice-relays = व्हॉइस रिले
    .keys = व्हॉइस रिले कॉल ऑडिओ voice relays iroh calls audio
community-settings-section-ban-list = बॅन केलेले सदस्य
    .keys = बॅन बॅन केलेले बॅन हटवा ब्लॉक काढलेले bans banned unban blocked removed
community-settings-section-audit-list = ऑडिट लॉग
    .keys = ऑडिट लॉग इतिहास बदल कृती कोणी केव्हा नोंद audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = हा रिले पत्ता नाही.
community-settings-relay-scheme = wss:// वापरा, किंवा .onion अथवा .i2p पत्त्यासाठी ws://.
community-settings-relay-listed = हा रिले आधीच यादीत आहे.
community-settings-voice-relay-scheme = व्हॉइस रिले हा https:// पत्ता असतो.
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
community-settings-icon-hint = आयकॉन रेलवर आणि प्रत्येक आमंत्रणाशेजारी दिसतो. चौरस प्रतिमा सर्वात चांगल्या क्रॉप होतात.
community-settings-description-hint = ही कम्युनिटी कशाबद्दल आहे
community-settings-system-messages = सामील होणे आणि सोडण्याचे संदेश
community-settings-system-messages-hint = खाजगी चॅनेलमध्ये, ते फक्त वाचू शकणाऱ्या सदस्यांना दिसतात.
community-settings-landing = नवीन सदस्यांची सुरुवात कुठे
community-settings-landing-hint = सामील झाल्यानंतर ते आधी उघडते, ते दुसरे चॅनेल निवडेपर्यंत.
community-settings-landing-first = ते वाचू शकतील असे पहिले चॅनेल
community-settings-system-messages-off = बंद

## Relays

community-settings-auth-tip = AUTH म्हणजे काय
community-settings-add = जोडा
community-settings-no-relays = या कम्युनिटीसाठी कोणतेही रिले नोंदवलेले नाहीत.
community-settings-iroh-relays = n0 चालवत असलेले iroh चे सार्वजनिक रिले वापरत आहे.
community-settings-learn-more = अधिक जाणून घ्या
community-settings-relays-lede = या कम्युनिटीतील प्रत्येक संदेश, चॅनेल आणि सदस्य यादी या रिलेंवर, एंड-टू-एंड एन्क्रिप्टेड स्वरूपात राहते.
community-settings-relays-hint = नवीन रिले तपासला जातो आणि कोणीही तेथे जाण्यापूर्वी त्याला या कम्युनिटीचा संपूर्ण इतिहास दिला जातो, आणि जुने रिले सदस्यांना सर्वजण कुठे गेले ते सांगतात.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = व्हॉइस चॅनेल या रिलेमार्फत जोडली जातात, एंड-टू-एंड एन्क्रिप्टेड. प्रत्येक रिले कॉल करणारे कुठून जोडले जातात ते पाहतो.

## Bans

community-settings-no-matches = काहीही जुळले नाही.
community-settings-no-bans = या कम्युनिटीमधून कोणालाही बॅन केलेले नाही.
community-settings-select-all = सर्व निवडा ({ $count })
community-settings-deselect-all = सर्व निवड रद्द करा ({ $count })
community-settings-select-matches = जुळलेले निवडा ({ $count })
community-settings-deselect-matches = जुळलेल्यांची निवड रद्द करा ({ $count })
community-settings-bans-lede = बॅन केलेला सदस्य या कम्युनिटीत सर्वत्र म्यूट केला जातो आणि बॅन हटवेपर्यंत पुन्हा सामील होऊ शकत नाही.
community-settings-bans-count = { $max } पैकी { $count }
community-settings-unban-all = सर्वांचा बॅन हटवा
community-settings-unban = { $count } चा बॅन हटवा
community-settings-unbanning = { $count } चा बॅन हटवत आहे...
community-settings-selected = { $count ->
    [one] { $count } सदस्य निवडला
   *[other] { $count } सदस्य निवडले
}
community-settings-clear = साफ करा

## Audit Log

community-settings-audit-reading = या कम्युनिटीचा इतिहास वाचत आहे…
community-settings-audit-empty = येथे अजून काहीही घडलेले नाही.
community-settings-show-more = अधिक दाखवा
community-settings-audit-compacted = या डिव्हाइसने न अनुभवलेल्या कुंजी रोटेशनपूर्वीचा काही इतिहास परत वाचता येत नाही.
community-settings-sync-report = सिंक अहवाल
community-settings-refresh = रिफ्रेश करा
community-settings-audit-lede = या कम्युनिटीतील प्रत्येक बदल, तो करणाऱ्याने स्वाक्षरी केलेला.

## The save bar

community-settings-saving-progress = सेव्ह करत आहे { $percent }%
community-settings-saving = सेव्ह करत आहे...
community-settings-save-before-closing = बंद करण्यापूर्वी बदल सेव्ह करा किंवा रीसेट करा
community-settings-unsaved = तुमचे बदल सेव्ह केलेले नाहीत
community-settings-reset = रीसेट करा
community-settings-save = बदल सेव्ह करा

community-settings-unnamed = कम्युनिटी

## Sync Report

community-settings-report-reading = कंट्रोल प्लेन वाचत आहे…
community-settings-report-flagged = पाहण्यासारखे
community-settings-report-full = पूर्ण अहवाल
community-settings-report-lede = हे डिव्हाइस कम्युनिटी कशी वाचते. फक्त आवृत्त्या आणि छोटे ID, शेअर करण्यास सुरक्षित.
community-settings-report-close = बंद करा
community-settings-report-copy = अहवाल कॉपी करा

## Leaving or deleting a community

community-settings-not-deleted = हटवले नाही
community-settings-not-deleted-text = नाव जुळले नाही, त्यामुळे काहीही बदलले नाही.
community-settings-delete-failed = हटवता आले नाही
community-settings-leave-failed = सोडता आले नाही

## Relays

community-settings-auth-title = हा रिले AUTH वापरतो
community-settings-auth-text = AUTH रिले प्रत्येक अ‍ॅपला त्याच्या Nostr कुंजीने साइन इन करायला सांगतात. Vector तुम्ही म्हणून साइन इन करते, त्यामुळे तुम्ही प्रत्येक वेळी जोडल्यावर रिले तुमचा npub या कम्युनिटीशी जोडू शकतो. AUTH शिवाय, रिले ही कम्युनिटी फक्त Concord च्या अनामिक कुंजींमार्फत पाहतो.

    जलद कनेक्शन आणि अधिक गोपनीयतेसाठी AUTH नसलेले रिले वापरा.
community-settings-relays-max = जास्तीत जास्त { $max } रिले.
community-settings-relays-checking = नवीन रिले तपासत आहे
community-settings-relay-refused = हा रिले कम्युनिटी होस्ट करू शकत नाही
community-settings-relay-cant-hold = { $relay } ही कम्युनिटी सामावू शकत नाही.
community-settings-move-title = ही कम्युनिटी हलवण्यापूर्वी
community-settings-move-text = { $cautions }<br><br>तरीही हलवायचे?
community-settings-move-anyway = तरीही हलवा
community-settings-moving = नवीन रिलेंवर हलवत आहे
community-settings-moved = सर्वजण कम्युनिटीसोबत तिच्या नवीन रिलेंवर जातील
community-settings-moved-gaps = हलवले, काही उणिवांसह
community-settings-unban-failed = बॅन हटवता आला नाही
community-settings-report-copied = सिंक अहवाल कॉपी केला
community-settings-report-unread = अहवाल वाचता आला नाही.
community-settings-audit-unread = ऑडिट लॉग वाचता आला नाही.

## What could go wrong moving to these relays

community-settings-caution-throttled = { $relays } ने चाचणी इव्हेंटचा छोटा झपाटा मंद केला. रेट-लिमिट असलेल्या रिलेवरील कम्युनिटी व्यग्र असताना पोस्ट गमावू शकते आणि सिंकमधून बाहेर पडू शकते.
community-settings-caution-tor = { $count ->
    [one] { $relays } फक्त Tor वरून गाठता येतो. Vector सामान्य किंवा I2P वरून वापरणाऱ्या सदस्यांना तो गाठता येणार नाही.
   *[other] { $relays } फक्त Tor वरून गाठता येतात. Vector सामान्य किंवा I2P वरून वापरणाऱ्या सदस्यांना ते गाठता येणार नाहीत.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } फक्त Tor वरून गाठता येतो. Vector सामान्य किंवा I2P वरून वापरणाऱ्या सदस्यांना तो गाठता येणार नाही आणि दुसरा कोणताही रिले उरला नसल्याने त्यांना ही कम्युनिटी गमवावी लागेल.
   *[other] { $relays } फक्त Tor वरून गाठता येतात. Vector सामान्य किंवा I2P वरून वापरणाऱ्या सदस्यांना ते गाठता येणार नाहीत आणि दुसरा कोणताही रिले उरला नसल्याने त्यांना ही कम्युनिटी गमवावी लागेल.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } फक्त I2P वरून गाठता येतो. Vector सामान्य किंवा Tor वरून वापरणाऱ्या सदस्यांना तो गाठता येणार नाही.
   *[other] { $relays } फक्त I2P वरून गाठता येतात. Vector सामान्य किंवा Tor वरून वापरणाऱ्या सदस्यांना ते गाठता येणार नाहीत.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } फक्त I2P वरून गाठता येतो. Vector सामान्य किंवा Tor वरून वापरणाऱ्या सदस्यांना तो गाठता येणार नाही आणि दुसरा कोणताही रिले उरला नसल्याने त्यांना ही कम्युनिटी गमवावी लागेल.
   *[other] { $relays } फक्त I2P वरून गाठता येतात. Vector सामान्य किंवा Tor वरून वापरणाऱ्या सदस्यांना ते गाठता येणार नाहीत आणि दुसरा कोणताही रिले उरला नसल्याने त्यांना ही कम्युनिटी गमवावी लागेल.
}

## Changing a community's icon or banner

community-art-upload-stopped = अपलोड थांबले
community-art-icon-failed = आयकॉन अपडेट करता आला नाही
community-art-pick-icon = कम्युनिटी आयकॉन निवडा
community-art-pick-image = प्रतिमा निवडा
community-art-unreadable = ती प्रतिमा वाचता आली नाही
