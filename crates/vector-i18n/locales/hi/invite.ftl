### hi: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = इस लिंक को एक नाम दें
invite-label-text = ज़रूरी नहीं है। नाम देने से पता चलता है कि लोग किस लिंक से जुड़े (जैसे “Reddit”, “Twitter”)। न देना हो तो खाली छोड़ दें।
invite-label-create = लिंक बनाएँ
invite-label-placeholder = नाम (वैकल्पिक)

## Progress

invite-creating = लिंक बन रहा है...
invite-revoking = रद्द हो रहा है…
invite-privatizing = कम्युनिटी को प्राइवेट किया जा रहा है
invite-privatized = कम्युनिटी अब प्राइवेट है
invite-privatize-failed = कम्युनिटी प्राइवेट नहीं हो सकी

## Making a community public or private through its links

invite-public-title = कम्युनिटी को पब्लिक करना है?
invite-public-text = इन्वाइट लिंक बनाने से यह कम्युनिटी <b>पब्लिक</b> हो जाएगी: जिसके पास भी लिंक हो, वह जुड़ सकता है। बाद में सारे लिंक रद्द करके आप इसे फिर प्राइवेट कर सकते हैं।
invite-public-confirm = पब्लिक करें
invite-private-title = कम्युनिटी को प्राइवेट करना है?
invite-private-text = आखिरी इन्वाइट लिंक रद्द करने से यह कम्युनिटी फिर <b>प्राइवेट</b> हो जाएगी। इसमें कुछ सेकंड लग सकते हैं।
invite-private-confirm = प्राइवेट करें

## Inviting people directly

invite-sending = { $count ->
    [one] { $count } व्यक्ति को इन्वाइट किया जा रहा है…
   *[other] { $count } लोगों को इन्वाइट किया जा रहा है…
}
invite-sent = { $count ->
    [one] { $count } व्यक्ति को इन्वाइट भेज दिया!
   *[other] { $count } लोगों को इन्वाइट भेज दिया!
}
invite-partial = { $ok } को इन्वाइट भेज दिया, { $failed } को नहीं भेजा जा सका।

## A community link's visibility tag

invite-public = पब्लिक
invite-private = प्राइवेट

## The invite screen

invite-public-tip = जिसके पास लिंक हो, वह जुड़ सकता है
invite-private-tip = सिर्फ़ इन्वाइट से, कोई पब्लिक लिंक नहीं
invite-view-others = { $count ->
    [one] { $count } और इन्वाइट देखें
   *[other] { $count } और इन्वाइट देखें
}
invite-member-links = { $count ->
    [one] { $name } का { $count } इन्वाइट लिंक चालू है
   *[other] { $name } के { $count } इन्वाइट लिंक चालू हैं
}
invite-none-yet = अभी कोई लिंक चालू नहीं है। लोगों को बुलाने के लिए एक लिंक बनाएँ।
invite-none-own = अभी आपका अपना कोई लिंक नहीं है। लोगों को बुलाने के लिए एक लिंक बनाएँ।
invite-links-title = इन्वाइट लिंक
invite-links-text = जिसके पास लिंक हो, वह जुड़ सकता है। कम्युनिटी को फिर प्राइवेट करने के लिए सारे लिंक रद्द करें।
invite-link-unlabelled = इन्वाइट · { $tail }
invite-link-joins = { $count ->
    [one] इस लिंक से { $count } सदस्य जुड़े
   *[other] इस लिंक से { $count } सदस्य जुड़े
}
invite-copy-link = लिंक कॉपी करें
invite-revoke-link = लिंक रद्द करें
invite-creating-short = बन रहा है…
invite-create-link = इन्वाइट लिंक बनाएँ
invite-title = { $name } में इन्वाइट करें
invite-lead = लोगों को अपनी कम्युनिटी में बुलाएँ।
invite-direct-title = सीधे इन्वाइट
invite-direct-text = इन्वाइट करने के लिए कॉन्टैक्ट चुनें, या किसी नए व्यक्ति को बुलाने के लिए उनका npub पेस्ट करें।
invite-send = { $count } को इन्वाइट करें
invite-done = हो गया
