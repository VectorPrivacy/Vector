### hi: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = रोल लिस्ट
    .keys = रोल रोल लिस्ट क्रम रैंक बनाएँ अनुमतियाँ परमिशन roles role list order rank create permissions
roles-section-everyone-permissions = अनुमतियाँ
    .keys = सब everyone रोल अनुमतियाँ परमिशन बैन किक मैनेज role permissions ban kick manage
roles-section-role-display = डिस्प्ले
    .keys = रोल नाम रंग कलर एक्सेस चैनल दायरा role name colour color access channel scope
roles-section-role-permissions = अनुमतियाँ
    .keys = रोल अनुमतियाँ परमिशन बैन किक मैनेज role permissions ban kick manage
roles-section-role-members = सदस्य
    .keys = रोल सदस्य धारक देना असाइन role members holders assign give

## Permissions

roles-perm-manage-community = कम्युनिटी मैनेज करें
    .desc = कम्युनिटी का नाम, आइकन और विवरण बदलना।
roles-perm-manage-channels = चैनल मैनेज करें
    .desc = चैनल बनाना, उनका नाम बदलना और उन्हें डिलीट करना।
roles-perm-manage-roles = रोल मैनेज करें
    .desc = अपने से नीचे के रोल बनाना और एडिट करना, और उन्हें सदस्यों को देना।
roles-perm-create-invites = इन्वाइट बनाएँ
    .desc = इन्वाइट लिंक बनाना और लोगों को सीधे इन्वाइट करना।
roles-perm-view-audit-log = ऑडिट लॉग देखें
    .desc = मॉडरेशन और मैनेजमेंट की कार्रवाइयों का रिकॉर्ड देखना।
roles-perm-kick = सदस्यों को किक करें
    .desc = अपने से नीचे के सदस्यों को हटाना। किक किया गया सदस्य दोबारा जुड़ सकता है।
roles-perm-ban = सदस्यों को बैन करें
    .desc = अपने से नीचे के सदस्यों को बैन करना, यानी उन्हें म्यूट करना और हमेशा के लिए अलग कर देना।
roles-perm-manage-messages = मैसेज मैनेज करें
    .desc = अपने से नीचे के सदस्यों के मैसेज छिपाना।
roles-perm-pin = मैसेज पिन करें
    .desc = सबको दिखाने के लिए मैसेज को चैनल में पिन करना।
roles-perm-timeout = सदस्यों को टाइमआउट करें
    .desc = अपने से नीचे के सदस्यों को कुछ समय के लिए म्यूट करना।
roles-perm-manage-nicknames = निकनेम मैनेज करें
    .desc = अपने से नीचे के सदस्यों के निकनेम बदलना।
roles-perm-view-channels = चैनल देखें
    .desc = चैनल देखना और उनमें पोस्ट किया गया पढ़ना।
roles-perm-send = मैसेज भेजें
    .desc = चैनल में पोस्ट करना।
roles-perm-threads = थ्रेड में भेजें
    .desc = थ्रेड में जवाब देना।
roles-perm-attach = फ़ाइलें अटैच करें
    .desc = इमेज, वीडियो और फ़ाइलें शेयर करना।
roles-perm-react = रिएक्शन जोड़ें
    .desc = मैसेज पर रिएक्ट करना।
roles-perm-history = मैसेज हिस्ट्री पढ़ें
    .desc = चैनल दिखने से पहले जो पोस्ट किया गया था, उसे पढ़ना।
roles-perm-connect = कनेक्ट करें
    .desc = कॉल में जुड़ना।
roles-perm-speak = बोलें
    .desc = कॉल में बात करना।
roles-perm-video = वीडियो
    .desc = कॉल में अपना कैमरा या स्क्रीन शेयर करना।
roles-perm-priority = प्रायोरिटी स्पीकर
    .desc = दूसरों के बोलते समय भी सुना जाना।
roles-perm-mute = सदस्यों को म्यूट करें
    .desc = कॉल में अपने से नीचे के सदस्यों को म्यूट करना।
roles-perm-deafen = सदस्यों को डीफ़न करें
    .desc = कॉल में अपने से नीचे के सदस्यों की सुनने की क्षमता बंद करना।
roles-perm-move = सदस्यों को मूव करें
    .desc = अपने से नीचे के सदस्यों को कॉल के बीच ले जाना।
roles-perm-mention-everyone = @everyone मेंशन करें
    .desc = सबको एक साथ नोटिफ़िकेशन देना, और किसी भी रोल को मेंशन करना।
roles-perm-change-nickname = निकनेम बदलें
    .desc = इस कम्युनिटी में अपना नाम चुनना।

## The groups

roles-group-community = कम्युनिटी
roles-group-moderation = मॉडरेशन
roles-group-channels = चैनल
roles-group-voice = वॉइस
roles-group-chat = चैट

## The role list

