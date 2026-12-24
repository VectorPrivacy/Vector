### mr: machine-drafted, awaiting review by native speakers.

audit-family-all = सर्व कृती
audit-family-community = कम्युनिटी
audit-family-roles = रोल
audit-family-members = सदस्य
audit-family-channels = चॅनल
audit-family-messages = संदेश
audit-family-voice = व्हॉइस

audit-someone = कोणीतरी
audit-deleted-role = हटवलेला रोल
audit-private-channel = एक खाजगी चॅनल
audit-unknown-category = एक कॅटेगरी
audit-permission-unknown = परवानगी { $bit }

audit-community-create = { $actor } यांनी कम्युनिटी तयार केली
audit-community-update = { $actor } यांनी कम्युनिटी अपडेट केली
audit-roles-activate = { $actor } यांनी कम्युनिटीत नवीन रोल सुरू केले
audit-everyone-update = { $actor } यांनी { $role } रोलच्या परवानग्या बदलल्या
audit-role-create = { $actor } यांनी { $role } रोल तयार केला
audit-role-update = { $actor } यांनी { $role } रोल अपडेट केला
audit-role-delete = { $actor } यांनी { $role } रोल हटवला
audit-member-role-give = { $actor } यांनी { $member } यांना { $role } रोल दिला
audit-member-role-take = { $actor } यांनी { $member } यांचा { $role } रोल काढून घेतला
audit-member-roles-update = { $actor } यांनी { $member } यांचे रोल बदलले
audit-member-ban = { $actor } यांनी { $member } यांना बॅन केले
audit-member-unban = { $actor } यांनी { $member } यांचा बॅन काढला
audit-banlist-update = { $actor } यांनी बॅन यादी अपडेट केली
audit-member-kick = { $actor } यांनी { $member } यांना काढून टाकले
audit-member-timeout = { $actor } यांनी { $member } यांना टाइमआउट दिला
audit-member-timeout-until = { $actor } यांनी { $member } यांना { $until } पर्यंत टाइमआउट दिला
audit-member-timeout-remove = { $actor } यांनी { $member } यांचा टाइमआउट काढला
audit-nick-set-own = { $actor } यांनी स्वतःचे टोपणनाव बदलून { $nick } ठेवले
audit-nick-set = { $actor } यांनी { $member } यांचे टोपणनाव बदलून { $nick } ठेवले
audit-nick-remove-own = { $actor } यांनी स्वतःचे टोपणनाव काढले
audit-nick-remove = { $actor } यांनी { $member } यांचे टोपणनाव काढले
audit-channel-create = { $actor } यांनी { $channel } चॅनल तयार केले
audit-channel-create-private = { $actor } यांनी { $channel } हे खाजगी चॅनल तयार केले
audit-channel-create-voice = { $actor } यांनी { $channel } हे व्हॉइस चॅनल तयार केले
audit-channel-create-private-voice = { $actor } यांनी { $channel } हे खाजगी व्हॉइस चॅनल तयार केले
audit-channel-update = { $actor } यांनी { $channel } चॅनल अपडेट केले
audit-channel-delete = { $actor } यांनी { $channel } चॅनल हटवले
audit-category-create = { $actor } यांनी { $category } कॅटेगरी तयार केली
audit-category-update = { $actor } यांनी { $category } कॅटेगरी अपडेट केली
audit-category-delete = { $actor } यांनी { $category } कॅटेगरी हटवली
audit-overwrite-create = { $actor } यांनी { $channel } चॅनलमध्ये { $target } साठी परवानग्या ठरवल्या
audit-overwrite-update = { $actor } यांनी { $channel } चॅनलमधील { $target } साठीच्या परवानग्या बदलल्या
audit-overwrite-delete = { $actor } यांनी { $channel } चॅनलमधील { $target } साठीच्या परवानग्या काढल्या
audit-channel-sync = { $actor } यांनी { $channel } चॅनल { $category } कॅटेगरीशी सिंक केले
audit-channel-unsync = { $actor } यांनी { $channel } चॅनलचे कॅटेगरीशी असलेले सिंक बंद केले
audit-message-pin = { $actor } यांनी { $channel } चॅनलमध्ये { $author } यांचा मेसेज पिन केला
audit-message-unpin = { $actor } यांनी { $channel } चॅनलमधील { $author } यांचा मेसेज अनपिन केला
audit-pins-update = { $actor } यांनी { $channel } चॅनलमधील पिन केलेले मेसेज बदलले
audit-message-delete = { $actor } यांनी { $channel } चॅनलमधील { $author } यांचा मेसेज हटवला
audit-invite-create = { $count ->
    [one] { $actor } यांनी एक आमंत्रण लिंक तयार केली
   *[other] { $actor } यांनी { $count } आमंत्रण लिंक तयार केल्या
}
audit-invite-delete = { $count ->
    [one] { $actor } यांनी एक आमंत्रण लिंक रद्द केली
   *[other] { $actor } यांनी { $count } आमंत्रण लिंक रद्द केल्या
}
audit-keys-lockdown = { $actor } यांनी कम्युनिटीत लॉकडाउन लावला आणि कम्युनिटीच्या की बदलल्या
audit-keys-rotate = { $actor } यांनी कम्युनिटीच्या की बदलल्या
audit-voice-mute = { $actor } यांनी { $channel } चॅनलमध्ये { $member } यांना म्यूट केले
audit-voice-unmute = { $actor } यांनी { $channel } चॅनलमध्ये { $member } यांना अनम्यूट केले
audit-voice-deafen = { $actor } यांनी { $channel } चॅनलमध्ये { $member } यांच्यासाठी आवाज बंद केला
audit-voice-undeafen = { $actor } यांनी { $channel } चॅनलमध्ये { $member } यांच्यासाठी आवाज पुन्हा सुरू केला
audit-voice-move = { $actor } यांनी { $member } यांना { $channel } चॅनलमध्ये हलवले
audit-voice-disconnect = { $actor } यांनी { $member } यांना { $channel } चॅनलमधून डिस्कनेक्ट केले
audit-unknown = { $actor } यांनी एक बदल केला

