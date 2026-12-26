### da: machine-drafted, awaiting review by native speakers.
audit-family-all = Alle handlinger
audit-family-community = Fællesskab
audit-family-roles = Roller
audit-family-members = Medlemmer
audit-family-channels = Kanaler
audit-family-messages = Beskeder
audit-family-voice = Tale

audit-someone = Nogen
audit-deleted-role = en slettet rolle
audit-private-channel = en privat kanal
audit-unknown-category = en kategori
audit-permission-unknown = Tilladelse { $bit }

audit-community-create = { $actor } oprettede fællesskabet
audit-community-update = { $actor } opdaterede fællesskabet
audit-roles-activate = { $actor } skiftede fællesskabet over til de nye roller
audit-everyone-update = { $actor } ændrede, hvad { $role } kan
audit-role-create = { $actor } oprettede rollen { $role }
audit-role-update = { $actor } opdaterede rollen { $role }
audit-role-delete = { $actor } slettede rollen { $role }
audit-member-role-give = { $actor } gav { $member } rollen { $role }
audit-member-role-take = { $actor } fjernede { $role } fra { $member }
audit-member-roles-update = { $actor } ændrede rollerne for { $member }
audit-member-ban = { $actor } bandlyste { $member }
audit-member-unban = { $actor } ophævede bandlysningen af { $member }
audit-banlist-update = { $actor } opdaterede listen over bandlyste
audit-member-kick = { $actor } smed { $member } ud
audit-member-timeout = { $actor } satte { $member } i timeout
audit-member-timeout-until = { $actor } satte { $member } i timeout indtil { $until }
audit-member-timeout-remove = { $actor } ophævede timeouten for { $member }
audit-nick-set-own = { $actor } satte sit kaldenavn til { $nick }
audit-nick-set = { $actor } satte kaldenavnet for { $member } til { $nick }
audit-nick-remove-own = { $actor } fjernede sit kaldenavn
audit-nick-remove = { $actor } fjernede kaldenavnet for { $member }
audit-channel-create = { $actor } oprettede kanalen { $channel }
audit-channel-create-private = { $actor } oprettede den private kanal { $channel }
audit-channel-create-voice = { $actor } oprettede talekanalen { $channel }
audit-channel-create-private-voice = { $actor } oprettede den private talekanal { $channel }
audit-channel-update = { $actor } opdaterede { $channel }
audit-channel-delete = { $actor } slettede kanalen { $channel }
audit-category-create = { $actor } oprettede kategorien { $category }
audit-category-update = { $actor } opdaterede kategorien { $category }
audit-category-delete = { $actor } slettede kategorien { $category }
audit-overwrite-create = { $actor } satte tilladelser for { $target } i { $channel }
audit-overwrite-update = { $actor } ændrede tilladelser for { $target } i { $channel }
audit-overwrite-delete = { $actor } nulstillede tilladelserne for { $target } i { $channel }
audit-channel-sync = { $actor } synkroniserede { $channel } med { $category }
audit-channel-unsync = { $actor } stoppede synkroniseringen af { $channel } med kategorien
audit-message-pin = { $actor } fastgjorde en besked fra { $author } i { $channel }
audit-message-unpin = { $actor } frigjorde en besked fra { $author } i { $channel }
audit-pins-update = { $actor } ændrede de fastgjorte beskeder i { $channel }
audit-message-delete = { $actor } slettede en besked fra { $author } i { $channel }
audit-invite-create = { $count ->
    [one] { $actor } oprettede et invitationslink
   *[other] { $actor } oprettede { $count } invitationslinks
}
audit-invite-delete = { $count ->
    [one] { $actor } tilbagekaldte et invitationslink
   *[other] { $actor } tilbagekaldte { $count } invitationslinks
}
audit-keys-lockdown = { $actor } spærrede fællesskabet og fornyede dets nøgler
audit-keys-rotate = { $actor } fornyede fællesskabets nøgler
audit-voice-mute = { $actor } slog mikrofonen fra for { $member } i { $channel }
audit-voice-unmute = { $actor } slog mikrofonen til for { $member } i { $channel }
audit-voice-deafen = { $actor } slog lyden fra for { $member } i { $channel }
audit-voice-undeafen = { $actor } slog lyden til for { $member } i { $channel }
audit-voice-move = { $actor } flyttede { $member } til { $channel }
audit-voice-disconnect = { $actor } fjernede { $member } fra opkaldet i { $channel }
audit-unknown = { $actor } foretog en ændring

