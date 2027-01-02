### hi: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = ओवरव्यू
community-settings-page-relays = रिले
community-settings-page-roles = रोल
community-settings-page-bans = बैन
community-settings-page-audit = ऑडिट लॉग

## Sections

community-settings-section-identity = आइकन और नाम
    .keys = आइकन अवतार लोगो तस्वीर इमेज नाम टाइटल नाम बदलें icon avatar logo picture image name title rename
community-settings-section-banner = बैनर
    .keys = बैनर कवर हेडर आर्ट बैकग्राउंड तस्वीर इमेज banner cover header art background picture image
community-settings-section-description = विवरण
    .keys = विवरण डिस्क्रिप्शन बारे में बायो सारांश description about bio summary
community-settings-section-system-messages = सिस्टम मैसेज
    .keys = सिस्टम मैसेज जुड़ना छोड़ना जॉइन लीव स्वागत चैनल system messages join leave joined left welcome channel
community-settings-section-landing-channel = शुरुआती चैनल
    .keys = शुरुआती चैनल पहला शुरू नए सदस्य नियम स्वागत वेरिफ़ाई कैप्चा ऑनबोर्डिंग landing channel first start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = होस्टिंग रिले
    .keys = रिले सर्वर होस्टिंग नेटवर्क नोस्ट्र relays servers hosting network nostr
community-settings-section-voice-relays = वॉइस रिले
    .keys = वॉइस रिले iroh कॉल ऑडियो आवाज़ voice relays calls audio
community-settings-section-ban-list = बैन किए गए सदस्य
    .keys = बैन बैन किए गए अनबैन ब्लॉक हटाए गए bans banned unban blocked removed
community-settings-section-audit-list = ऑडिट लॉग
    .keys = ऑडिट लॉग हिस्ट्री इतिहास बदलाव कार्रवाई किसने कब रिकॉर्ड audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = यह किसी रिले का पता नहीं है।
community-settings-relay-scheme = wss:// लगाएँ। .onion या .i2p पते के लिए ws:// चलेगा।
community-settings-relay-listed = यह रिले लिस्ट में पहले से है।
community-settings-voice-relay-scheme = वॉइस रिले का पता https:// से शुरू होता है।
community-settings-voice-relays-max = { $count ->
    [one] ज़्यादा से ज़्यादा { $count } वॉइस रिले जोड़ सकते हैं।
   *[other] ज़्यादा से ज़्यादा { $count } वॉइस रिले जोड़ सकते हैं।
}

## Overview

community-settings-new = नया
community-settings-add-banner = बैनर जोड़ें
community-settings-no-banner = कोई बैनर नहीं
community-settings-change-icon = आइकन बदलें
community-settings-change-banner = बैनर बदलें
community-settings-remove = हटाएँ
community-settings-remove-banner = बैनर हटाएँ
community-settings-name = कम्युनिटी का नाम
community-settings-icon-hint = आइकन कम्युनिटी बार में और हर इन्वाइट के साथ दिखता है। चौकोर इमेज सबसे अच्छी लगती है।
community-settings-description-hint = यह कम्युनिटी किस बारे में है
community-settings-system-messages = जुड़ने और छोड़ने के मैसेज
community-settings-system-messages-hint = प्राइवेट चैनल में ये मैसेज सिर्फ़ उन्हीं सदस्यों को दिखते हैं जो वह चैनल पढ़ सकते हैं।
community-settings-landing = नए सदस्यों का पहला चैनल
community-settings-landing-hint = जुड़ने के बाद सबसे पहले यही चैनल खुलता है, जब तक वे कोई और चैनल न चुनें।
community-settings-landing-first = पहला चैनल जिसे वे पढ़ सकते हैं
community-settings-system-messages-off = बंद

## Relays

community-settings-auth-tip = AUTH का क्या मतलब है
community-settings-add = जोड़ें
community-settings-no-relays = इस कम्युनिटी के लिए अभी कोई रिले सेट नहीं है।
community-settings-iroh-relays = iroh के पब्लिक रिले इस्तेमाल हो रहे हैं, जिन्हें n0 चलाता है।
community-settings-learn-more = और जानें
community-settings-relays-lede = इस कम्युनिटी के सारे मैसेज, चैनल और सदस्यों की लिस्ट इन्हीं रिले पर रहते हैं और एंड-टू-एंड एन्क्रिप्टेड होते हैं।
community-settings-relays-hint = नए रिले की पहले जाँच होती है और कम्युनिटी की पूरी हिस्ट्री उस पर कॉपी की जाती है। उसके बाद ही सब वहाँ जाते हैं, और पुराने रिले सदस्यों को नई जगह बता देते हैं।
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = वॉइस चैनल इन्हीं रिले के ज़रिए जुड़ते हैं और एंड-टू-एंड एन्क्रिप्टेड होते हैं। हर रिले को यह दिखता है कि लोग कहाँ से कनेक्ट कर रहे हैं।

