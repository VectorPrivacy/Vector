### tl: machine-drafted, awaiting review by native speakers.

audit-family-all = Lahat ng Aksyon
audit-family-community = Komunidad
audit-family-roles = Mga Role
audit-family-members = Mga Miyembro
audit-family-channels = Mga Channel
audit-family-messages = Mga Mensahe
audit-family-voice = Voice

audit-someone = Isang tao
audit-deleted-role = isang nabura nang role
audit-private-channel = isang pribadong channel
audit-unknown-category = isang kategorya
audit-permission-unknown = Permission { $bit }

audit-community-create = Ginawa ni { $actor } ang komunidad
audit-community-update = In-update ni { $actor } ang komunidad
audit-roles-activate = Inilipat ni { $actor } ang komunidad sa mga bagong role nito
audit-everyone-update = Binago ni { $actor } ang magagawa ng { $role }
audit-role-create = Ginawa ni { $actor } ang role na { $role }
audit-role-update = In-update ni { $actor } ang role na { $role }
audit-role-delete = Binura ni { $actor } ang role na { $role }
audit-member-role-give = Binigyan ni { $actor } si { $member } ng role na { $role }
audit-member-role-take = Inalis ni { $actor } ang { $role } kay { $member }
audit-member-roles-update = Binago ni { $actor } ang mga role ni { $member }
audit-member-ban = Ini-ban ni { $actor } si { $member }
audit-member-unban = Inalis ni { $actor } ang ban kay { $member }
audit-banlist-update = In-update ni { $actor } ang listahan ng ban
audit-member-kick = Ini-kick ni { $actor } si { $member }
audit-member-timeout = Ni-timeout ni { $actor } si { $member }
audit-member-timeout-until = Ni-timeout ni { $actor } si { $member } hanggang { $until }
audit-member-timeout-remove = Inalis ni { $actor } ang timeout ni { $member }
audit-nick-set-own = Itinakda ni { $actor } ang palayaw niya bilang { $nick }
audit-nick-set = Itinakda ni { $actor } ang palayaw ni { $member } bilang { $nick }
audit-nick-remove-own = Inalis ni { $actor } ang palayaw niya
audit-nick-remove = Inalis ni { $actor } ang palayaw ni { $member }
audit-channel-create = Ginawa ni { $actor } ang channel na { $channel }
audit-channel-create-private = Ginawa ni { $actor } ang pribadong channel na { $channel }
audit-channel-create-voice = Ginawa ni { $actor } ang voice channel na { $channel }
audit-channel-create-private-voice = Ginawa ni { $actor } ang pribadong voice channel na { $channel }
audit-channel-update = In-update ni { $actor } ang { $channel }
audit-channel-delete = Binura ni { $actor } ang channel na { $channel }
audit-category-create = Ginawa ni { $actor } ang kategoryang { $category }
audit-category-update = In-update ni { $actor } ang kategoryang { $category }
audit-category-delete = Binura ni { $actor } ang kategoryang { $category }
audit-overwrite-create = Nagtakda si { $actor } ng mga permission para sa { $target } sa { $channel }
audit-overwrite-update = Binago ni { $actor } ang mga permission para sa { $target } sa { $channel }
audit-overwrite-delete = Nilinis ni { $actor } ang mga permission para sa { $target } sa { $channel }
audit-channel-sync = Ni-sync ni { $actor } ang { $channel } sa { $category }
audit-channel-unsync = Inalis ni { $actor } ang sync ng { $channel } sa kategorya nito
audit-message-pin = Ini-pin ni { $actor } ang mensahe ni { $author } sa { $channel }
audit-message-unpin = Inalis ni { $actor } ang pin ng mensahe ni { $author } sa { $channel }
audit-pins-update = Binago ni { $actor } ang mga pin sa { $channel }
audit-message-delete = Binura ni { $actor } ang mensahe ni { $author } sa { $channel }
audit-invite-create = { $count ->
    [one] Gumawa si { $actor } ng invite link
   *[other] Gumawa si { $actor } ng { $count } invite link
}
audit-invite-delete = { $count ->
    [one] Binawi ni { $actor } ang isang invite link
   *[other] Binawi ni { $actor } ang { $count } invite link
}
audit-keys-lockdown = Ni-lockdown ni { $actor } ang komunidad at pinalitan ang mga key nito
audit-keys-rotate = Pinalitan ni { $actor } ang mga key ng komunidad
audit-voice-mute = Ni-mute ni { $actor } si { $member } sa { $channel }
audit-voice-unmute = In-unmute ni { $actor } si { $member } sa { $channel }
audit-voice-deafen = Ni-deafen ni { $actor } si { $member } sa { $channel }
audit-voice-undeafen = In-undeafen ni { $actor } si { $member } sa { $channel }
audit-voice-move = Inilipat ni { $actor } si { $member } sa { $channel }
audit-voice-disconnect = Dinisconnect ni { $actor } si { $member } mula sa { $channel }
audit-unknown = May binago si { $actor }