audit-view-chat = Tekst
audit-view-voice = Tale
audit-view-forum = Forum
audit-colour-none = ingen
audit-detail-rename = Navn: { $old } → { $new }
audit-detail-name = Navn: { $new }
audit-detail-description = Ændrede beskrivelsen
audit-detail-description-removed = Fjernede beskrivelsen
audit-detail-topic = Emne: { $topic }
audit-detail-topic-removed = Fjernede emnet
audit-detail-icon-added = Tilføjede ikonet
audit-detail-icon-removed = Fjernede ikonet
audit-detail-icon-changed = Ændrede ikonet
audit-detail-banner-added = Tilføjede banneret
audit-detail-banner-removed = Fjernede banneret
audit-detail-banner-changed = Ændrede banneret
audit-detail-landing = Nye medlemmer starter i { $channel }
audit-detail-landing-default = Nye medlemmer starter i standardkanalen
audit-detail-system-off = Slog velkomst- og farvelbeskeder fra
audit-detail-system = Velkomst- og farvelbeskeder sendes til { $channel }
audit-detail-system-default = Velkomst- og farvelbeskeder sendes til standardkanalen
audit-detail-relay-added = Tilføjede relayet { $relay }
audit-detail-relay-removed = Fjernede relayet { $relay }
audit-detail-voice-relay-added = Tilføjede talerelayet { $relay }
audit-detail-voice-relay-removed = Fjernede talerelayet { $relay }
audit-detail-recolour = Farve: { $old } → { $new }
audit-detail-colour = Farve: { $new }
audit-detail-permissions = Tilladelser: { $list }
audit-detail-granted = Givet: { $list }
audit-detail-revoked = Fjernet: { $list }
audit-detail-allowed = Tilladt: { $list }
audit-detail-unallowed = Ikke længere tilladt: { $list }
audit-detail-denied = Nægtet: { $list }
audit-detail-undenied = Ikke længere nægtet: { $list }
audit-detail-position = Flyttede den på listen
audit-detail-display = Vises for sig selv på medlemslisten
audit-detail-display-off = Vises ikke længere for sig selv på medlemslisten
audit-detail-mentionable = Alle kan nævne den
audit-detail-mentionable-off = Kan ikke længere nævnes af alle
audit-detail-view = Type: { $old } → { $new }
audit-detail-private = Gjorde den privat
audit-detail-moved = Flyttet til { $category }
audit-detail-uncategorised = Flyttet ud af sin kategori
audit-detail-role-added = Tilføjede { $role }
audit-detail-role-removed = Fjernede { $role }
audit-detail-no-roles = Har ingen roller
audit-detail-roles = Har { $roles }
audit-detail-renick = Kaldenavn: { $old } → { $new }
audit-detail-nick-removed = Før: { $old }
audit-detail-no-bans = Ingen er bandlyst
audit-detail-bans = Bandlyst: { $members }
audit-detail-partial = Alt før dette blev slået sammen, da fællesskabets nøgler blev fornyet, så det vides ikke, hvad der blev ændret.

audit-just-now = Lige nu
audit-minutes-ago = { $count ->
    [one] For et minut siden
   *[other] For { $count } minutter siden
}
audit-today-at = I dag kl. { $time }
audit-yesterday-at = I går kl. { $time }
