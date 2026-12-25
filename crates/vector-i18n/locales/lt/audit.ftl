### lt: machine-drafted, awaiting review by native speakers.

audit-family-all = Visi veiksmai

audit-family-community = Bendruomenė

audit-family-roles = Rolės

audit-family-members = Nariai

audit-family-channels = Kanalai

audit-family-messages = Žinutės

audit-family-voice = Balsas

audit-someone = Kažkas

audit-deleted-role = ištrinta rolė

audit-private-channel = privatus kanalas

audit-unknown-category = kategorija

audit-permission-unknown = Leidimas { $bit }

audit-community-create = { $actor } sukūrė bendruomenę

audit-community-update = { $actor } atnaujino bendruomenę

audit-roles-activate = { $actor } perjungė bendruomenę į naująsias roles

audit-everyone-update = { $actor } pakeitė, ką gali { $role }

audit-role-create = { $actor } sukūrė rolę { $role }

audit-role-update = { $actor } atnaujino rolę { $role }

audit-role-delete = { $actor } ištrynė rolę { $role }

audit-member-role-give = { $actor } suteikė nariui { $member } rolę { $role }

audit-member-role-take = { $actor } atėmė rolę { $role } iš nario { $member }

audit-member-roles-update = { $actor } pakeitė nario { $member } roles

audit-member-ban = { $actor } užblokavo narį { $member }

audit-member-unban = { $actor } atblokavo narį { $member }

audit-banlist-update = { $actor } atnaujino užblokuotų narių sąrašą

audit-member-kick = { $actor } išmetė narį { $member }

audit-member-timeout = { $actor } laikinai nutildė narį { $member }

audit-member-timeout-until = { $actor } laikinai nutildė narį { $member } iki { $until }

audit-member-timeout-remove = { $actor } atšaukė nario { $member } laikiną nutildymą

audit-nick-set-own = { $actor } pasirinko slapyvardį { $nick }

audit-nick-set = { $actor } nustatė nariui { $member } slapyvardį { $nick }

audit-nick-remove-own = { $actor } pašalino savo slapyvardį

audit-nick-remove = { $actor } pašalino nario { $member } slapyvardį

audit-channel-create = { $actor } sukūrė kanalą { $channel }

audit-channel-create-private = { $actor } sukūrė privatų kanalą { $channel }

audit-channel-create-voice = { $actor } sukūrė balso kanalą { $channel }

audit-channel-create-private-voice = { $actor } sukūrė privatų balso kanalą { $channel }

audit-channel-update = { $actor } atnaujino kanalą { $channel }

audit-channel-delete = { $actor } ištrynė kanalą { $channel }

audit-category-create = { $actor } sukūrė kategoriją { $category }

audit-category-update = { $actor } atnaujino kategoriją { $category }

audit-category-delete = { $actor } ištrynė kategoriją { $category }

audit-overwrite-create = { $actor } nustatė leidimus ({ $target }, { $channel })

audit-overwrite-update = { $actor } pakeitė leidimus ({ $target }, { $channel })

audit-overwrite-delete = { $actor } išvalė leidimus ({ $target }, { $channel })

audit-channel-sync = { $actor } susiejo kanalą { $channel } su kategorija { $category }

audit-channel-unsync = { $actor } atsiejo kanalą { $channel } nuo jo kategorijos

audit-message-pin = { $actor } prisegė nario { $author } žinutę kanale { $channel }

audit-message-unpin = { $actor } atsegė nario { $author } žinutę kanale { $channel }

audit-pins-update = { $actor } pakeitė prisegtas žinutes kanale { $channel }

audit-message-delete = { $actor } ištrynė nario { $author } žinutę kanale { $channel }

audit-invite-create = { $count ->
    [1] { $actor } sukūrė kvietimo nuorodą
    [one] { $actor } sukūrė { $count } kvietimo nuorodą
    [few] { $actor } sukūrė { $count } kvietimo nuorodas
    [many] { $actor } sukūrė { $count } kvietimo nuorodos
   *[other] { $actor } sukūrė { $count } kvietimo nuorodų
}

audit-invite-delete = { $count ->
    [1] { $actor } panaikino kvietimo nuorodą
    [one] { $actor } panaikino { $count } kvietimo nuorodą
    [few] { $actor } panaikino { $count } kvietimo nuorodas
    [many] { $actor } panaikino { $count } kvietimo nuorodos
   *[other] { $actor } panaikino { $count } kvietimo nuorodų
}

