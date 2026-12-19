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
    .keys = ऑडिट लॉग इतिहास बदलाव कार्रवाई किसने कब रिकॉर्ड audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = यह रिले का पता नहीं है।
community-settings-relay-scheme = wss:// इस्तेमाल करें, या .onion या .i2p पते के लिए ws://।
community-settings-relay-listed = यह रिले पहले से लिस्ट में है।
community-settings-voice-relay-scheme = वॉइस रिले एक https:// पता होता है।
community-settings-voice-relays-max = { $count ->
   *[other] अधिकतम { $count } वॉइस रिले।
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
community-settings-icon-hint = आइकन रेल पर और हर इन्वाइट के पास दिखता है। चौकोर इमेज सबसे अच्छी क्रॉप होती हैं।
community-settings-description-hint = यह कम्युनिटी किस बारे में है
community-settings-system-messages = जुड़ने और छोड़ने के मैसेज
community-settings-system-messages-hint = प्राइवेट चैनल में सिर्फ़ वही सदस्य उन्हें देखते हैं जो उसे पढ़ सकते हैं।
community-settings-landing = नए सदस्य कहाँ से शुरू करें
community-settings-landing-hint = जुड़ने के बाद पहले यही खुलता है, जब तक वे कोई दूसरा चैनल नहीं चुनते।
community-settings-landing-first = पहला चैनल जो वे पढ़ सकें
community-settings-system-messages-off = बंद

## Relays

community-settings-auth-tip = AUTH का मतलब
community-settings-add = जोड़ें
community-settings-no-relays = इस कम्युनिटी के लिए कोई रिले दर्ज नहीं है।
community-settings-iroh-relays = n0 के चलाए iroh के सार्वजनिक रिले इस्तेमाल हो रहे हैं।
community-settings-learn-more = और जानें
community-settings-relays-lede = इस कम्युनिटी का हर मैसेज, चैनल और सदस्य सूची इन्हीं रिले पर रहती है, एंड-टू-एंड एन्क्रिप्टेड।
community-settings-relays-hint = नए रिले को जाँचा जाता है और किसी के वहाँ जाने से पहले उसे इस कम्युनिटी का पूरा इतिहास दिया जाता है, और पुराने रिले सदस्यों को बताते हैं कि सब कहाँ गए।
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = वॉइस चैनल इन रिले से जुड़ते हैं, एंड-टू-एंड एन्क्रिप्टेड। हर रिले देखता है कि कॉल करने वाले कहाँ से जुड़ रहे हैं।

## Bans

community-settings-no-matches = कोई मिलान नहीं।
community-settings-no-bans = इस कम्युनिटी से किसी को बैन नहीं किया गया है।
community-settings-select-all = सभी चुनें ({ $count })
community-settings-deselect-all = सभी चुनाव हटाएँ ({ $count })
community-settings-select-matches = मिलान वाले चुनें ({ $count })
community-settings-deselect-matches = मिलान वाले हटाएँ ({ $count })
community-settings-bans-lede = बैन किया गया सदस्य इस कम्युनिटी में हर जगह म्यूट हो जाता है और अनबैन होने तक दोबारा नहीं जुड़ सकता।
community-settings-bans-count = { $max } में से { $count }
community-settings-unban-all = सभी को अनबैन करें
community-settings-unban = { $count } को अनबैन करें
community-settings-unbanning = { $count } को अनबैन किया जा रहा है...
community-settings-selected = { $count ->
    [one] { $count } सदस्य चुना गया
   *[other] { $count } सदस्य चुने गए
}
community-settings-clear = साफ़ करें

## Audit Log

community-settings-audit-reading = इस कम्युनिटी का इतिहास पढ़ा जा रहा है…
community-settings-audit-empty = यहाँ अभी तक कुछ नहीं हुआ है।
community-settings-show-more = और दिखाएँ
community-settings-audit-compacted = किसी ऐसे कुंजी-रोटेशन से पहले का कुछ इतिहास, जिसमें यह डिवाइस शामिल नहीं था, वापस नहीं पढ़ा जा सकता।
community-settings-sync-report = सिंक रिपोर्ट
community-settings-refresh = रीफ़्रेश
community-settings-audit-lede = इस कम्युनिटी में हुआ हर बदलाव, जिसने किया उसके हस्ताक्षर के साथ।

## The save bar

community-settings-saving-progress = सेव हो रहा है { $percent }%
community-settings-saving = सेव हो रहा है...
community-settings-save-before-closing = बंद करने से पहले बदलाव सेव या रीसेट करें
community-settings-unsaved = आपके बदलाव सेव नहीं हुए हैं
community-settings-reset = रीसेट
community-settings-save = बदलाव सेव करें

community-settings-unnamed = कम्युनिटी

## Sync Report

community-settings-report-reading = कंट्रोल प्लेन पढ़ा जा रहा है…
community-settings-report-flagged = देखने लायक
community-settings-report-full = पूरी रिपोर्ट
community-settings-report-lede = यह डिवाइस कम्युनिटी को कैसे पढ़ता है। सिर्फ़ वर्शन और छोटी ID, शेयर करना सुरक्षित है।
community-settings-report-close = बंद करें
community-settings-report-copy = रिपोर्ट कॉपी करें

## Leaving or deleting a community

community-settings-not-deleted = डिलीट नहीं हुई
community-settings-not-deleted-text = नाम मेल नहीं खाया, इसलिए कुछ नहीं बदला गया।
community-settings-delete-failed = डिलीट नहीं हो सकी
community-settings-leave-failed = छोड़ नहीं सके

## Relays

community-settings-auth-title = यह रिले AUTH इस्तेमाल करता है
community-settings-auth-text = AUTH रिले हर ऐप से उसकी Nostr कुंजी से साइन इन करवाते हैं। Vector आपके रूप में साइन इन करता है, इसलिए रिले हर बार कनेक्ट होने पर आपके npub को इस कम्युनिटी से जोड़ सकता है। AUTH के बिना रिले इस कम्युनिटी को सिर्फ़ Concord की गुमनाम कुंजियों से देखता है।

    तेज़ कनेक्शन और ज़्यादा प्राइवेसी के लिए बिना AUTH वाले रिले इस्तेमाल करें।
community-settings-relays-max = अधिकतम { $max } रिले।
community-settings-relays-checking = नए रिले जाँचे जा रहे हैं
community-settings-relay-refused = यह रिले कम्युनिटी को होस्ट नहीं कर सकता
community-settings-relay-cant-hold = { $relay } इस कम्युनिटी को नहीं रख सकता।
community-settings-move-title = कम्युनिटी को ले जाने से पहले
community-settings-move-text = { $cautions }<br><br>फिर भी ले जाएँ?
community-settings-move-anyway = फिर भी ले जाएँ
community-settings-moving = नए रिले पर ले जाया जा रहा है
community-settings-moved = सब लोग कम्युनिटी के साथ उसके नए रिले पर आ जाएँगे
community-settings-moved-gaps = ले जाया गया, कुछ कमियों के साथ
community-settings-unban-failed = अनबैन नहीं हो सका
community-settings-report-copied = सिंक रिपोर्ट कॉपी हो गई
community-settings-report-unread = रिपोर्ट पढ़ी नहीं जा सकी।
community-settings-audit-unread = ऑडिट लॉग पढ़ा नहीं जा सका।

## What could go wrong moving to these relays

community-settings-caution-throttled = { $relays } ने टेस्ट इवेंट की एक छोटी बौछार को धीमा कर दिया। रेट-लिमिट वाले रिले पर कम्युनिटी व्यस्त होने पर पोस्ट गँवा सकती है और सिंक से बाहर हो सकती है।
community-settings-caution-tor = { $count ->
    [one] { $relays } सिर्फ़ Tor से पहुँचा जा सकता है। Vector को Standard या I2P से इस्तेमाल करने वाले सदस्य उस तक नहीं पहुँच पाएँगे।
   *[other] { $relays } सिर्फ़ Tor से पहुँचे जा सकते हैं। Vector को Standard या I2P से इस्तेमाल करने वाले सदस्य उन तक नहीं पहुँच पाएँगे।
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } सिर्फ़ Tor से पहुँचा जा सकता है। Vector को Standard या I2P से इस्तेमाल करने वाले सदस्य उस तक नहीं पहुँच पाएँगे, और कोई दूसरा रिले न बचने पर वे यह कम्युनिटी खो देंगे।
   *[other] { $relays } सिर्फ़ Tor से पहुँचे जा सकते हैं। Vector को Standard या I2P से इस्तेमाल करने वाले सदस्य उन तक नहीं पहुँच पाएँगे, और कोई दूसरा रिले न बचने पर वे यह कम्युनिटी खो देंगे।
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } सिर्फ़ I2P से पहुँचा जा सकता है। Vector को Standard या Tor से इस्तेमाल करने वाले सदस्य उस तक नहीं पहुँच पाएँगे।
   *[other] { $relays } सिर्फ़ I2P से पहुँचे जा सकते हैं। Vector को Standard या Tor से इस्तेमाल करने वाले सदस्य उन तक नहीं पहुँच पाएँगे।
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } सिर्फ़ I2P से पहुँचा जा सकता है। Vector को Standard या Tor से इस्तेमाल करने वाले सदस्य उस तक नहीं पहुँच पाएँगे, और कोई दूसरा रिले न बचने पर वे यह कम्युनिटी खो देंगे।
   *[other] { $relays } सिर्फ़ I2P से पहुँचे जा सकते हैं। Vector को Standard या Tor से इस्तेमाल करने वाले सदस्य उन तक नहीं पहुँच पाएँगे, और कोई दूसरा रिले न बचने पर वे यह कम्युनिटी खो देंगे।
}

## Changing a community's icon or banner

community-art-upload-stopped = अपलोड रुक गया
community-art-icon-failed = आइकन अपडेट नहीं हो सका
community-art-pick-icon = कम्युनिटी आइकन चुनें
community-art-pick-image = इमेज चुनें
community-art-unreadable = वह इमेज पढ़ी नहीं जा सकी
