### hi: machine-drafted, awaiting review by native speakers.

audit-family-all = सभी एक्शन
audit-family-community = कम्युनिटी
audit-family-roles = रोल
audit-family-members = सदस्य
audit-family-channels = चैनल
audit-family-messages = मैसेज
audit-family-voice = वॉइस

audit-someone = किसी ने
audit-deleted-role = डिलीट किया गया रोल
audit-private-channel = एक प्राइवेट चैनल
audit-unknown-category = एक कैटेगरी
audit-permission-unknown = अनुमति { $bit }

audit-community-create = { $actor } ने कम्युनिटी बनाई
audit-community-update = { $actor } ने कम्युनिटी अपडेट की
audit-roles-activate = { $actor } ने कम्युनिटी में नया रोल सिस्टम चालू किया
audit-everyone-update = { $actor } ने { $role } रोल की अनुमतियाँ बदलीं
audit-role-create = { $actor } ने रोल { $role } बनाया
audit-role-update = { $actor } ने रोल { $role } अपडेट किया
audit-role-delete = { $actor } ने रोल { $role } डिलीट किया
audit-member-role-give = { $actor } ने { $member } को रोल { $role } दिया
audit-member-role-take = { $actor } ने { $member } से रोल { $role } वापस लिया
audit-member-roles-update = { $actor } ने { $member } के रोल बदले
audit-member-ban = { $actor } ने { $member } को बैन किया
audit-member-unban = { $actor } ने { $member } को अनबैन किया
audit-banlist-update = { $actor } ने बैन लिस्ट अपडेट की
audit-member-kick = { $actor } ने { $member } को किक किया
audit-member-timeout = { $actor } ने { $member } को टाइमआउट किया
audit-member-timeout-until = { $actor } ने { $member } को { $until } तक टाइमआउट किया
audit-member-timeout-remove = { $actor } ने { $member } का टाइमआउट हटाया
audit-nick-set-own = { $actor } ने अपना निकनेम { $nick } रखा
audit-nick-set = { $actor } ने { $member } का निकनेम { $nick } रखा
audit-nick-remove-own = { $actor } ने अपना निकनेम हटाया
audit-nick-remove = { $actor } ने { $member } का निकनेम हटाया
audit-channel-create = { $actor } ने चैनल { $channel } बनाया
audit-channel-create-private = { $actor } ने प्राइवेट चैनल { $channel } बनाया
audit-channel-create-voice = { $actor } ने वॉइस चैनल { $channel } बनाया
audit-channel-create-private-voice = { $actor } ने प्राइवेट वॉइस चैनल { $channel } बनाया
audit-channel-update = { $actor } ने चैनल { $channel } अपडेट किया
audit-channel-delete = { $actor } ने चैनल { $channel } डिलीट किया
audit-category-create = { $actor } ने कैटेगरी { $category } बनाई
audit-category-update = { $actor } ने कैटेगरी { $category } अपडेट की
audit-category-delete = { $actor } ने कैटेगरी { $category } डिलीट की
audit-overwrite-create = { $actor } ने { $channel } में { $target } के लिए अनुमतियाँ सेट कीं
audit-overwrite-update = { $actor } ने { $channel } में { $target } की अनुमतियाँ बदलीं
audit-overwrite-delete = { $actor } ने { $channel } में { $target } की अनुमतियाँ हटाईं
audit-channel-sync = { $actor } ने { $channel } को { $category } से सिंक किया
audit-channel-unsync = { $actor } ने { $channel } को उसकी कैटेगरी से अनसिंक किया
audit-message-pin = { $actor } ने { $channel } में { $author } का एक मैसेज पिन किया
audit-message-unpin = { $actor } ने { $channel } में { $author } का एक मैसेज अनपिन किया
audit-pins-update = { $actor } ने { $channel } में पिन किए गए मैसेज बदले
audit-message-delete = { $actor } ने { $channel } में { $author } का एक मैसेज डिलीट किया
audit-invite-create = { $count ->
    [one] { $actor } ने एक इन्वाइट लिंक बनाया
   *[other] { $actor } ने { $count } इन्वाइट लिंक बनाए
}
audit-invite-delete = { $count ->
    [one] { $actor } ने एक इन्वाइट लिंक रद्द किया
   *[other] { $actor } ने { $count } इन्वाइट लिंक रद्द किए
}
audit-keys-lockdown = { $actor } ने कम्युनिटी में लॉकडाउन लगाया और एन्क्रिप्शन कीज़ बदल दीं
audit-keys-rotate = { $actor } ने कम्युनिटी की एन्क्रिप्शन कीज़ बदलीं
audit-voice-mute = { $actor } ने { $channel } में { $member } को म्यूट किया
audit-voice-unmute = { $actor } ने { $channel } में { $member } को अनम्यूट किया
audit-voice-deafen = { $actor } ने { $channel } में { $member } का साउंड बंद किया
audit-voice-undeafen = { $actor } ने { $channel } में { $member } का साउंड चालू किया
audit-voice-move = { $actor } ने { $member } को { $channel } में मूव किया
audit-voice-disconnect = { $actor } ने { $member } को { $channel } से डिस्कनेक्ट किया
audit-unknown = { $actor } ने एक बदलाव किया