audit-keys-lockdown = { $actor } užrakino bendruomenę ir atnaujino jos raktus

audit-keys-rotate = { $actor } atnaujino bendruomenės raktus

audit-voice-mute = { $actor } išjungė nario { $member } mikrofoną kanale { $channel }

audit-voice-unmute = { $actor } įjungė nario { $member } mikrofoną kanale { $channel }

audit-voice-deafen = { $actor } išjungė garsą nariui { $member } kanale { $channel }

audit-voice-undeafen = { $actor } įjungė garsą nariui { $member } kanale { $channel }

audit-voice-move = { $actor } perkėlė narį { $member } į kanalą { $channel }

audit-voice-disconnect = { $actor } atjungė narį { $member } nuo kanalo { $channel }

audit-unknown = { $actor } kažką pakeitė

audit-view-chat = Tekstas

audit-view-voice = Balsas

audit-view-forum = Forumas

audit-colour-none = nėra

audit-detail-rename = Pavadinimas: { $old } → { $new }

audit-detail-name = Pavadinimas: { $new }

audit-detail-description = Pakeistas aprašas

audit-detail-description-removed = Pašalintas aprašas

audit-detail-topic = Tema: { $topic }

audit-detail-topic-removed = Pašalinta tema

audit-detail-icon-added = Pridėta piktograma

audit-detail-icon-removed = Pašalinta piktograma

audit-detail-icon-changed = Pakeista piktograma

audit-detail-banner-added = Pridėtas viršelis

audit-detail-banner-removed = Pašalintas viršelis

audit-detail-banner-changed = Pakeistas viršelis

audit-detail-landing = Nauji nariai pradeda kanale { $channel }

audit-detail-landing-default = Nauji nariai pradeda numatytajame kanale

audit-detail-system-off = Išjungtos žinutės apie prisijungimą ir išėjimą

audit-detail-system = Žinutės apie prisijungimą ir išėjimą siunčiamos į kanalą { $channel }

audit-detail-system-default = Žinutės apie prisijungimą ir išėjimą siunčiamos į numatytąjį kanalą

audit-detail-relay-added = Pridėtas perdavimo serveris { $relay }

audit-detail-relay-removed = Pašalintas perdavimo serveris { $relay }

audit-detail-voice-relay-added = Pridėtas balso perdavimo serveris { $relay }

audit-detail-voice-relay-removed = Pašalintas balso perdavimo serveris { $relay }

audit-detail-recolour = Spalva: { $old } → { $new }

audit-detail-colour = Spalva: { $new }

audit-detail-permissions = Leidimai: { $list }

audit-detail-granted = Suteikta: { $list }

audit-detail-revoked = Atimta: { $list }

audit-detail-allowed = Leidžiama: { $list }

audit-detail-unallowed = Nebeleidžiama: { $list }

audit-detail-denied = Draudžiama: { $list }

audit-detail-undenied = Nebedraudžiama: { $list }

audit-detail-position = Pakeista vieta sąraše

audit-detail-display = Narių sąraše rodoma atskirai

audit-detail-display-off = Narių sąraše neberodoma atskirai

audit-detail-mentionable = Paminėti gali visi

audit-detail-mentionable-off = Paminėti gali nebe visi

audit-detail-view = Tipas: { $old } → { $new }

audit-detail-private = Kanalas tapo privatus

audit-detail-moved = Perkelta į kategoriją { $category }

audit-detail-uncategorised = Iškelta iš kategorijos

audit-detail-role-added = Pridėta rolė { $role }

audit-detail-role-removed = Pašalinta rolė { $role }

audit-detail-no-roles = Rolių neturi

audit-detail-roles = Turi roles: { $roles }

audit-detail-renick = Slapyvardis: { $old } → { $new }

audit-detail-nick-removed = Buvo { $old }

audit-detail-no-bans = Užblokuotų nėra

audit-detail-bans = Užblokuoti: { $members }

audit-detail-partial = Ankstesni įrašai buvo sutraukti atnaujinant bendruomenės raktus, todėl nežinoma, kas tiksliai pasikeitė.

audit-just-now = Ką tik

audit-minutes-ago = { $count ->
    [1] Prieš minutę
    [one] Prieš { $count } minutę
    [few] Prieš { $count } minutes
    [many] Prieš { $count } minutės
   *[other] Prieš { $count } minučių
}

audit-today-at = Šiandien, { $time }

audit-yesterday-at = Vakar, { $time }
