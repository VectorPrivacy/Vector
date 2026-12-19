### jv: machine-drafted, awaiting review by native speakers.

audit-family-all = Kabeh Tindakan

audit-family-community = Komunitas

audit-family-roles = Peran

audit-family-members = Anggota

audit-family-channels = Kanal

audit-family-messages = Pesen

audit-family-voice = Swara

audit-someone = Ana wong

audit-deleted-role = peran sing wis dibusak

audit-private-channel = kanal pribadi

audit-unknown-category = sawijining kategori

audit-permission-unknown = Ijin { $bit }

audit-community-create = { $actor } nggawe komunitas

audit-community-update = { $actor } nganyari komunitas

audit-roles-activate = { $actor } ngalihake komunitas menyang peran anyar

audit-everyone-update = { $actor } ngowahi apa sing bisa ditindakake { $role }

audit-role-create = { $actor } nggawe peran { $role }

audit-role-update = { $actor } nganyari peran { $role }

audit-role-delete = { $actor } mbusak peran { $role }

audit-member-role-give = { $actor } maringi { $member } peran { $role }

audit-member-role-take = { $actor } njupuk { $role } saka { $member }

audit-member-roles-update = { $actor } ngowahi peran { $member }

audit-member-ban = { $actor } mblokir { $member }

audit-member-unban = { $actor } mbuka blokir { $member }

audit-banlist-update = { $actor } nganyari dhaptar blokir

audit-member-kick = { $actor } nendhang { $member }

audit-member-timeout = { $actor } menehi timeout marang { $member }

audit-member-timeout-until = { $actor } menehi timeout marang { $member } nganti { $until }

audit-member-timeout-remove = { $actor } mbatalake timeout { $member }

audit-nick-set-own = { $actor } nyetel jeneng julukane dadi { $nick }

audit-nick-set = { $actor } nyetel jeneng julukan { $member } dadi { $nick }

audit-nick-remove-own = { $actor } mbusak jeneng julukane

audit-nick-remove = { $actor } mbusak jeneng julukan { $member }

audit-channel-create = { $actor } nggawe kanal { $channel }

audit-channel-create-private = { $actor } nggawe kanal pribadi { $channel }

audit-channel-create-voice = { $actor } nggawe kanal swara { $channel }

audit-channel-create-private-voice = { $actor } nggawe kanal swara pribadi { $channel }

audit-channel-update = { $actor } nganyari { $channel }

audit-channel-delete = { $actor } mbusak kanal { $channel }

audit-category-create = { $actor } nggawe kategori { $category }

audit-category-update = { $actor } nganyari kategori { $category }

audit-category-delete = { $actor } mbusak kategori { $category }

audit-overwrite-create = { $actor } nyetel ijin kanggo { $target } ing { $channel }

audit-overwrite-update = { $actor } ngowahi ijin kanggo { $target } ing { $channel }

audit-overwrite-delete = { $actor } mbusak ijin kanggo { $target } ing { $channel }

audit-channel-sync = { $actor } nyinkronake { $channel } karo { $category }

audit-channel-unsync = { $actor } mandhegake sinkron { $channel } saka kategorine

audit-message-pin = { $actor } nyematake pesen saka { $author } ing { $channel }

audit-message-unpin = { $actor } nyopot pin pesen saka { $author } ing { $channel }

audit-pins-update = { $actor } ngowahi pin ing { $channel }

audit-message-delete = { $actor } mbusak pesen saka { $author } ing { $channel }

audit-invite-create = { $count ->
   *[other] { $actor } nggawe { $count } link undhangan
}

audit-invite-delete = { $count ->
   *[other] { $actor } nyabut { $count } link undhangan
}

audit-keys-lockdown = { $actor } ngunci komunitas lan ngganti kunci-kuncine

audit-keys-rotate = { $actor } ngganti kunci komunitas

audit-voice-mute = { $actor } nyenyapke { $member } ing { $channel }

audit-voice-unmute = { $actor } mbuka senyap { $member } ing { $channel }

audit-voice-deafen = { $actor } nulikake { $member } ing { $channel }

audit-voice-undeafen = { $actor } mbatalake tuli { $member } ing { $channel }

audit-voice-move = { $actor } mindhahake { $member } menyang { $channel }

audit-voice-disconnect = { $actor } megat { $member } saka { $channel }

audit-unknown = { $actor } nggawe owah-owahan

audit-view-chat = Teks

audit-view-voice = Swara

audit-view-forum = Forum

audit-colour-none = ora ana

audit-detail-rename = Jeneng: { $old } → { $new }

audit-detail-name = Jeneng: { $new }

audit-detail-description = Ngowahi katrangan

audit-detail-description-removed = Mbusak katrangan

audit-detail-topic = Topik: { $topic }

audit-detail-topic-removed = Mbusak topik

audit-detail-icon-added = Nambah ikon

audit-detail-icon-removed = Mbusak ikon

audit-detail-icon-changed = Ngganti ikon

audit-detail-banner-added = Nambah banner

audit-detail-banner-removed = Mbusak banner

audit-detail-banner-changed = Ngganti banner

audit-detail-landing = Anggota anyar miwiti ing { $channel }

audit-detail-landing-default = Anggota anyar miwiti ing kanal bawaan

audit-detail-system-off = Mateni pesen mlebu lan metu

audit-detail-system = Pesen mlebu lan metu dikirim menyang { $channel }

audit-detail-system-default = Pesen mlebu lan metu dikirim menyang kanal bawaan

audit-detail-relay-added = Nambah relay { $relay }

audit-detail-relay-removed = Mbusak relay { $relay }

audit-detail-voice-relay-added = Nambah relay swara { $relay }

audit-detail-voice-relay-removed = Mbusak relay swara { $relay }

audit-detail-recolour = Warna: { $old } → { $new }

audit-detail-colour = Warna: { $new }

audit-detail-permissions = Ijin: { $list }

audit-detail-granted = Diparingake: { $list }

audit-detail-revoked = Dicabut: { $list }

audit-detail-allowed = Diparengake: { $list }

audit-detail-unallowed = Ora diparengake maneh: { $list }

audit-detail-denied = Ditolak: { $list }

audit-detail-undenied = Ora ditolak maneh: { $list }

audit-detail-position = Dipindhah ing dhaptar

audit-detail-display = Ditampilake dhewe ing dhaptar anggota

audit-detail-display-off = Ora ditampilake dhewe maneh ing dhaptar anggota

audit-detail-mentionable = Sapa wae bisa nyebut

audit-detail-mentionable-off = Ora bisa disebut sapa wae maneh

audit-detail-view = Jinis: { $old } → { $new }

audit-detail-private = Didadekake pribadi

audit-detail-moved = Dipindhah menyang { $category }

audit-detail-uncategorised = Dipindhah metu saka kategorine

audit-detail-role-added = Nambah { $role }

audit-detail-role-removed = Mbusak { $role }

audit-detail-no-roles = Ora duwe peran

audit-detail-roles = Duwe { $roles }

audit-detail-renick = Jeneng julukan: { $old } → { $new }

audit-detail-nick-removed = Sadurunge { $old }

audit-detail-no-bans = Ora ana sing diblokir

audit-detail-bans = Diblokir: { $members }

audit-detail-partial = Sing sadurunge iki wis diringkes nalika kunci komunitas diganti, mula apa sing diowahi ora dingerteni.

audit-just-now = Bubar iki

audit-minutes-ago = { $count ->
   *[other] { $count } menit kepungkur
}

audit-today-at = Dina iki jam { $time }

audit-yesterday-at = Wingi jam { $time }
