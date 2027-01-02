### et: machine-drafted, awaiting review by native speakers.

audit-family-all = Kõik toimingud

audit-family-community = Kogukond

audit-family-roles = Rollid

audit-family-members = Liikmed

audit-family-channels = Kanalid

audit-family-messages = Sõnumid

audit-family-voice = Hääl

audit-someone = Keegi

audit-deleted-role = (kustutatud roll)

audit-private-channel = (privaatne kanal)

audit-unknown-category = (kategooria)

audit-permission-unknown = Õigus { $bit }

audit-community-create = { $actor } lõi kogukonna

audit-community-update = { $actor } muutis kogukonna andmeid

audit-roles-activate = { $actor } viis kogukonna uutele rollidele üle

audit-everyone-update = { $actor } muutis rolli { $role } õigusi

audit-role-create = { $actor } lõi rolli { $role }

audit-role-update = { $actor } muutis rolli { $role }

audit-role-delete = { $actor } kustutas rolli { $role }

audit-member-role-give = { $actor } andis liikmele { $member } rolli { $role }

audit-member-role-take = { $actor } võttis liikmelt { $member } ära rolli { $role }

audit-member-roles-update = { $actor } muutis liikme { $member } rolle

audit-member-ban = { $actor } bännis liikme { $member }

audit-member-unban = { $actor } eemaldas liikme { $member } bänni

audit-banlist-update = { $actor } muutis bännitute loendit

audit-member-kick = { $actor } viskas liikme { $member } välja

audit-member-timeout = { $actor } vaigistas ajutiselt liikme { $member }

audit-member-timeout-until = { $actor } vaigistas ajutiselt liikme { $member } (kuni { $until })

audit-member-timeout-remove = { $actor } lõpetas liikme { $member } ajutise vaigistuse

audit-nick-set-own = { $actor } võttis endale hüüdnime { $nick }

audit-nick-set = { $actor } pani liikmele { $member } hüüdnime { $nick }

audit-nick-remove-own = { $actor } eemaldas oma hüüdnime

audit-nick-remove = { $actor } eemaldas liikme { $member } hüüdnime

audit-channel-create = { $actor } lõi kanali { $channel }

audit-channel-create-private = { $actor } lõi privaatse kanali { $channel }

audit-channel-create-voice = { $actor } lõi häälkanali { $channel }

audit-channel-create-private-voice = { $actor } lõi privaatse häälkanali { $channel }

audit-channel-update = { $actor } muutis kanalit { $channel }

audit-channel-delete = { $actor } kustutas kanali { $channel }

audit-category-create = { $actor } lõi kategooria { $category }

audit-category-update = { $actor } muutis kategooriat { $category }

audit-category-delete = { $actor } kustutas kategooria { $category }

audit-overwrite-create = { $actor } määras õigused: { $target }, { $channel }

audit-overwrite-update = { $actor } muutis õigusi: { $target }, { $channel }

audit-overwrite-delete = { $actor } eemaldas määratud õigused: { $target }, { $channel }

audit-channel-sync = { $actor } sünkroonis kanali { $channel } kategooriaga { $category }

audit-channel-unsync = { $actor } lõpetas kanali { $channel } sünkroonimise kategooriaga

audit-message-pin = { $actor } kinnitas kanalis { $channel } kasutaja { $author } sõnumi

audit-message-unpin = { $actor } vabastas kanalis { $channel } kasutaja { $author } kinnitatud sõnumi

audit-pins-update = { $actor } muutis kanali { $channel } kinnitatud sõnumeid

audit-message-delete = { $actor } kustutas kanalis { $channel } kasutaja { $author } sõnumi

audit-invite-create = { $count ->
    [one] { $actor } lõi kutselingi
   *[other] { $actor } lõi { $count } kutselinki
}

audit-invite-delete = { $count ->
    [one] { $actor } tühistas kutselingi
   *[other] { $actor } tühistas { $count } kutselinki
}

audit-keys-lockdown = { $actor } pani kogukonna lukku ja vahetas selle võtmed välja

audit-keys-rotate = { $actor } vahetas kogukonna võtmed välja

