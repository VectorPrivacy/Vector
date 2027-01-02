### ne: machine-drafted, awaiting review by native speakers.

moderation-title = मोडरेसन

moderation-unnamed = समुदाय

moderation-epoch = कीको संस्करण { $epoch }

moderation-close = बन्द गर्नुहोस्

moderation-tab-members = सदस्यहरू

moderation-tab-policies = नियमहरू

moderation-search = सदस्य खोज्नुहोस्...

moderation-ago-unknown = थाहा छैन

moderation-ago-seconds = { $count } से.

moderation-ago-minutes = { $count } मि.

moderation-ago-hours = { $count } घ.

moderation-ago-days = { $count } दिन

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } वर्ष

moderation-raid = { $count ->
    [one] सामूहिक हमला: { $count } वटा खाता शङ्कास्पद देखियो।
   *[other] सामूहिक हमला: { $count } वटा खाता शङ्कास्पद देखिए।
}

moderation-raid-cohort = { $count } वटा खाताले “{ $sample }” पोस्ट गरे।

moderation-raid-burst = { $span } भित्रै { $count } जना जोडिए।

moderation-raid-unticked = तिनको टिक सुरुमै हटाइएको छ, त्यसैले हटाइने तिनै हुन्।

moderation-publishing = प्रकाशित हुँदै छ। नसकिएसम्म यो खुला राख्नुहोस्।

moderation-stat-members = सदस्य

moderation-stat-trusted = विश्वासिलो

moderation-stat-staff = स्टाफ

moderation-stat-flagged = शङ्कास्पद

moderation-filter-all = सबै

moderation-filter-removing = हटाइने

moderation-filter-staying = रहने

moderation-kept-note = सुरुमा सबै जना रहने गरी राखिएको छ। कसैलाई हटाउन टिक हटाउनुहोस्; अर्को पटक नयाँ की बनाउँदा उहाँको पहुँच बन्द हुन्छ।

moderation-no-match = मिल्ने कुनै सदस्य छैन।

moderation-protected = सुरक्षित

moderation-badge-owner = मालिक

moderation-badge-you = तपाईं

moderation-badge-staff = स्टाफ

moderation-badge-regular = नियमित

moderation-badge-check = जाँच्नुपर्ने

moderation-meta-here = <b>{ $age }</b> देखि यहाँ

moderation-meta-age-unknown = कहिले जोडिएको थाहा छैन

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> सन्देश
   *[other] <b>{ $count }</b> सन्देश
}

moderation-meta-distinct = <b>{ $count }</b> फरक-फरक

moderation-meta-via = लिङ्क: { $label }

moderation-staying = <b>{ $count }</b> जना रहने

moderation-removing = <b>{ $count }</b> जना हटाइने

moderation-banlist = ब्यान सूची { $count }/{ $max }

moderation-revoke = { $count ->
    [one] { $count } वटा निमन्त्रणा रद्द गर्नुहोस्
   *[other] { $count } वटा निमन्त्रणा रद्द गर्नुहोस्
}

moderation-no-invites = निमन्त्रणा लिङ्क छैन

moderation-remove-rotate = { $count } जना हटाएर नयाँ की बनाउनुहोस्

moderation-rotate = नयाँ की बनाउनुहोस्

moderation-ban-rotate-count = { $count } जना ब्यान गरेर नयाँ की बनाउनुहोस्

moderation-ban-rotate = ब्यान गरेर नयाँ की बनाउनुहोस्

moderation-banlist-full = { $room ->
    [one] ब्यान सूचीमा { $max } जना अटाउँछन्; अब { $room } जनाको ठाउँ मात्र बाँकी छ। बरु नयाँ की बनाउनुहोस्: त्यसमा कुनै सीमा छैन।
   *[other] ब्यान सूचीमा { $max } जना अटाउँछन्; अब { $room } जनाको ठाउँ मात्र बाँकी छ। बरु नयाँ की बनाउनुहोस्: त्यसमा कुनै सीमा छैन।
}

moderation-revoke-title = सबै निमन्त्रणा लिङ्क रद्द गर्नुहोस्

moderation-revoke-text = { $count ->
    [one] सार्वजनिक निमन्त्रणा लिङ्क रद्द गर्ने? त्यो लिङ्कबाट अब कोही जोडिन सक्दैन। अहिलेका सदस्यलाई कुनै असर पर्दैन।
   *[other] सबै { $count } वटा सार्वजनिक निमन्त्रणा लिङ्क रद्द गर्ने? ती लिङ्कबाट अब कोही जोडिन सक्दैन। अहिलेका सदस्यलाई कुनै असर पर्दैन।
}

moderation-remove-title = सदस्य हटाएर नयाँ की बनाउनुहोस्

