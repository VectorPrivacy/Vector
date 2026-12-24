### ne: machine-drafted, awaiting review by native speakers.

audit-family-all = सबै गतिविधि

audit-family-community = समुदाय

audit-family-roles = रोलहरू

audit-family-members = सदस्यहरू

audit-family-channels = च्यानलहरू

audit-family-messages = सन्देशहरू

audit-family-voice = भ्वाइस

audit-someone = अज्ञात व्यक्ति

audit-deleted-role = मेटाइएको

audit-private-channel = निजी

audit-unknown-category = अज्ञात

audit-permission-unknown = अनुमति { $bit }

audit-community-create = { $actor } ले समुदाय बनाउनुभयो

audit-community-update = { $actor } ले समुदाय अपडेट गर्नुभयो

audit-roles-activate = { $actor } ले समुदायमा नयाँ रोल प्रणाली लागू गर्नुभयो

audit-everyone-update = { $actor } ले { $role } रोलले गर्न पाउने कुराहरू बदल्नुभयो

audit-role-create = { $actor } ले { $role } रोल बनाउनुभयो

audit-role-update = { $actor } ले { $role } रोल अपडेट गर्नुभयो

audit-role-delete = { $actor } ले { $role } रोल मेटाउनुभयो

audit-member-role-give = { $actor } ले { $member } लाई { $role } रोल दिनुभयो

audit-member-role-take = { $actor } ले { $member } बाट { $role } रोल हटाउनुभयो

audit-member-roles-update = { $actor } ले { $member } का रोलहरू बदल्नुभयो

audit-member-ban = { $actor } ले { $member } लाई ब्यान गर्नुभयो

audit-member-unban = { $actor } ले { $member } को ब्यान हटाउनुभयो

audit-banlist-update = { $actor } ले ब्यान सूची अपडेट गर्नुभयो

audit-member-kick = { $actor } ले { $member } लाई निकाल्नुभयो

audit-member-timeout = { $actor } ले { $member } लाई टाइमआउट दिनुभयो

audit-member-timeout-until = { $actor } ले { $member } लाई टाइमआउट दिनुभयो, { $until } सम्म

audit-member-timeout-remove = { $actor } ले { $member } को टाइमआउट हटाउनुभयो

audit-nick-set-own = { $actor } ले आफ्नो निकनेम { $nick } राख्नुभयो

audit-nick-set = { $actor } ले { $member } को निकनेम { $nick } राख्नुभयो

audit-nick-remove-own = { $actor } ले आफ्नो निकनेम हटाउनुभयो

audit-nick-remove = { $actor } ले { $member } को निकनेम हटाउनुभयो

audit-channel-create = { $actor } ले { $channel } च्यानल बनाउनुभयो

audit-channel-create-private = { $actor } ले निजी च्यानल { $channel } बनाउनुभयो

audit-channel-create-voice = { $actor } ले भ्वाइस च्यानल { $channel } बनाउनुभयो

audit-channel-create-private-voice = { $actor } ले निजी भ्वाइस च्यानल { $channel } बनाउनुभयो

audit-channel-update = { $actor } ले { $channel } च्यानल अपडेट गर्नुभयो

audit-channel-delete = { $actor } ले { $channel } च्यानल मेटाउनुभयो

audit-category-create = { $actor } ले { $category } वर्ग बनाउनुभयो

audit-category-update = { $actor } ले { $category } वर्ग अपडेट गर्नुभयो

audit-category-delete = { $actor } ले { $category } वर्ग मेटाउनुभयो

audit-overwrite-create = { $actor } ले { $target } का लागि अनुमति तोक्नुभयो ({ $channel })

audit-overwrite-update = { $actor } ले { $target } का अनुमतिहरू बदल्नुभयो ({ $channel })

audit-overwrite-delete = { $actor } ले { $target } का अनुमतिहरू हटाउनुभयो ({ $channel })

audit-channel-sync = { $actor } ले { $channel } च्यानललाई { $category } वर्गसँग सिंक गर्नुभयो

audit-channel-unsync = { $actor } ले { $channel } च्यानलको वर्गसँगको सिंक हटाउनुभयो

audit-message-pin = { $actor } ले { $channel } च्यानलमा { $author } को सन्देश पिन गर्नुभयो

audit-message-unpin = { $actor } ले { $channel } च्यानलमा { $author } को सन्देशको पिन हटाउनुभयो

audit-pins-update = { $actor } ले { $channel } च्यानलका पिनहरू बदल्नुभयो

audit-message-delete = { $actor } ले { $channel } च्यानलमा { $author } को सन्देश मेटाउनुभयो

audit-invite-create = { $count ->
    [one] { $actor } ले निमन्त्रणा लिङ्क बनाउनुभयो
   *[other] { $actor } ले { $count } वटा निमन्त्रणा लिङ्क बनाउनुभयो
}

audit-invite-delete = { $count ->
    [one] { $actor } ले निमन्त्रणा लिङ्क रद्द गर्नुभयो
   *[other] { $actor } ले { $count } वटा निमन्त्रणा लिङ्क रद्द गर्नुभयो
}

