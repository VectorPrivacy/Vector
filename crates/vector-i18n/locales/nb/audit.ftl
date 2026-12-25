### nb: machine-drafted, awaiting review by native speakers.
audit-family-all = Alle handlinger
audit-family-community = Fellesskap
audit-family-roles = Roller
audit-family-members = Medlemmer
audit-family-channels = Kanaler
audit-family-messages = Meldinger
audit-family-voice = Tale

audit-someone = Noen
audit-deleted-role = en slettet rolle
audit-private-channel = en privat kanal
audit-unknown-category = en kategori
audit-permission-unknown = Tillatelse { $bit }

audit-community-create = { $actor } opprettet fellesskapet
audit-community-update = { $actor } oppdaterte fellesskapet
audit-roles-activate = { $actor } gikk over til de nye rollene i fellesskapet
audit-everyone-update = { $actor } endret hva { $role } kan gjøre
audit-role-create = { $actor } opprettet rollen { $role }
audit-role-update = { $actor } oppdaterte rollen { $role }
audit-role-delete = { $actor } slettet rollen { $role }
audit-member-role-give = { $actor } ga { $member } rollen { $role }
audit-member-role-take = { $actor } tok { $role } fra { $member }
audit-member-roles-update = { $actor } endret rollene til { $member }
audit-member-ban = { $actor } utestengte { $member }
audit-member-unban = { $actor } opphevet utestengelsen av { $member }
audit-banlist-update = { $actor } oppdaterte listen over utestengte
audit-member-kick = { $actor } kastet ut { $member }
audit-member-timeout = { $actor } ga { $member } timeout
audit-member-timeout-until = { $actor } ga { $member } timeout til { $until }
audit-member-timeout-remove = { $actor } opphevet timeouten til { $member }
audit-nick-set-own = { $actor } endret kallenavnet sitt til { $nick }
audit-nick-set = { $actor } endret kallenavnet til { $member } til { $nick }
audit-nick-remove-own = { $actor } fjernet kallenavnet sitt
audit-nick-remove = { $actor } fjernet kallenavnet til { $member }
audit-channel-create = { $actor } opprettet kanalen { $channel }
audit-channel-create-private = { $actor } opprettet den private kanalen { $channel }
audit-channel-create-voice = { $actor } opprettet talekanalen { $channel }
audit-channel-create-private-voice = { $actor } opprettet den private talekanalen { $channel }
audit-channel-update = { $actor } oppdaterte { $channel }
audit-channel-delete = { $actor } slettet kanalen { $channel }
audit-category-create = { $actor } opprettet kategorien { $category }
audit-category-update = { $actor } oppdaterte kategorien { $category }
audit-category-delete = { $actor } slettet kategorien { $category }
audit-overwrite-create = { $actor } la inn tillatelser for { $target } i { $channel }
audit-overwrite-update = { $actor } endret tillatelsene for { $target } i { $channel }
audit-overwrite-delete = { $actor } fjernet tillatelsene for { $target } i { $channel }
audit-channel-sync = { $actor } synkroniserte { $channel } med { $category }
audit-channel-unsync = { $actor } koblet { $channel } fra kategorien
audit-message-pin = { $actor } festet en melding fra { $author } i { $channel }
audit-message-unpin = { $actor } løsnet en melding fra { $author } i { $channel }
audit-pins-update = { $actor } endret de festede meldingene i { $channel }
audit-message-delete = { $actor } slettet en melding fra { $author } i { $channel }
audit-invite-create = { $count ->
    [one] { $actor } opprettet en invitasjonslenke
   *[other] { $actor } opprettet { $count } invitasjonslenker
}
audit-invite-delete = { $count ->
    [one] { $actor } trakk tilbake en invitasjonslenke
   *[other] { $actor } trakk tilbake { $count } invitasjonslenker
}
audit-keys-lockdown = { $actor } låste ned fellesskapet og byttet nøklene
audit-keys-rotate = { $actor } byttet nøklene til fellesskapet
audit-voice-mute = { $actor } dempet { $member } i { $channel }
audit-voice-unmute = { $actor } opphevet dempingen av { $member } i { $channel }
audit-voice-deafen = { $actor } slo av lyden for { $member } i { $channel }
audit-voice-undeafen = { $actor } slo på lyden for { $member } i { $channel }
audit-voice-move = { $actor } flyttet { $member } til { $channel }
audit-voice-disconnect = { $actor } koblet { $member } fra anropet i { $channel }
audit-unknown = { $actor } gjorde en endring

audit-view-chat = Tekst
audit-view-voice = Tale
audit-view-forum = Forum
audit-colour-none = ingen
audit-detail-rename = Navn: { $old } → { $new }
audit-detail-name = Navn: { $new }
audit-detail-description = Endret beskrivelsen
audit-detail-description-removed = Fjernet beskrivelsen
audit-detail-topic = Emne: { $topic }
audit-detail-topic-removed = Fjernet emnet
audit-detail-icon-added = La til ikonet
audit-detail-icon-removed = Fjernet ikonet
audit-detail-icon-changed = Endret ikonet
audit-detail-banner-added = La til banneret
audit-detail-banner-removed = Fjernet banneret
audit-detail-banner-changed = Endret banneret
audit-detail-landing = Nye medlemmer starter i { $channel }
audit-detail-landing-default = Nye medlemmer starter i standardkanalen
audit-detail-system-off = Slo av meldinger om hvem som kommer og går
audit-detail-system = Meldinger om hvem som kommer og går, havner i { $channel }
audit-detail-system-default = Meldinger om hvem som kommer og går, havner i standardkanalen
audit-detail-relay-added = La til reléet { $relay }
audit-detail-relay-removed = Fjernet reléet { $relay }
audit-detail-voice-relay-added = La til talereléet { $relay }
audit-detail-voice-relay-removed = Fjernet talereléet { $relay }
audit-detail-recolour = Farge: { $old } → { $new }
audit-detail-colour = Farge: { $new }
audit-detail-permissions = Tillatelser: { $list }
audit-detail-granted = Gitt: { $list }
audit-detail-revoked = Trukket tilbake: { $list }
audit-detail-allowed = Tillatt: { $list }
audit-detail-unallowed = Ikke lenger tillatt: { $list }
audit-detail-denied = Nektet: { $list }
audit-detail-undenied = Ikke lenger nektet: { $list }
audit-detail-position = Flyttet den i listen
audit-detail-display = Vises for seg selv i medlemslisten
audit-detail-display-off = Vises ikke lenger for seg selv i medlemslisten
audit-detail-mentionable = Alle kan nevne den
audit-detail-mentionable-off = Kan ikke lenger nevnes av alle
audit-detail-view = Type: { $old } → { $new }
audit-detail-private = Gjorde den privat
audit-detail-moved = Flyttet til { $category }
audit-detail-uncategorised = Flyttet ut av kategorien
audit-detail-role-added = La til { $role }
audit-detail-role-removed = Fjernet { $role }
audit-detail-no-roles = Har ingen roller
audit-detail-roles = Har { $roles }
audit-detail-renick = Kallenavn: { $old } → { $new }
audit-detail-nick-removed = Var { $old }
audit-detail-no-bans = Ingen er utestengt
audit-detail-bans = Utestengt: { $members }
audit-detail-partial = Det som skjedde før dette, ble slått sammen da nøklene til fellesskapet ble byttet, så det er ikke kjent hva som ble endret.

audit-just-now = Akkurat nå
audit-minutes-ago = { $count ->
    [one] For et minutt siden
   *[other] For { $count } minutter siden
}
audit-today-at = I dag kl. { $time }
audit-yesterday-at = I går kl. { $time }