audit-view-chat = Text
audit-view-voice = Voice
audit-view-forum = Forum
audit-colour-none = wala
audit-detail-rename = Pangalan: { $old } → { $new }
audit-detail-name = Pangalan: { $new }
audit-detail-description = Binago ang paglalarawan
audit-detail-description-removed = Inalis ang paglalarawan
audit-detail-topic = Paksa: { $topic }
audit-detail-topic-removed = Inalis ang paksa
audit-detail-icon-added = Nagdagdag ng icon
audit-detail-icon-removed = Inalis ang icon
audit-detail-icon-changed = Pinalitan ang icon
audit-detail-banner-added = Nagdagdag ng banner
audit-detail-banner-removed = Inalis ang banner
audit-detail-banner-changed = Pinalitan ang banner
audit-detail-landing = Sa { $channel } nagsisimula ang mga bagong miyembro
audit-detail-landing-default = Sa default na channel nagsisimula ang mga bagong miyembro
audit-detail-system-off = Pinatay ang mga mensahe ng pagsali at pag-alis
audit-detail-system = Napupunta sa { $channel } ang mga mensahe ng pagsali at pag-alis
audit-detail-system-default = Napupunta sa default na channel ang mga mensahe ng pagsali at pag-alis
audit-detail-relay-added = Nagdagdag ng relay na { $relay }
audit-detail-relay-removed = Inalis ang relay na { $relay }
audit-detail-voice-relay-added = Nagdagdag ng voice relay na { $relay }
audit-detail-voice-relay-removed = Inalis ang voice relay na { $relay }
audit-detail-recolour = Kulay: { $old } → { $new }
audit-detail-colour = Kulay: { $new }
audit-detail-permissions = Mga Permission: { $list }
audit-detail-granted = Ibinigay: { $list }
audit-detail-revoked = Binawi: { $list }
audit-detail-allowed = Pinayagan: { $list }
audit-detail-unallowed = Hindi na pinapayagan: { $list }
audit-detail-denied = Tinanggihan: { $list }
audit-detail-undenied = Hindi na tinatanggihan: { $list }
audit-detail-position = Inilipat sa listahan
audit-detail-display = Hiwalay na ipinapakita sa listahan ng miyembro
audit-detail-display-off = Hindi na hiwalay na ipinapakita sa listahan ng miyembro
audit-detail-mentionable = Kahit sino ay pwedeng mag-mention dito
audit-detail-mentionable-off = Hindi na pwedeng i-mention ng lahat
audit-detail-view = Uri: { $old } → { $new }
audit-detail-private = Ginawang pribado
audit-detail-moved = Inilipat sa { $category }
audit-detail-uncategorised = Inalis sa kategorya nito
audit-detail-role-added = Nagdagdag ng { $role }
audit-detail-role-removed = Inalis ang { $role }
audit-detail-no-roles = Walang role
audit-detail-roles = May { $roles }
audit-detail-renick = Palayaw: { $old } → { $new }
audit-detail-nick-removed = Dating { $old }
audit-detail-no-bans = Walang naka-ban
audit-detail-bans = Naka-ban: { $members }
audit-detail-partial = Pinaikli ang mga nauna rito nang palitan ang mga key ng komunidad, kaya hindi alam kung ano ang binago nito.

audit-just-now = Ngayon lang
audit-minutes-ago = { $count ->
    [one] Isang minuto ang nakalipas
   *[other] { $count } minuto ang nakalipas
}
audit-today-at = Ngayong araw, { $time }
audit-yesterday-at = Kahapon, { $time }