audit-keys-lockdown = { $actor } ले समुदायमा लकडाउन लगाएर इन्क्रिप्सनको नयाँ की बनाउनुभयो

audit-keys-rotate = { $actor } ले समुदायको इन्क्रिप्सनको नयाँ की बनाउनुभयो

audit-voice-mute = { $actor } ले { $channel } च्यानलमा { $member } लाई म्युट गर्नुभयो

audit-voice-unmute = { $actor } ले { $channel } च्यानलमा { $member } को म्युट हटाउनुभयो

audit-voice-deafen = { $actor } ले { $channel } च्यानलमा { $member } को आवाज बन्द गर्नुभयो

audit-voice-undeafen = { $actor } ले { $channel } च्यानलमा { $member } को आवाज खोल्नुभयो

audit-voice-move = { $actor } ले { $member } लाई { $channel } च्यानलमा सार्नुभयो

audit-voice-disconnect = { $actor } ले { $member } लाई { $channel } च्यानलबाट डिस्कनेक्ट गर्नुभयो

audit-unknown = { $actor } ले केही परिवर्तन गर्नुभयो

audit-view-chat = टेक्स्ट

audit-view-voice = भ्वाइस

audit-view-forum = फोरम

audit-colour-none = छैन

audit-detail-rename = नाम: { $old } → { $new }

audit-detail-name = नाम: { $new }

audit-detail-description = विवरण बदलियो

audit-detail-description-removed = विवरण हटाइयो

audit-detail-topic = विषय: { $topic }

audit-detail-topic-removed = विषय हटाइयो

audit-detail-icon-added = आइकन थपियो

audit-detail-icon-removed = आइकन हटाइयो

audit-detail-icon-changed = आइकन बदलियो

audit-detail-banner-added = ब्यानर थपियो

audit-detail-banner-removed = ब्यानर हटाइयो

audit-detail-banner-changed = ब्यानर बदलियो

audit-detail-landing = नयाँ सदस्यका लागि सुरुमा { $channel } च्यानल खुल्छ

audit-detail-landing-default = नयाँ सदस्यका लागि सुरुमा डिफल्ट च्यानल खुल्छ

audit-detail-system-off = सदस्य जोडिँदा र छोड्दा आउने सन्देश बन्द गरियो

audit-detail-system = सदस्य जोडिँदा र छोड्दा { $channel } च्यानलमा सन्देश जान्छ

audit-detail-system-default = सदस्य जोडिँदा र छोड्दा डिफल्ट च्यानलमा सन्देश जान्छ

audit-detail-relay-added = { $relay } रिले थपियो

audit-detail-relay-removed = { $relay } रिले हटाइयो

audit-detail-voice-relay-added = { $relay } भ्वाइस रिले थपियो

audit-detail-voice-relay-removed = { $relay } भ्वाइस रिले हटाइयो

audit-detail-recolour = रङ: { $old } → { $new }

audit-detail-colour = रङ: { $new }

audit-detail-permissions = अनुमतिहरू: { $list }

audit-detail-granted = दिइयो: { $list }

audit-detail-revoked = फिर्ता लिइयो: { $list }

audit-detail-allowed = अनुमति दिइयो: { $list }

audit-detail-unallowed = अब अनुमति छैन: { $list }

audit-detail-denied = रोक लगाइयो: { $list }

audit-detail-undenied = अब रोक छैन: { $list }

audit-detail-position = सूचीमा ठाउँ सारियो

audit-detail-display = सदस्य सूचीमा छुट्टै देखिन्छ

audit-detail-display-off = सदस्य सूचीमा अब छुट्टै देखिँदैन

audit-detail-mentionable = जो कोहीले मेन्सन गर्न सक्छ

audit-detail-mentionable-off = अब सबैले मेन्सन गर्न सक्दैनन्

audit-detail-view = प्रकार: { $old } → { $new }

audit-detail-private = निजी बनाइयो

audit-detail-moved = { $category } वर्गमा सारियो

audit-detail-uncategorised = वर्गबाट बाहिर निकालियो

audit-detail-role-added = { $role } रोल थपियो

audit-detail-role-removed = { $role } रोल हटाइयो

audit-detail-no-roles = कुनै रोल छैन

audit-detail-roles = भएका रोल: { $roles }

audit-detail-renick = निकनेम: { $old } → { $new }

audit-detail-nick-removed = पहिलेको निकनेम: { $old }

audit-detail-no-bans = कसैलाई पनि ब्यान गरिएको छैन

audit-detail-bans = ब्यान गरिएका: { $members }

audit-detail-partial = समुदायको इन्क्रिप्सनको नयाँ की बनाउँदा यसअघिको विवरण छोट्याइएको थियो, त्यसैले यसले के बदल्यो थाहा छैन।

audit-just-now = भर्खरै

audit-minutes-ago = { $count ->
    [one] एक मिनेटअघि
   *[other] { $count } मिनेटअघि
}

audit-today-at = आज, { $time }

audit-yesterday-at = हिजो, { $time }
