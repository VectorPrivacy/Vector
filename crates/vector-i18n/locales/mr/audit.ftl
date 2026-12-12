### mr: machine-drafted, awaiting review by native speakers.

audit-family-all = सर्व कृती
audit-family-community = कम्युनिटी
audit-family-roles = रोल
audit-family-members = सदस्य
audit-family-channels = चॅनेल
audit-family-messages = संदेश
audit-family-voice = व्हॉइस

audit-someone = कोणीतरी
audit-deleted-role = हटवलेला रोल
audit-private-channel = खाजगी चॅनेल
audit-unknown-category = एक श्रेणी
audit-permission-unknown = परवानगी { $bit }

audit-community-create = { $actor } ने कम्युनिटी तयार केली
audit-community-update = { $actor } ने कम्युनिटी अपडेट केली
audit-roles-activate = { $actor } ने कम्युनिटी नवीन रोलवर स्विच केली
audit-everyone-update = { $actor } ने { $role } काय करू शकतो ते बदलले
audit-role-create = { $actor } ने { $role } रोल तयार केला
audit-role-update = { $actor } ने { $role } रोल अपडेट केला
audit-role-delete = { $actor } ने { $role } रोल हटवला
audit-member-role-give = { $actor } ने { $member } ला { $role } रोल दिला
audit-member-role-take = { $actor } ने { $member } कडून { $role } काढून घेतला
audit-member-roles-update = { $actor } ने { $member } चे रोल बदलले
audit-member-ban = { $actor } ने { $member } ला बॅन केले
audit-member-unban = { $actor } ने { $member } चा बॅन हटवला
audit-banlist-update = { $actor } ने बॅन यादी अपडेट केली
audit-member-kick = { $actor } ने { $member } ला किक केले
audit-member-timeout = { $actor } ने { $member } ला टाइमआउट दिला
audit-member-timeout-until = { $actor } ने { $member } ला { $until } पर्यंत टाइमआउट दिला
audit-member-timeout-remove = { $actor } ने { $member } चा टाइमआउट हटवला
audit-nick-set-own = { $actor } ने स्वतःचे टोपणनाव { $nick } ठेवले
audit-nick-set = { $actor } ने { $member } चे टोपणनाव { $nick } ठेवले
audit-nick-remove-own = { $actor } ने स्वतःचे टोपणनाव काढले
audit-nick-remove = { $actor } ने { $member } चे टोपणनाव काढले
audit-channel-create = { $actor } ने { $channel } चॅनेल तयार केले
audit-channel-create-private = { $actor } ने { $channel } हे खाजगी चॅनेल तयार केले
audit-channel-create-voice = { $actor } ने { $channel } हे व्हॉइस चॅनेल तयार केले
audit-channel-create-private-voice = { $actor } ने { $channel } हे खाजगी व्हॉइस चॅनेल तयार केले
audit-channel-update = { $actor } ने { $channel } अपडेट केले
audit-channel-delete = { $actor } ने { $channel } चॅनेल हटवले
audit-category-create = { $actor } ने { $category } श्रेणी तयार केली
audit-category-update = { $actor } ने { $category } श्रेणी अपडेट केली
audit-category-delete = { $actor } ने { $category } श्रेणी हटवली
audit-overwrite-create = { $actor } ने { $channel } मध्ये { $target } साठी परवानग्या सेट केल्या
audit-overwrite-update = { $actor } ने { $channel } मध्ये { $target } साठीच्या परवानग्या बदलल्या
audit-overwrite-delete = { $actor } ने { $channel } मध्ये { $target } साठीच्या परवानग्या काढल्या
audit-channel-sync = { $actor } ने { $channel } ला { $category } शी सिंक केले
audit-channel-unsync = { $actor } ने { $channel } चे श्रेणीशी सिंक काढले
audit-message-pin = { $actor } ने { $channel } मध्ये { $author } यांचा संदेश पिन केला
audit-message-unpin = { $actor } ने { $channel } मध्ये { $author } यांच्या संदेशाची पिन काढली
audit-pins-update = { $actor } ने { $channel } मधील पिन बदलल्या
audit-message-delete = { $actor } ने { $channel } मध्ये { $author } यांचा संदेश हटवला
audit-invite-create = { $count ->
    [one] { $actor } ने एक आमंत्रण लिंक तयार केली
   *[other] { $actor } ने { $count } आमंत्रण लिंक तयार केल्या
}
audit-invite-delete = { $count ->
    [one] { $actor } ने एक आमंत्रण लिंक रद्द केली
   *[other] { $actor } ने { $count } आमंत्रण लिंक रद्द केल्या
}
audit-keys-lockdown = { $actor } ने कम्युनिटी लॉकडाउन केली आणि तिच्या कुंजी बदलल्या
audit-keys-rotate = { $actor } ने कम्युनिटीच्या कुंजी बदलल्या
audit-voice-mute = { $actor } ने { $channel } मध्ये { $member } ला म्यूट केले
audit-voice-unmute = { $actor } ने { $channel } मध्ये { $member } ला अनम्यूट केले
audit-voice-deafen = { $actor } ने { $channel } मध्ये { $member } ला डीफन केले
audit-voice-undeafen = { $actor } ने { $channel } मध्ये { $member } चे डीफन हटवले
audit-voice-move = { $actor } ने { $member } ला { $channel } मध्ये हलवले
audit-voice-disconnect = { $actor } ने { $member } ला { $channel } मधून डिस्कनेक्ट केले
audit-unknown = { $actor } ने एक बदल केला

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
audit-detail-landing = नवीन सदस्य { $channel } मध्ये सुरू करतात
audit-detail-landing-default = नवीन सदस्य डीफॉल्ट चॅनेलमध्ये सुरू करतात
audit-detail-system-off = सामील होणे आणि सोडून जाणे संदेश बंद केले
audit-detail-system = सामील होणे आणि सोडून जाणे संदेश { $channel } मध्ये जातात
audit-detail-system-default = सामील होणे आणि सोडून जाणे संदेश डीफॉल्ट चॅनेलमध्ये जातात
audit-detail-relay-added = रिले { $relay } जोडला
audit-detail-relay-removed = रिले { $relay } काढला
audit-detail-voice-relay-added = व्हॉइस रिले { $relay } जोडला
audit-detail-voice-relay-removed = व्हॉइस रिले { $relay } काढला
audit-detail-recolour = रंग: { $old } → { $new }
audit-detail-colour = रंग: { $new }
audit-detail-permissions = परवानग्या: { $list }
audit-detail-granted = दिल्या: { $list }
audit-detail-revoked = काढल्या: { $list }
audit-detail-allowed = अनुमत: { $list }
audit-detail-unallowed = आता अनुमत नाही: { $list }
audit-detail-denied = नाकारल्या: { $list }
audit-detail-undenied = आता नाकारलेल्या नाहीत: { $list }
audit-detail-position = यादीत हलवले
audit-detail-display = सदस्य यादीत स्वतंत्र दिसतो
audit-detail-display-off = सदस्य यादीत आता स्वतंत्र दिसत नाही
audit-detail-mentionable = कोणीही उल्लेख करू शकतो
audit-detail-mentionable-off = आता प्रत्येकाला उल्लेख करता येत नाही
audit-detail-view = प्रकार: { $old } → { $new }
audit-detail-private = खाजगी केले
audit-detail-moved = { $category } मध्ये हलवले
audit-detail-uncategorised = श्रेणीतून बाहेर हलवले
audit-detail-role-added = { $role } जोडला
audit-detail-role-removed = { $role } काढला
audit-detail-no-roles = कोणताही रोल नाही
audit-detail-roles = रोल: { $roles }
audit-detail-renick = टोपणनाव: { $old } → { $new }
audit-detail-nick-removed = पूर्वी { $old } होते
audit-detail-no-bans = कोणीही बॅन नाही
audit-detail-bans = बॅन केलेले: { $members }
audit-detail-partial = कम्युनिटीच्या कुंजी बदलल्या तेव्हा याआधीचे सर्व संक्षिप्त केले गेले, त्यामुळे यात काय बदलले ते माहीत नाही.

audit-just-now = आत्ताच
audit-minutes-ago = { $count ->
    [one] एक मिनिटापूर्वी
   *[other] { $count } मिनिटांपूर्वी
}
audit-today-at = आज { $time } वाजता
audit-yesterday-at = काल { $time } वाजता
