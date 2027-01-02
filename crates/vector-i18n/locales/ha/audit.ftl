### ha: machine-drafted, awaiting review by native speakers.

audit-family-all = Dukan Ayyuka

audit-family-community = Al'umma

audit-family-roles = Matsayi

audit-family-members = Membobi

audit-family-channels = Tashoshi

audit-family-messages = Saƙonni

audit-family-voice = Murya

audit-someone = Wani

audit-deleted-role = matsayin da aka goge

audit-private-channel = tasha ta sirri

audit-unknown-category = rukuni

audit-permission-unknown = Izini { $bit }

audit-community-create = { $actor } ya ƙirƙiri al'ummar

audit-community-update = { $actor } ya sabunta al'ummar

audit-roles-activate = { $actor } ya mayar da al'ummar zuwa sabbin matsayinta

audit-everyone-update = { $actor } ya canza abin da { $role } zai iya yi

audit-role-create = { $actor } ya ƙirƙiri matsayin { $role }

audit-role-update = { $actor } ya sabunta matsayin { $role }

audit-role-delete = { $actor } ya goge matsayin { $role }

audit-member-role-give = { $actor } ya ba { $member } matsayin { $role }

audit-member-role-take = { $actor } ya ɗauke { $role } daga { $member }

audit-member-roles-update = { $actor } ya canza matsayin { $member }

audit-member-ban = { $actor } ya hana { $member } shiga

audit-member-unban = { $actor } ya cire hana { $member } shiga

audit-banlist-update = { $actor } ya sabunta jerin waɗanda aka hana shiga

audit-member-kick = { $actor } ya fitar da { $member }

audit-member-timeout = { $actor } ya dakatar da { $member }

audit-member-timeout-until = { $actor } ya dakatar da { $member } har zuwa { $until }

audit-member-timeout-remove = { $actor } ya ɗage dakatarwar { $member }

audit-nick-set-own = { $actor } ya saita laƙabinsa zuwa { $nick }

audit-nick-set = { $actor } ya saita laƙabin { $member } zuwa { $nick }

audit-nick-remove-own = { $actor } ya cire laƙabinsa

audit-nick-remove = { $actor } ya cire laƙabin { $member }

audit-channel-create = { $actor } ya ƙirƙiri tashar { $channel }

audit-channel-create-private = { $actor } ya ƙirƙiri tasha ta sirri { $channel }

audit-channel-create-voice = { $actor } ya ƙirƙiri tashar murya { $channel }

audit-channel-create-private-voice = { $actor } ya ƙirƙiri tashar murya ta sirri { $channel }

audit-channel-update = { $actor } ya sabunta { $channel }

audit-channel-delete = { $actor } ya goge tashar { $channel }

audit-category-create = { $actor } ya ƙirƙiri rukunin { $category }

audit-category-update = { $actor } ya sabunta rukunin { $category }

audit-category-delete = { $actor } ya goge rukunin { $category }

audit-overwrite-create = { $actor } ya saita izini na { $target } a { $channel }

audit-overwrite-update = { $actor } ya canza izini na { $target } a { $channel }

audit-overwrite-delete = { $actor } ya share izini na { $target } a { $channel }

audit-channel-sync = { $actor } ya daidaita { $channel } da { $category }

audit-channel-unsync = { $actor } ya raba { $channel } da rukuninta

audit-message-pin = { $actor } ya maƙala saƙon { $author } a { $channel }

audit-message-unpin = { $actor } ya cire maƙalar saƙon { $author } a { $channel }

audit-pins-update = { $actor } ya canza maƙallan da ke { $channel }

audit-message-delete = { $actor } ya goge saƙon { $author } a { $channel }

audit-invite-create = { $count ->
    [one] { $actor } ya ƙirƙiri mahaɗin gayyata
   *[other] { $actor } ya ƙirƙiri mahaɗan gayyata { $count }
}

audit-invite-delete = { $count ->
    [one] { $actor } ya soke mahaɗin gayyata
   *[other] { $actor } ya soke mahaɗan gayyata { $count }
}

