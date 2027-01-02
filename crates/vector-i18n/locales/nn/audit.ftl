### nn: machine-drafted, awaiting review by native speakers.

audit-family-all = Alle handlingar

audit-family-community = Fellesskap

audit-family-roles = Roller

audit-family-members = Medlemer

audit-family-channels = Kanalar

audit-family-messages = Meldingar

audit-family-voice = Tale

audit-someone = Nokon

audit-deleted-role = ei sletta rolle

audit-private-channel = ein privat kanal

audit-unknown-category = ein kategori

audit-permission-unknown = Løyve { $bit }

audit-community-create = { $actor } oppretta fellesskapet

audit-community-update = { $actor } oppdaterte fellesskapet

audit-roles-activate = { $actor } tok i bruk dei nye rollene i fellesskapet

audit-everyone-update = { $actor } endra kva { $role } kan gjere

audit-role-create = { $actor } oppretta rolla { $role }

audit-role-update = { $actor } oppdaterte rolla { $role }

audit-role-delete = { $actor } sletta rolla { $role }

audit-member-role-give = { $actor } gav { $member } rolla { $role }

audit-member-role-take = { $actor } tok rolla { $role } frå { $member }

audit-member-roles-update = { $actor } endra rollene til { $member }

audit-member-ban = { $actor } utestengde { $member }

audit-member-unban = { $actor } oppheva utestenginga av { $member }

audit-banlist-update = { $actor } oppdaterte lista over utestengde

audit-member-kick = { $actor } kasta ut { $member }

audit-member-timeout = { $actor } gav { $member } timeout

audit-member-timeout-until = { $actor } gav { $member } timeout til { $until }

audit-member-timeout-remove = { $actor } oppheva timeouten til { $member }

audit-nick-set-own = { $actor } sette kallenamnet sitt til { $nick }

audit-nick-set = { $actor } sette kallenamnet til { $member } til { $nick }

audit-nick-remove-own = { $actor } fjerna kallenamnet sitt

audit-nick-remove = { $actor } fjerna kallenamnet til { $member }

audit-channel-create = { $actor } oppretta kanalen { $channel }

audit-channel-create-private = { $actor } oppretta den private kanalen { $channel }

audit-channel-create-voice = { $actor } oppretta talekanalen { $channel }

audit-channel-create-private-voice = { $actor } oppretta den private talekanalen { $channel }

audit-channel-update = { $actor } oppdaterte { $channel }

audit-channel-delete = { $actor } sletta kanalen { $channel }

audit-category-create = { $actor } oppretta kategorien { $category }

audit-category-update = { $actor } oppdaterte kategorien { $category }

audit-category-delete = { $actor } sletta kategorien { $category }

audit-overwrite-create = { $actor } sette løyve for { $target } i { $channel }

audit-overwrite-update = { $actor } endra løyva for { $target } i { $channel }

audit-overwrite-delete = { $actor } fjerna løyva for { $target } i { $channel }

audit-channel-sync = { $actor } synkroniserte { $channel } med { $category }

audit-channel-unsync = { $actor } slutta å synkronisere { $channel } med kategorien

audit-message-pin = { $actor } festa ei melding frå { $author } i { $channel }

audit-message-unpin = { $actor } løyste ei melding frå { $author } i { $channel }

audit-pins-update = { $actor } endra dei festa meldingane i { $channel }

audit-message-delete = { $actor } sletta ei melding frå { $author } i { $channel }

audit-invite-create = { $count ->
    [one] { $actor } oppretta ei invitasjonslenkje
   *[other] { $actor } oppretta { $count } invitasjonslenkjer
}

audit-invite-delete = { $count ->
    [one] { $actor } trekte tilbake ei invitasjonslenkje
   *[other] { $actor } trekte tilbake { $count } invitasjonslenkjer
}

audit-keys-lockdown = { $actor } stengde fellesskapet og bytte nøklane

audit-keys-rotate = { $actor } bytte nøklane til fellesskapet

audit-voice-mute = { $actor } slo av mikrofonen til { $member } i { $channel }

audit-voice-unmute = { $actor } slo på mikrofonen til { $member } i { $channel }

audit-voice-deafen = { $actor } slo av lyden for { $member } i { $channel }

audit-voice-undeafen = { $actor } slo på lyden for { $member } i { $channel }

audit-voice-move = { $actor } flytta { $member } til { $channel }

audit-voice-disconnect = { $actor } kopla { $member } frå { $channel }

audit-unknown = { $actor } gjorde ei endring

audit-view-chat = Tekst

audit-view-voice = Tale

audit-view-forum = Forum

audit-colour-none = ingen

audit-detail-rename = Namn: { $old } → { $new }

audit-detail-name = Namn: { $new }

audit-detail-description = Endra skildringa

audit-detail-description-removed = Fjerna skildringa

audit-detail-topic = Emne: { $topic }

audit-detail-topic-removed = Fjerna emnet

audit-detail-icon-added = La til ikonet

audit-detail-icon-removed = Fjerna ikonet

audit-detail-icon-changed = Bytte ikon

audit-detail-banner-added = La til banneret

audit-detail-banner-removed = Fjerna banneret

audit-detail-banner-changed = Bytte banner

audit-detail-landing = Nye medlemer startar i { $channel }

audit-detail-landing-default = Nye medlemer startar i standardkanalen

audit-detail-system-off = Slo av meldingar om kven som kjem og går

audit-detail-system = Meldingar om kven som kjem og går, hamnar i { $channel }

audit-detail-system-default = Meldingar om kven som kjem og går, hamnar i standardkanalen

audit-detail-relay-added = La til reléet { $relay }

audit-detail-relay-removed = Fjerna reléet { $relay }

audit-detail-voice-relay-added = La til talereléet { $relay }

audit-detail-voice-relay-removed = Fjerna talereléet { $relay }

audit-detail-recolour = Farge: { $old } → { $new }

audit-detail-colour = Farge: { $new }

audit-detail-permissions = Løyve: { $list }

audit-detail-granted = Gitt: { $list }

audit-detail-revoked = Trekt tilbake: { $list }

audit-detail-allowed = Tillate: { $list }

audit-detail-unallowed = Ikkje lenger tillate: { $list }

audit-detail-denied = Nekta: { $list }

audit-detail-undenied = Ikkje lenger nekta: { $list }

audit-detail-position = Endra plasseringa i lista

audit-detail-display = Blir vist for seg sjølv i medlemslista

audit-detail-display-off = Blir ikkje lenger vist for seg sjølv i medlemslista

audit-detail-mentionable = Alle kan nemne ho

audit-detail-mentionable-off = Ikkje alle kan nemne ho lenger

audit-detail-view = Type: { $old } → { $new }

audit-detail-private = Gjorde kanalen privat

audit-detail-moved = Flytta til { $category }

audit-detail-uncategorised = Flytta ut av kategorien

audit-detail-role-added = La til { $role }

audit-detail-role-removed = Fjerna { $role }

audit-detail-no-roles = Har ingen roller

audit-detail-roles = Har { $roles }

audit-detail-renick = Kallenamn: { $old } → { $new }

audit-detail-nick-removed = Var { $old }

audit-detail-no-bans = Ingen er utestengde

audit-detail-bans = Utestengde: { $members }

audit-detail-partial = Det som kom før dette, blei komprimert då fellesskapet bytte nøklar, så det er ikkje kjent kva som blei endra.

audit-just-now = Akkurat no

audit-minutes-ago = { $count ->
    [one] For eitt minutt sidan
   *[other] For { $count } minutt sidan
}

audit-today-at = I dag kl. { $time }

audit-yesterday-at = I går kl. { $time }