moderation-remove-text = { $count ->
    [one] { $count } जना सदस्यलाई समुदायबाट हटाएर बाँकी { $kept } जनाले मात्र चलाउन सक्ने नयाँ की बनाउने? हटाइएका सदस्य सबैको सदस्य सूचीबाट हट्छन् र तिनको पहुँच बन्द हुन्छ, तर ब्यान भने हुँदैनन्।
   *[other] { $count } जना सदस्यलाई समुदायबाट हटाएर बाँकी { $kept } जनाले मात्र चलाउन सक्ने नयाँ की बनाउने? हटाइएका सदस्य सबैको सदस्य सूचीबाट हट्छन् र तिनको पहुँच बन्द हुन्छ, तर ब्यान भने हुँदैनन्।
}

moderation-remove-slow = हरेक सदस्यलाई छुट्टाछुट्टै हटाइन्छ, त्यसैले { $count } जनालाई हटाउन केही समय लाग्छ।

moderation-rotate-title = नयाँ की बनाउनुहोस्

moderation-rotate-text = अहिले समुदायमा भएका सबैका लागि नयाँ की बनाउने। निमन्त्रणा लिङ्क बाहिर चुहिएको छ तर सदस्य सबै साँचो छन् भने यो प्रयोग गर्नुहोस्।

moderation-links-live = { $count ->
    [one] { $count } वटा निमन्त्रणा लिङ्क अझै चालु छ। त्यो लिङ्क भएको जो कोही यसपछि तुरुन्तै फेरि जोडिन सक्छ। पहिले त्यसलाई रद्द गर्नुहोस्।
   *[other] { $count } वटा निमन्त्रणा लिङ्क अझै चालु छन्। ती लिङ्क भएको जो कोही यसपछि तुरुन्तै फेरि जोडिन सक्छ। पहिले तिनलाई रद्द गर्नुहोस्।
}

moderation-ban-title = ब्यान गरेर नयाँ की बनाउनुहोस्

moderation-ban-text = { $count ->
    [one] { $count } जना सदस्यलाई ब्यान गरेर नयाँ की बनाउने? ब्यान भएका सदस्य ब्यान सूचीमा पर्छन्, तिनका सबै रोल हट्छन्, र ब्यान नहटाएसम्म फेरि जोडिन सक्दैनन्।
   *[other] { $count } जना सदस्यलाई ब्यान गरेर नयाँ की बनाउने? ब्यान भएका सदस्य ब्यान सूचीमा पर्छन्, तिनका सबै रोल हट्छन्, र ब्यान नहटाएसम्म फेरि जोडिन सक्दैनन्।
}

moderation-revoking = निमन्त्रणा लिङ्क रद्द हुँदै छन्…

moderation-revoked = { $count ->
    [one] { $count } वटा निमन्त्रणा लिङ्क रद्द भयो
   *[other] { $count } वटा निमन्त्रणा लिङ्क रद्द भए
}

moderation-revoked-some = { $count } वटा रद्द भए, { $failed } वटा भएनन्

moderation-revoke-failed = रद्द गर्न सकिएन

moderation-banning = { $count } जनालाई ब्यान गरिँदै छ…

moderation-removing-progress = हटाइँदै छ { $done }/{ $total }

moderation-removing-percent = { $percent }% — नसकिएसम्म यो खुला राख्नुहोस्।

moderation-rotating = नयाँ की बनाइँदै छ…

moderation-banned = { $count } जनालाई ब्यान गरेर नयाँ की बनाइयो।

moderation-removed = { $count } जनालाई हटाएर नयाँ की बनाइयो।

moderation-removed-refused = { $count } जनालाई हटाएर नयाँ की बनाइयो। { $refused } जनालाई हटाउन मिलेन।

moderation-rotated = नयाँ की बनाइयो।

moderation-ban-failed = ब्यान गर्न सकिएन

moderation-ban-unrotated = ब्यान गरियो, तर नयाँ की बनेन

moderation-ban-unrotated-text = { $count ->
    [one] { $count } वटा खाता ब्यान भएको छ र पोस्ट गर्न सक्दैन। तर त्यससँग अहिलेको की अझै छ, त्यसैले नयाँ की नबनेसम्म सन्देश पढ्न सक्छ। काम पूरा गर्न “नयाँ की बनाउनुहोस्” थिच्नुहोस्।
   *[other] { $count } वटा खाता ब्यान भएका छन् र पोस्ट गर्न सक्दैनन्। तर तिनीहरूसँग अहिलेको की अझै छ, त्यसैले नयाँ की नबनेसम्म सन्देश पढ्न सक्छन्। काम पूरा गर्न “नयाँ की बनाउनुहोस्” थिच्नुहोस्।
}

moderation-remove-failed = हटाउने काम पूरा हुन सकेन

moderation-no-data = मोडरेसनको कुनै डेटा छैन।
