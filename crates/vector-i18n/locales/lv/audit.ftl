### lv: machine-drafted, awaiting review by native speakers.

audit-family-all = Visas darbības

audit-family-community = Kopiena

audit-family-roles = Lomas

audit-family-members = Dalībnieki

audit-family-channels = Kanāli

audit-family-messages = Ziņas

audit-family-voice = Balss

audit-someone = Kāds

audit-deleted-role = dzēsta loma

audit-private-channel = privāts kanāls

audit-unknown-category = kategorija

audit-permission-unknown = Atļauja { $bit }

audit-community-create = { $actor } izveidoja kopienu

audit-community-update = { $actor } atjaunināja kopienas informāciju

audit-roles-activate = { $actor } pārslēdza kopienu uz jaunajām lomām

audit-everyone-update = { $actor } mainīja, ko drīkst darīt { $role }

audit-role-create = { $actor } izveidoja lomu { $role }

audit-role-update = { $actor } mainīja lomu { $role }

audit-role-delete = { $actor } izdzēsa lomu { $role }

audit-member-role-give = { $actor } piešķīra dalībniekam { $member } lomu { $role }

audit-member-role-take = { $actor } atņēma dalībniekam { $member } lomu { $role }

audit-member-roles-update = { $actor } mainīja lomas dalībniekam { $member }

audit-member-ban = { $actor } bloķēja dalībnieku { $member }

audit-member-unban = { $actor } atbloķēja dalībnieku { $member }

audit-banlist-update = { $actor } mainīja bloķēto sarakstu

audit-member-kick = { $actor } izmeta dalībnieku { $member }

audit-member-timeout = { $actor } apklusināja dalībnieku { $member } uz laiku

audit-member-timeout-until = { $actor } apklusināja dalībnieku { $member } līdz { $until }

audit-member-timeout-remove = { $actor } atcēla pagaidu klusumu dalībniekam { $member }

audit-nick-set-own = { $actor } mainīja savu segvārdu uz { $nick }

audit-nick-set = { $actor } mainīja segvārdu dalībniekam { $member } uz { $nick }

audit-nick-remove-own = { $actor } noņēma savu segvārdu

audit-nick-remove = { $actor } noņēma segvārdu dalībniekam { $member }

audit-channel-create = { $actor } izveidoja kanālu { $channel }

audit-channel-create-private = { $actor } izveidoja privāto kanālu { $channel }

audit-channel-create-voice = { $actor } izveidoja balss kanālu { $channel }

audit-channel-create-private-voice = { $actor } izveidoja privāto balss kanālu { $channel }

audit-channel-update = { $actor } mainīja kanālu { $channel }

audit-channel-delete = { $actor } izdzēsa kanālu { $channel }

audit-category-create = { $actor } izveidoja kategoriju { $category }

audit-category-update = { $actor } mainīja kategoriju { $category }

audit-category-delete = { $actor } izdzēsa kategoriju { $category }

audit-overwrite-create = { $actor } iestatīja atļaujas ({ $target }) šeit: { $channel }

audit-overwrite-update = { $actor } mainīja atļaujas ({ $target }) šeit: { $channel }

audit-overwrite-delete = { $actor } notīrīja atļaujas ({ $target }) šeit: { $channel }

audit-channel-sync = { $actor } sinhronizēja kanālu { $channel } ar kategoriju { $category }

audit-channel-unsync = { $actor } pārtrauca kanāla { $channel } sinhronizāciju ar tā kategoriju

audit-message-pin = { $actor } piesprauda ziņu kanālā { $channel } (autors: { $author })

audit-message-unpin = { $actor } atsprauda ziņu kanālā { $channel } (autors: { $author })

audit-pins-update = { $actor } mainīja piesprausto ziņu sarakstu kanālā { $channel }

audit-message-delete = { $actor } izdzēsa ziņu kanālā { $channel } (autors: { $author })

audit-invite-create = { $count ->
    [1] { $actor } izveidoja ielūguma saiti
    [zero] { $actor } izveidoja { $count } ielūguma saites
    [one] { $actor } izveidoja { $count } ielūguma saiti
   *[other] { $actor } izveidoja { $count } ielūguma saites
}

audit-invite-delete = { $count ->
    [1] { $actor } atsauca ielūguma saiti
    [zero] { $actor } atsauca { $count } ielūguma saites
    [one] { $actor } atsauca { $count } ielūguma saiti
   *[other] { $actor } atsauca { $count } ielūguma saites
}