audit-voice-mute = { $actor } vaigistas kanalis { $channel } liikme { $member }

audit-voice-unmute = { $actor } eemaldas kanalis { $channel } liikme { $member } vaigistuse

audit-voice-deafen = { $actor } lülitas kanalis { $channel } liikmel { $member } heli välja

audit-voice-undeafen = { $actor } lülitas kanalis { $channel } liikmel { $member } heli sisse

audit-voice-move = { $actor } tõstis liikme { $member } kanalisse { $channel }

audit-voice-disconnect = { $actor } eemaldas liikme { $member } kanali { $channel } kõnest

audit-unknown = { $actor } tegi muudatuse

audit-view-chat = Tekst

audit-view-voice = Hääl

audit-view-forum = Foorum

audit-colour-none = puudub

audit-detail-rename = Nimi: { $old } → { $new }

audit-detail-name = Nimi: { $new }

audit-detail-description = Muutis kirjeldust

audit-detail-description-removed = Eemaldas kirjelduse

audit-detail-topic = Teema: { $topic }

audit-detail-topic-removed = Eemaldas teema

audit-detail-icon-added = Lisas ikooni

audit-detail-icon-removed = Eemaldas ikooni

audit-detail-icon-changed = Vahetas ikooni

audit-detail-banner-added = Lisas päisepildi

audit-detail-banner-removed = Eemaldas päisepildi

audit-detail-banner-changed = Vahetas päisepildi

audit-detail-landing = Uued liikmed alustavad kanalist { $channel }

audit-detail-landing-default = Uued liikmed alustavad vaikekanalist

audit-detail-system-off = Lülitas liitumis- ja lahkumisteated välja

audit-detail-system = Liitumis- ja lahkumisteated ilmuvad kanalisse { $channel }

audit-detail-system-default = Liitumis- ja lahkumisteated ilmuvad vaikekanalisse

audit-detail-relay-added = Lisas relee { $relay }

audit-detail-relay-removed = Eemaldas relee { $relay }

audit-detail-voice-relay-added = Lisas häälrelee { $relay }

audit-detail-voice-relay-removed = Eemaldas häälrelee { $relay }

audit-detail-recolour = Värv: { $old } → { $new }

audit-detail-colour = Värv: { $new }

audit-detail-permissions = Õigused: { $list }

audit-detail-granted = Antud: { $list }

audit-detail-revoked = Ära võetud: { $list }

audit-detail-allowed = Lubatud: { $list }

audit-detail-unallowed = Pole enam lubatud: { $list }

audit-detail-denied = Keelatud: { $list }

audit-detail-undenied = Pole enam keelatud: { $list }

audit-detail-position = Muutis kohta loendis

audit-detail-display = Liikmete loendis kuvatakse eraldi

audit-detail-display-off = Liikmete loendis ei kuvata enam eraldi

audit-detail-mentionable = Kõik saavad seda mainida

audit-detail-mentionable-off = Kõik ei saa seda enam mainida

audit-detail-view = Tüüp: { $old } → { $new }

audit-detail-private = Muutis privaatseks

audit-detail-moved = Tõstis kategooriasse { $category }

audit-detail-uncategorised = Tõstis kategooriast välja

audit-detail-role-added = Lisas rolli { $role }

audit-detail-role-removed = Eemaldas rolli { $role }

audit-detail-no-roles = Rolle pole

audit-detail-roles = Rollid: { $roles }

audit-detail-renick = Hüüdnimi: { $old } → { $new }

audit-detail-nick-removed = Varem: { $old }

audit-detail-no-bans = Kedagi pole bännitud

audit-detail-bans = Bännitud: { $members }

audit-detail-partial = Varasem ajalugu tihendati kogukonna võtmete vahetamisel, seega pole teada, mida selle kirjega muudeti.

audit-just-now = Just praegu

audit-minutes-ago = { $count ->
    [one] Minut tagasi
   *[other] { $count } minutit tagasi
}

audit-today-at = Täna kell { $time }

audit-yesterday-at = Eile kell { $time }