audit-keys-lockdown = { $actor } ya kulle al'umma ya kuma sauya maɓallanta

audit-keys-rotate = { $actor } ya sauya maɓallan al'umma

audit-voice-mute = { $actor } ya yi shiru da { $member } a { $channel }

audit-voice-unmute = { $actor } ya buɗe shirun { $member } a { $channel }

audit-voice-deafen = { $actor } ya kurumtar da { $member } a { $channel }

audit-voice-undeafen = { $actor } ya cire kurumtarwar { $member } a { $channel }

audit-voice-move = { $actor } ya mayar da { $member } zuwa { $channel }

audit-voice-disconnect = { $actor } ya cire { $member } daga { $channel }

audit-unknown = { $actor } ya yi canji

audit-view-chat = Rubutu

audit-view-voice = Murya

audit-view-forum = Dandalin tattaunawa

audit-colour-none = babu

audit-detail-rename = Suna: { $old } → { $new }

audit-detail-name = Suna: { $new }

audit-detail-description = An canza bayani

audit-detail-description-removed = An cire bayani

audit-detail-topic = Maudu'i: { $topic }

audit-detail-topic-removed = An cire maudu'i

audit-detail-icon-added = An ƙara alama

audit-detail-icon-removed = An cire alama

audit-detail-icon-changed = An canza alama

audit-detail-banner-added = An ƙara banner

audit-detail-banner-removed = An cire banner

audit-detail-banner-changed = An canza banner

audit-detail-landing = Sababbin membobi suna farawa a { $channel }

audit-detail-landing-default = Sababbin membobi suna farawa a tashar da aka saba

audit-detail-system-off = An kashe saƙonnin shiga da fita

audit-detail-system = Saƙonnin shiga da fita suna zuwa { $channel }

audit-detail-system-default = Saƙonnin shiga da fita suna zuwa tashar da aka saba

audit-detail-relay-added = An ƙara relay { $relay }

audit-detail-relay-removed = An cire relay { $relay }

audit-detail-voice-relay-added = An ƙara relay na murya { $relay }

audit-detail-voice-relay-removed = An cire relay na murya { $relay }

audit-detail-recolour = Launi: { $old } → { $new }

audit-detail-colour = Launi: { $new }

audit-detail-permissions = Izini: { $list }

audit-detail-granted = An ba da: { $list }

audit-detail-revoked = An soke: { $list }

audit-detail-allowed = An yarda: { $list }

audit-detail-unallowed = Ba a sake yarda ba: { $list }

audit-detail-denied = An hana: { $list }

audit-detail-undenied = Ba a sake hanawa ba: { $list }

audit-detail-position = An motsa shi a jeri

audit-detail-display = Ana nuna shi shi kaɗai a jerin membobi

audit-detail-display-off = Ba a sake nuna shi shi kaɗai a jerin membobi ba

audit-detail-mentionable = Kowa na iya ambatonsa

audit-detail-mentionable-off = Ba kowa ne zai iya ambatonsa ba

audit-detail-view = Nau'i: { $old } → { $new }

audit-detail-private = An mayar da shi na sirri

audit-detail-moved = An mayar zuwa { $category }

audit-detail-uncategorised = An cire shi daga rukuninsa

audit-detail-role-added = An ƙara { $role }

audit-detail-role-removed = An cire { $role }

audit-detail-no-roles = Ba shi da matsayi

audit-detail-roles = Yana da { $roles }

audit-detail-renick = Laƙabi: { $old } → { $new }

audit-detail-nick-removed = Ya kasance { $old }

audit-detail-no-bans = Babu wanda aka hana shiga

audit-detail-bans = An hana shiga: { $members }

audit-detail-partial = An matse abin da ya riga wannan lokacin da aka sauya maɓallan al'umma, don haka ba a san abin da ya canza ba.

audit-just-now = Yanzu-yanzu

audit-minutes-ago = { $count ->
    [one] Minti ɗaya da ya wuce
   *[other] Mintuna { $count } da suka wuce
}

audit-today-at = Yau da { $time }

audit-yesterday-at = Jiya da { $time }