audit-keys-lockdown = { $actor } ierobežoja piekļuvi kopienai un nomainīja tās atslēgas

audit-keys-rotate = { $actor } nomainīja kopienas atslēgas

audit-voice-mute = { $actor } izslēdza mikrofonu dalībniekam { $member } kanālā { $channel }

audit-voice-unmute = { $actor } ieslēdza mikrofonu dalībniekam { $member } kanālā { $channel }

audit-voice-deafen = { $actor } izslēdza skaņu dalībniekam { $member } kanālā { $channel }

audit-voice-undeafen = { $actor } ieslēdza skaņu dalībniekam { $member } kanālā { $channel }

audit-voice-move = { $actor } pārvietoja dalībnieku { $member } uz kanālu { $channel }

audit-voice-disconnect = { $actor } atvienoja dalībnieku { $member } no zvana kanālā { $channel }

audit-unknown = { $actor } kaut ko mainīja

audit-view-chat = Teksts

audit-view-voice = Balss

audit-view-forum = Forums

audit-colour-none = nav

audit-detail-rename = Nosaukums: { $old } → { $new }

audit-detail-name = Nosaukums: { $new }

audit-detail-description = Mainīts apraksts

audit-detail-description-removed = Noņemts apraksts

audit-detail-topic = Temats: { $topic }

audit-detail-topic-removed = Noņemts temats

audit-detail-icon-added = Pievienota ikona

audit-detail-icon-removed = Noņemta ikona

audit-detail-icon-changed = Mainīta ikona

audit-detail-banner-added = Pievienots vāka attēls

audit-detail-banner-removed = Noņemts vāka attēls

audit-detail-banner-changed = Mainīts vāka attēls

audit-detail-landing = Jaunie dalībnieki sāk kanālā { $channel }

audit-detail-landing-default = Jaunie dalībnieki sāk noklusējuma kanālā

audit-detail-system-off = Izslēgtas ziņas par pievienošanos un aiziešanu

audit-detail-system = Ziņas par pievienošanos un aiziešanu nonāk kanālā { $channel }

audit-detail-system-default = Ziņas par pievienošanos un aiziešanu nonāk noklusējuma kanālā

audit-detail-relay-added = Pievienots relejs { $relay }

audit-detail-relay-removed = Noņemts relejs { $relay }

audit-detail-voice-relay-added = Pievienots balss relejs { $relay }

audit-detail-voice-relay-removed = Noņemts balss relejs { $relay }

audit-detail-recolour = Krāsa: { $old } → { $new }

audit-detail-colour = Krāsa: { $new }

audit-detail-permissions = Atļaujas: { $list }

audit-detail-granted = Piešķirtās atļaujas: { $list }

audit-detail-revoked = Atņemtās atļaujas: { $list }

audit-detail-allowed = Atļauts: { $list }

audit-detail-unallowed = Vairs nav atļauts: { $list }

audit-detail-denied = Aizliegts: { $list }

audit-detail-undenied = Vairs nav aizliegts: { $list }

audit-detail-position = Mainīta vieta sarakstā

audit-detail-display = Dalībnieku sarakstā tiek rādīta atsevišķi

audit-detail-display-off = Dalībnieku sarakstā vairs netiek rādīta atsevišķi

audit-detail-mentionable = Ikviens var to pieminēt

audit-detail-mentionable-off = Ikviens to vairs nevar pieminēt

audit-detail-view = Veids: { $old } → { $new }

audit-detail-private = Padarīts privāts

audit-detail-moved = Pārvietots uz kategoriju { $category }

audit-detail-uncategorised = Izņemts no kategorijas

audit-detail-role-added = Pievienota loma { $role }

audit-detail-role-removed = Noņemta loma { $role }

audit-detail-no-roles = Nav nevienas lomas

audit-detail-roles = Lomas: { $roles }

audit-detail-renick = Segvārds: { $old } → { $new }

audit-detail-nick-removed = Iepriekš: { $old }

audit-detail-no-bans = Neviens nav bloķēts

audit-detail-bans = Bloķētie: { $members }

audit-detail-partial = Iepriekšējā vēsture tika saīsināta, kad nomainīja kopienas atslēgas, tāpēc nav zināms, kas tieši mainījās.

audit-just-now = Tikko

audit-minutes-ago = { $count ->
    [zero] Pirms { $count } minūtēm
    [one] Pirms { $count } minūtes
   *[other] Pirms { $count } minūtēm
}

audit-today-at = Šodien { $time }

audit-yesterday-at = Vakar { $time }
