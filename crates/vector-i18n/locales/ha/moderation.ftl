### ha: machine-drafted, awaiting review by native speakers.

moderation-title = Sa Ido

moderation-unnamed = Al'umma

moderation-epoch = Zamani { $epoch }

moderation-close = Rufe

moderation-tab-members = Membobi

moderation-tab-policies = Manufofi

moderation-search = Nemo membobi...

moderation-ago-unknown = ba a sani ba

moderation-ago-seconds = { $count }s

moderation-ago-minutes = { $count }m

moderation-ago-hours = { $count }h

moderation-ago-days = { $count }d

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }y

moderation-raid = { $count ->
    [one] Raid: asusu { $count } an yi masa alama.
   *[other] Raid: asusu { $count } an yi musu alama.
}

moderation-raid-cohort = { $count } sun wallafa “{ $sample }”.

moderation-raid-burst = { $count } sun shiga cikin { $span } tsakaninsu.

moderation-raid-unticked = Suna farawa ba tare da alamar ɗari ba, don haka su ne ake cirewa.

moderation-publishing = Ana wallafawa. Bar wannan a buɗe har sai ya kammala.

moderation-stat-members = Membobi

moderation-stat-trusted = Amintattu

moderation-stat-staff = Ma'aikata

moderation-stat-flagged = Masu alama

moderation-filter-all = Kowa

moderation-filter-removing = Ana cirewa

moderation-filter-staying = Za su zauna

moderation-kept-note = Ana riƙe kowa ta tsohuwa. Cire alamar wani don yanke shi a sauyin maɓalli na gaba.

moderation-no-match = Babu membobin da suka dace.

moderation-protected = Ana kare shi

moderation-badge-owner = Mamallaki

moderation-badge-you = Kai

moderation-badge-staff = Ma'aikaci

moderation-badge-regular = Na yau da kullum

moderation-badge-check = Duba

moderation-meta-here = yana nan <b>{ $age }</b>

moderation-meta-age-unknown = ba a san shekarunsa ba

moderation-meta-messages = { $count ->
    [one] saƙo <b>{ $count }</b>
   *[other] saƙonni <b>{ $count }</b>
}

moderation-meta-distinct = <b>{ $count }</b> daban-daban

moderation-meta-via = ta { $label }

moderation-staying = <b>{ $count }</b> za su zauna

moderation-removing = <b>{ $count }</b> ana cirewa

moderation-banlist = jerin hanawa { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Soke gayyata { $count }
   *[other] Soke gayyata { $count }
}

moderation-no-invites = Babu mahaɗan gayyata

moderation-remove-rotate = Cire { $count } & sauya maɓalli

moderation-rotate = Sauya maɓallai

moderation-ban-rotate-count = Hana { $count } shiga & sauya maɓalli

moderation-ban-rotate = Hana shiga & sauya maɓalli

moderation-banlist-full = { $room ->
    [one] Jerin hanawa yana ɗaukar { $max }; wuri { $room } ne kawai ya rage. Maimakon haka, sauya maɓallai: ba shi da iyaka.
   *[other] Jerin hanawa yana ɗaukar { $max }; wurare { $room } ne kawai suka rage. Maimakon haka, sauya maɓallai: ba shi da iyaka.
}

moderation-revoke-title = Soke kowane mahaɗin gayyata

moderation-revoke-text = { $count ->
    [one] A yi ritaya da mahaɗin gayyata na jama'a? Duk mai riƙe da shi ba zai iya shiga ba kuma. Membobin da ke ciki ba za su shafu ba.
   *[other] A yi ritaya da dukan mahaɗan gayyata na jama'a { $count }? Duk mai riƙe da ɗaya ba zai iya shiga ba kuma. Membobin da ke ciki ba za su shafu ba.
}

moderation-remove-title = Cire membobi & sauya maɓalli

moderation-remove-text = { $count ->
    [one] A cire memba { $count } daga al'umma, sannan a ƙirƙiri sabon zamani da { $kept } da suka rage ne kaɗai za su iya bi. Za a cire shi daga jerin membobin kowa kuma ya rasa damar shiga, ba tare da an hana shi shiga ba.
   *[other] A cire membobi { $count } daga al'umma, sannan a ƙirƙiri sabon zamani da { $kept } da suka rage ne kaɗai za su iya bi. Za a cire su daga jerin membobin kowa kuma su rasa damar shiga, ba tare da an hana su shiga ba.
}

moderation-remove-slow = Wannan yana wallafa cirewa ɗaya ga kowane memba, don haka { $count } zai ɗauki lokaci.

moderation-rotate-title = Sauya maɓallai

moderation-rotate-text = A ƙirƙiri sabon zamani ga kowa da ke cikin al'umma a yanzu. Yi amfani da wannan idan mahaɗin gayyata ya ɓoye amma membobin duka na gaske ne.

moderation-links-live = { $count ->
    [one] Mahaɗin gayyata 1 yana aiki har yanzu. Duk mai riƙe da shi zai iya sake shiga nan take bayan wannan. Soke shi tukuna.
   *[other] Mahaɗan gayyata { $count } suna aiki har yanzu. Duk mai riƙe da ɗaya zai iya sake shiga nan take bayan wannan. Soke su tukuna.
}

moderation-ban-title = Hana shiga da sauya maɓalli

moderation-ban-text = { $count ->
    [one] A hana memba { $count } shiga a sauya maɓallai a kewaye da shi. Za a saka shi a jerin hanawa, a ɗauke masa kowane matsayi, kuma ba zai iya sake shiga ba sai an cire hanawar.
   *[other] A hana membobi { $count } shiga a sauya maɓallai a kewaye da su. Za a saka su a jerin hanawa, a ɗauke musu kowane matsayi, kuma ba za su iya sake shiga ba sai an cire hanawar.
}

moderation-revoking = Ana soke mahaɗan gayyata…

moderation-revoked = { $count ->
    [one] An soke mahaɗin gayyata { $count }
   *[other] An soke mahaɗan gayyata { $count }
}

moderation-revoked-some = An soke { $count }, { $failed } sun kasa

moderation-revoke-failed = Ba a iya soke ba

moderation-banning = Ana hana { $count } shiga…

moderation-removing-progress = Ana cirewa { $done }/{ $total }

moderation-removing-percent = { $percent }% — bar wannan a buɗe har sai ya kammala.

moderation-rotating = Ana sauya maɓallai…

moderation-banned = An hana { $count } shiga an kuma sauya maɓallai.

moderation-removed = An cire { $count } an kuma sauya maɓallai.

moderation-removed-refused = An cire { $count } an kuma sauya maɓallai. { $refused } sun ƙi.

moderation-rotated = An sauya maɓallai.

moderation-ban-failed = Ba a iya hana shiga ba

moderation-ban-unrotated = An hana shiga, amma maɓallai BA a sauya su ba

moderation-ban-unrotated-text = { $count ->
    [one] An hana asusu { $count } shiga kuma ba zai iya wallafawa ba. Har yanzu yana riƙe da maɓallin yanzu kuma yana iya KARANTAWA har sai an sauya maɓalli. Yi amfani da Sauya maɓallai don kammalawa.
   *[other] An hana asusu { $count } shiga kuma ba za su iya wallafawa ba. Har yanzu suna riƙe da maɓallin yanzu kuma suna iya KARANTAWA har sai an sauya maɓalli. Yi amfani da Sauya maɓallai don kammalawa.
}

moderation-remove-failed = Ba a iya kammala cirewar ba

moderation-no-data = Babu bayanan sa ido.