audit-view-chat = मजकूर
audit-view-voice = व्हॉइस
audit-view-forum = फोरम
audit-colour-none = काहीही नाही
audit-detail-rename = नाव: { $old } → { $new }
audit-detail-name = नाव: { $new }
audit-detail-description = वर्णन बदलले
audit-detail-description-removed = वर्णन काढले
audit-detail-topic = विषय: { $topic }
audit-detail-topic-removed = विषय काढला
audit-detail-icon-added = आयकॉन जोडला
audit-detail-icon-removed = आयकॉन काढला
audit-detail-icon-changed = आयकॉन बदलला
audit-detail-banner-added = बॅनर जोडला
audit-detail-banner-removed = बॅनर काढला
audit-detail-banner-changed = बॅनर बदलला
audit-detail-landing = नवीन सदस्यांना आधी { $channel } चॅनल दिसेल
audit-detail-landing-default = नवीन सदस्यांना आधी डीफॉल्ट चॅनल दिसेल
audit-detail-system-off = सदस्य आल्या-गेल्याचे मेसेज बंद केले
audit-detail-system = सदस्य आल्या-गेल्याचे मेसेज { $channel } चॅनलमध्ये येतील
audit-detail-system-default = सदस्य आल्या-गेल्याचे मेसेज डीफॉल्ट चॅनलमध्ये येतील
audit-detail-relay-added = रिले जोडला: { $relay }
audit-detail-relay-removed = रिले काढला: { $relay }
audit-detail-voice-relay-added = व्हॉइस रिले जोडला: { $relay }
audit-detail-voice-relay-removed = व्हॉइस रिले काढला: { $relay }
audit-detail-recolour = रंग: { $old } → { $new }
audit-detail-colour = रंग: { $new }
audit-detail-permissions = परवानग्या: { $list }
audit-detail-granted = दिलेल्या परवानग्या: { $list }
audit-detail-revoked = काढून घेतलेल्या परवानग्या: { $list }
audit-detail-allowed = परवानगी आहे: { $list }
audit-detail-unallowed = आता परवानगी नाही: { $list }
audit-detail-denied = मनाई आहे: { $list }
audit-detail-undenied = आता मनाई नाही: { $list }
audit-detail-position = यादीतील जागा बदलली
audit-detail-display = सदस्यांच्या यादीत वेगळा दाखवला जातो
audit-detail-display-off = सदस्यांच्या यादीत आता वेगळा दाखवला जात नाही
audit-detail-mentionable = कोणीही याला मेन्शन करू शकते
audit-detail-mentionable-off = आता सर्वांना याला मेन्शन करता येत नाही
audit-detail-view = प्रकार: { $old } → { $new }
audit-detail-private = खाजगी केले
audit-detail-moved = { $category } कॅटेगरीत हलवले
audit-detail-uncategorised = कॅटेगरीतून बाहेर काढले
audit-detail-role-added = रोल जोडला: { $role }
audit-detail-role-removed = रोल काढला: { $role }
audit-detail-no-roles = कोणताही रोल नाही
audit-detail-roles = रोल: { $roles }
audit-detail-renick = टोपणनाव: { $old } → { $new }
audit-detail-nick-removed = आधीचे टोपणनाव: { $old }
audit-detail-no-bans = कोणालाही बॅन केलेले नाही
audit-detail-bans = बॅन केलेले: { $members }
audit-detail-partial = कम्युनिटीच्या की बदलल्या तेव्हा याआधीची नोंद थोडक्यात साठवली गेली, त्यामुळे येथे नेमके काय बदलले ते सांगता येत नाही.

audit-just-now = आत्ताच
audit-minutes-ago = { $count ->
    [one] एका मिनिटापूर्वी
   *[other] { $count } मिनिटांपूर्वी
}
audit-today-at = आज { $time } वाजता
audit-yesterday-at = काल { $time } वाजता