roles-title = रोल
roles-loading = लोड हो रहा है...
roles-private-channel = एक प्राइवेट चैनल
roles-owner = ओनर
roles-none = अभी कोई रोल नहीं। सदस्यों को अनुमतियाँ देने के लिए एक बनाएँ।
roles-unnamed = बिना नाम का रोल
roles-held = { $count ->
    [one] { $count } सदस्य
   *[other] { $count } सदस्य
}
roles-held-everyone = सभी सदस्य
roles-upgrade-title = नए रोल उपलब्ध हैं
roles-upgrade-text = @everyone, चैनल और वॉइस अनुमतियाँ, और डिलीट किए जा सकने वाले रोल। हर रोल साथ आ जाता है, और प्राइवेट चैनल बनाए रखते हैं कि उन्हें कौन पढ़ सकता है।
roles-upgrade = स्विच करें
roles-create = रोल बनाएँ
roles-lede = सदस्यों को उनके हर रोल की अनुमतियाँ मिलती हैं। एक रोल सिर्फ़ अपने से नीचे के रोल मैनेज कर सकता है, इसलिए क्रम मायने रखता है: सजाने के लिए खींचें।
roles-count = { $max ->
    [one] { $max } में से { $count } रोल
   *[other] { $max } में से { $count } रोल
}

## One role's pages

roles-back = सभी रोल
roles-everyone-lede = किसी भी रोल से पहले हर सदस्य के पास क्या होता है। रोल इसमें जोड़ सकता है, घटा कभी नहीं सकता।
roles-custom-colour = कस्टम रंग
roles-preview-unnamed = नया रोल
roles-new = नया रोल
roles-read-only = यह रोल आपके अपने रोल के बराबर या उससे ऊपर है, इसलिए आप इसे देख तो सकते हैं पर बदल नहीं सकते।
roles-name = रोल का नाम
roles-colour = रोल का रंग
roles-display-separately = सदस्यों को अलग दिखाएँ
    .desc = इसके सदस्यों को सदस्य सूची में रोल के नाम के नीचे लिस्ट करें।
roles-mentionable = किसी को भी इस रोल को मेंशन करने दें
    .desc = वरना सिर्फ़ @everyone मेंशन कर सकने वाले सदस्य ही इसे नोटिफ़िकेशन देते हैं।
roles-access = एक्सेस
roles-access-every-channel = हर चैनल
roles-access-only = सिर्फ़ #{ $channel }
roles-access-hint = किसी प्राइवेट चैनल तक सीमित रोल उस चैनल की एक्सेस लिस्ट होता है: उसे रखने से ही कोई वहाँ पढ़ सकता है। रोल बन जाने के बाद इसे बदला नहीं जा सकता।
roles-access-scoped = सिर्फ़ #{ $channel }। यह रोल रखने से ही कोई उस चैनल को पढ़ सकता है।
roles-access-everywhere = हर चैनल।
roles-permissions-lede = आप सिर्फ़ वही अनुमतियाँ चालू कर सकते हैं जो आपके पास खुद हैं।
roles-all-hold = यह रोल पहले से सबके पास है।
roles-no-matches = कोई मिलान नहीं।
roles-cancel = रद्द करें
roles-adding = जोड़ा जा रहा है...
roles-add = जोड़ें
roles-add-count = { $count } जोड़ें
roles-nobody = यह रोल अभी किसी के पास नहीं है।
roles-remove = रोल से हटाएँ
roles-members = सदस्य
roles-add-members = सदस्य जोड़ें
roles-delete = रोल डिलीट करें

## Deleting a role

roles-new-name = नया रोल
roles-this-role = यह रोल
roles-delete-title = रोल डिलीट करें
roles-delete-text = { $holders ->
    [0] { $name } डिलीट करें? इसे पहले जैसा नहीं किया जा सकता।
    [one] { $name } डिलीट करें? जिस सदस्य के पास यह है वह इसकी अनुमतियाँ खो देगा। इसे पहले जैसा नहीं किया जा सकता।
   *[other] { $name } डिलीट करें? जिन { $holders } सदस्यों के पास यह है वे इसकी अनुमतियाँ खो देंगे। इसे पहले जैसा नहीं किया जा सकता।
}
roles-switch-title = नए रोल पर स्विच करें
roles-switch-text = @everyone, चैनल अनुमतियाँ और रोल डिलीट करना जोड़ता है। हर रोल साथ आ जाता है। पुराने Vector पर मौजूद सदस्यों के पास स्विच से पहले के रोल बने रहते हैं और अपडेट करने तक उन्हें बाद के बदलाव नहीं दिखेंगे।
roles-switch = स्विच करें
roles-name-required = रोल का नाम होना ज़रूरी है
roles-change-failed = रोल बदले नहीं जा सके
roles-holders-failed = इस रोल के धारक बदले नहीं जा सके