## Bans

community-settings-no-matches = कुछ नहीं मिला।
community-settings-no-bans = इस कम्युनिटी में किसी पर बैन नहीं है।
community-settings-select-all = सभी चुनें ({ $count })
community-settings-deselect-all = किसी को न चुनें ({ $count })
community-settings-select-matches = जो मिले उन्हें चुनें ({ $count })
community-settings-deselect-matches = जो मिले उन्हें न चुनें ({ $count })
community-settings-bans-lede = बैन किए गए सदस्य इस कम्युनिटी में कहीं कुछ नहीं भेज सकते और अनबैन होने तक दोबारा जुड़ भी नहीं सकते।
community-settings-bans-count = { $max } में से { $count }
community-settings-unban-all = सभी को अनबैन करें
community-settings-unban = { $count } को अनबैन करें
community-settings-unbanning = { $count } को अनबैन किया जा रहा है...
community-settings-selected = { $count ->
    [one] { $count } सदस्य चुना गया
   *[other] { $count } सदस्य चुने गए
}
community-settings-clear = सिलेक्शन हटाएँ

## Audit Log

community-settings-audit-reading = इस कम्युनिटी की हिस्ट्री पढ़ी जा रही है…
community-settings-audit-empty = यहाँ अभी तक कुछ नहीं हुआ है।
community-settings-show-more = और दिखाएँ
community-settings-audit-compacted = पिछली बार एन्क्रिप्शन कीज़ बदले जाने से पहले की कुछ हिस्ट्री यहाँ नहीं पढ़ी जा सकती, क्योंकि उस समय यह डिवाइस कम्युनिटी में नहीं था।
community-settings-sync-report = सिंक रिपोर्ट
community-settings-refresh = रीफ़्रेश करें
community-settings-audit-lede = इस कम्युनिटी में हुआ हर बदलाव, उसे करने वाले के डिजिटल सिग्नेचर के साथ।

## The save bar

community-settings-saving-progress = सेव हो रहा है { $percent }%
community-settings-saving = सेव हो रहा है...
community-settings-save-before-closing = बंद करने से पहले अपने बदलाव सेव या रीसेट करें
community-settings-unsaved = आपके बदलाव सेव नहीं हुए हैं
community-settings-reset = रीसेट करें
community-settings-save = बदलाव सेव करें

community-settings-unnamed = कम्युनिटी

## Sync Report

community-settings-report-reading = कम्युनिटी का कंट्रोल डेटा पढ़ा जा रहा है…
community-settings-report-flagged = इन पर ध्यान दें
community-settings-report-full = पूरी रिपोर्ट
community-settings-report-lede = यह डिवाइस कम्युनिटी को किस हाल में देख रहा है। इसमें सिर्फ़ वर्शन और छोटी ID हैं, इसलिए इसे शेयर करना सुरक्षित है।
community-settings-report-close = बंद करें
community-settings-report-copy = रिपोर्ट कॉपी करें

## Leaving or deleting a community

community-settings-not-deleted = कम्युनिटी डिलीट नहीं हुई
community-settings-not-deleted-text = नाम मेल नहीं खाया, इसलिए कुछ नहीं बदला।
community-settings-delete-failed = डिलीट नहीं हो सकी
community-settings-leave-failed = कम्युनिटी छोड़ी नहीं जा सकी

## Relays

community-settings-auth-title = यह रिले AUTH इस्तेमाल करता है
community-settings-auth-text = AUTH रिले हर ऐप से Nostr अकाउंट से साइन इन करने को कहते हैं। Vector आपके अकाउंट से साइन इन करता है, इसलिए हर बार कनेक्ट होने पर रिले जान सकता है कि आपका npub इस कम्युनिटी में है। AUTH न हो, तो रिले को इस कम्युनिटी की सिर्फ़ Concord वाली गुमनाम कीज़ दिखती हैं।

    तेज़ कनेक्शन और ज़्यादा प्राइवेसी के लिए बिना AUTH वाले रिले इस्तेमाल करें।