audit-view-chat = टेक्स्ट
audit-view-voice = वॉइस
audit-view-forum = फ़ोरम
audit-colour-none = कोई नहीं
audit-detail-rename = नाम: { $old } → { $new }
audit-detail-name = नाम: { $new }
audit-detail-description = विवरण बदला
audit-detail-description-removed = विवरण हटाया
audit-detail-topic = टॉपिक: { $topic }
audit-detail-topic-removed = टॉपिक हटाया
audit-detail-icon-added = आइकन जोड़ा
audit-detail-icon-removed = आइकन हटाया
audit-detail-icon-changed = आइकन बदला
audit-detail-banner-added = बैनर जोड़ा
audit-detail-banner-removed = बैनर हटाया
audit-detail-banner-changed = बैनर बदला
audit-detail-landing = नए सदस्यों को सबसे पहले { $channel } दिखेगा
audit-detail-landing-default = नए सदस्यों को सबसे पहले डिफ़ॉल्ट चैनल दिखेगा
audit-detail-system-off = जुड़ने और छोड़ने के मैसेज बंद किए
audit-detail-system = जुड़ने और छोड़ने के मैसेज { $channel } में आएँगे
audit-detail-system-default = जुड़ने और छोड़ने के मैसेज डिफ़ॉल्ट चैनल में आएँगे
audit-detail-relay-added = रिले { $relay } जोड़ा
audit-detail-relay-removed = रिले { $relay } हटाया
audit-detail-voice-relay-added = वॉइस रिले { $relay } जोड़ा
audit-detail-voice-relay-removed = वॉइस रिले { $relay } हटाया
audit-detail-recolour = रंग: { $old } → { $new }
audit-detail-colour = रंग: { $new }
audit-detail-permissions = अनुमतियाँ: { $list }
audit-detail-granted = दी गईं: { $list }
audit-detail-revoked = वापस ली गईं: { $list }
audit-detail-allowed = अनुमति दी गई: { $list }
audit-detail-unallowed = अब अनुमति नहीं: { $list }
audit-detail-denied = रोका गया: { $list }
audit-detail-undenied = अब रोक नहीं: { $list }
audit-detail-position = लिस्ट में इसकी जगह बदली
audit-detail-display = सदस्य सूची में अलग से दिखेगा
audit-detail-display-off = सदस्य सूची में अब अलग से नहीं दिखेगा
audit-detail-mentionable = कोई भी इसे मेंशन कर सकता है
audit-detail-mentionable-off = अब हर कोई इसे मेंशन नहीं कर सकता
audit-detail-view = टाइप: { $old } → { $new }
audit-detail-private = प्राइवेट किया
audit-detail-moved = { $category } में मूव किया
audit-detail-uncategorised = कैटेगरी से बाहर निकाला
audit-detail-role-added = { $role } जोड़ा
audit-detail-role-removed = { $role } हटाया
audit-detail-no-roles = कोई रोल नहीं है
audit-detail-roles = इनके पास ये रोल हैं: { $roles }
audit-detail-renick = निकनेम: { $old } → { $new }
audit-detail-nick-removed = पहले: { $old }
audit-detail-no-bans = किसी पर बैन नहीं है
audit-detail-bans = बैन किए गए: { $members }
audit-detail-partial = कम्युनिटी की एन्क्रिप्शन कीज़ बदलते समय इससे पहले का रिकॉर्ड समेट दिया गया था, इसलिए यह नहीं बताया जा सकता कि यहाँ क्या बदला था।

audit-just-now = अभी
audit-minutes-ago = { $count ->
    [one] एक मिनट पहले
   *[other] { $count } मिनट पहले
}
audit-today-at = आज, { $time }
audit-yesterday-at = कल, { $time }