community-settings-relays-max = ज़्यादा से ज़्यादा { $max } रिले।
community-settings-relays-checking = नए रिले की जाँच हो रही है
community-settings-relay-refused = इस रिले पर कम्युनिटी नहीं रखी जा सकती
community-settings-relay-cant-hold = { $relay } पर यह कम्युनिटी नहीं रखी जा सकती।
community-settings-move-title = कम्युनिटी को ले जाने से पहले
community-settings-move-text = { $cautions }<br><br>फिर भी ले जाएँ?
community-settings-move-anyway = फिर भी ले जाएँ
community-settings-moving = कम्युनिटी नए रिले पर जा रही है
community-settings-moved = सब लोग अपने आप कम्युनिटी के नए रिले पर पहुँच जाएँगे
community-settings-moved-gaps = कम्युनिटी नए रिले पर पहुँच गई, पर कुछ चीज़ें छूट गईं
community-settings-unban-failed = अनबैन नहीं हो सका
community-settings-report-copied = सिंक रिपोर्ट कॉपी हो गई
community-settings-report-unread = रिपोर्ट पढ़ी नहीं जा सकी।
community-settings-audit-unread = ऑडिट लॉग पढ़ा नहीं जा सका।

## What could go wrong moving to these relays

community-settings-caution-throttled = { $relays } ने एक साथ भेजे गए कुछ टेस्ट इवेंट की रफ़्तार घटा दी। रेट लिमिट वाले रिले पर, कम्युनिटी में हलचल बढ़ने पर कुछ पोस्ट छूट सकती हैं और सिंक बिगड़ सकता है।
community-settings-caution-tor = { $count ->
    [one] { $relays } तक सिर्फ़ Tor से पहुँचा जा सकता है। जो सदस्य Vector को स्टैंडर्ड या I2P पर चलाते हैं, वे इस तक नहीं पहुँच पाएँगे।
   *[other] { $relays } तक सिर्फ़ Tor से पहुँचा जा सकता है। जो सदस्य Vector को स्टैंडर्ड या I2P पर चलाते हैं, वे इन तक नहीं पहुँच पाएँगे।
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } तक सिर्फ़ Tor से पहुँचा जा सकता है। जो सदस्य Vector को स्टैंडर्ड या I2P पर चलाते हैं, वे इस तक नहीं पहुँच पाएँगे। कोई और रिले भी नहीं बचा है, इसलिए उनसे यह कम्युनिटी छूट जाएगी।
   *[other] { $relays } तक सिर्फ़ Tor से पहुँचा जा सकता है। जो सदस्य Vector को स्टैंडर्ड या I2P पर चलाते हैं, वे इन तक नहीं पहुँच पाएँगे। कोई और रिले भी नहीं बचा है, इसलिए उनसे यह कम्युनिटी छूट जाएगी।
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } तक सिर्फ़ I2P से पहुँचा जा सकता है। जो सदस्य Vector को स्टैंडर्ड या Tor पर चलाते हैं, वे इस तक नहीं पहुँच पाएँगे।
   *[other] { $relays } तक सिर्फ़ I2P से पहुँचा जा सकता है। जो सदस्य Vector को स्टैंडर्ड या Tor पर चलाते हैं, वे इन तक नहीं पहुँच पाएँगे।
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } तक सिर्फ़ I2P से पहुँचा जा सकता है। जो सदस्य Vector को स्टैंडर्ड या Tor पर चलाते हैं, वे इस तक नहीं पहुँच पाएँगे। कोई और रिले भी नहीं बचा है, इसलिए उनसे यह कम्युनिटी छूट जाएगी।
   *[other] { $relays } तक सिर्फ़ I2P से पहुँचा जा सकता है। जो सदस्य Vector को स्टैंडर्ड या Tor पर चलाते हैं, वे इन तक नहीं पहुँच पाएँगे। कोई और रिले भी नहीं बचा है, इसलिए उनसे यह कम्युनिटी छूट जाएगी।
}

## Changing a community's icon or banner

community-art-upload-stopped = अपलोड रुक गया
community-art-icon-failed = आइकन अपडेट नहीं हो सका
community-art-pick-icon = कम्युनिटी आइकन चुनें
community-art-pick-image = इमेज चुनें
community-art-unreadable = वह इमेज पढ़ी नहीं जा सकी
