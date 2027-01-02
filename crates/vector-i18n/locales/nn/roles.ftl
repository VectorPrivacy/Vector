### nn: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Rolleliste
    .keys = roller rolle liste rekkjefølgje rang lage opprette løyve

roles-section-everyone-permissions = Løyve
    .keys = alle everyone rolle løyve utestenge kaste ut administrere

roles-section-role-display = Utsjånad
    .keys = rolle namn farge tilgang kanal område

roles-section-role-permissions = Løyve
    .keys = rolle løyve utestenge kaste ut administrere

roles-section-role-members = Medlemer
    .keys = rolle medlemer tildele gi

roles-perm-manage-community = Administrer fellesskapet
    .desc = Endre namnet, ikonet og skildringa til fellesskapet.

roles-perm-manage-channels = Administrer kanalar
    .desc = Opprette, slette og gi nytt namn til kanalar.

roles-perm-manage-roles = Administrer roller
    .desc = Lage og redigere roller med lågare rang, og gi dei til medlemer.

roles-perm-create-invites = Lag invitasjonar
    .desc = Lage invitasjonslenkjer og invitere folk direkte.

roles-perm-view-audit-log = Vis handlingsloggen
    .desc = Sjå oversikta over moderering og administrasjon.

roles-perm-kick = Kast ut medlemer
    .desc = Fjerne medlemer med lågare rang. Den som blir kasta ut, kan bli med igjen.

roles-perm-ban = Utesteng medlemer
    .desc = Utestengje medlemer med lågare rang. Dei mistar tilgangen for godt og kan ikkje skrive meir.

roles-perm-manage-messages = Administrer meldingar
    .desc = Skjule meldingar frå medlemer med lågare rang.

roles-perm-pin = Fest meldingar
    .desc = Feste meldingar i ein kanal så alle ser dei.

roles-perm-manage-threads = Administrer trådar
    .desc = Låse innlegg og redigere tittel og merkelappar på alle innlegg.

roles-perm-timeout = Gi medlemer timeout
    .desc = Hindre medlemer med lågare rang i å skrive ei stund.

roles-perm-manage-nicknames = Administrer kallenamn
    .desc = Endre kallenamna til medlemer med lågare rang.

roles-perm-view-channels = Sjå kanalar
    .desc = Sjå kanalar og lese det som blir skrive der.
roles-perm-view-channels-locks = Når dette er av, blir kanalar private: berre rollene og medlemene ein kanal slepper inn, kan lese han.

roles-perm-send = Send meldingar
    .desc = Skrive i kanalar.

roles-perm-threads = Send i trådar
    .desc = Svare i trådar.

roles-perm-attach = Legg ved filer
    .desc = Dele bilete, videoar og filer.

roles-perm-react = Legg til reaksjonar
    .desc = Reagere på meldingar.

roles-perm-history = Les tidlegare meldingar
    .desc = Lese det som blei skrive før dei kunne sjå kanalen.

roles-perm-connect = Bli med i samtalar
    .desc = Kople seg til samtalar.

roles-perm-speak = Snakk
    .desc = Snakke i samtalar.

roles-perm-video = Video
    .desc = Dele kamera eller skjerm i samtalar.

roles-perm-priority = Prioritert talar
    .desc = Bli høyrd over dei andre medan ein snakkar.

roles-perm-mute = Slå av mikrofonen til medlemer
    .desc = Slå av mikrofonen til medlemer med lågare rang i samtalar.

roles-perm-deafen = Slå av lyden for medlemer
    .desc = Slå av lyden for medlemer med lågare rang i samtalar.

roles-perm-move = Flytt medlemer
    .desc = Flytte medlemer med lågare rang mellom samtalar.

roles-perm-mention-everyone = Nemn @everyone
    .desc = Varsle alle på éin gong, og nemne kva rolle som helst.

roles-perm-change-nickname = Endre kallenamn
    .desc = Velje kva ein vil heite i dette fellesskapet.

roles-group-community = Fellesskap

roles-group-moderation = Moderering

roles-group-channels = Kanalar

roles-group-voice = Tale

roles-group-chat = Chat

roles-title = Roller

roles-loading = Lastar…

roles-private-channel = ein privat kanal

roles-owner = Eigar

roles-none = Ingen roller enno. Lag ei for å gi medlemer løyve.

roles-unnamed = Rolle utan namn

roles-held = { $count ->
    [one] { $count } medlem
   *[other] { $count } medlemer
}

roles-held-everyone = alle medlemer

roles-upgrade-title = Nye roller er tilgjengelege

roles-upgrade-text = Løyve for @everyone, kanalar og tale, og roller du kan slette. Alle rollene blir med vidare, og dei same folka kan framleis lese dei private kanalane.

roles-upgrade = Byt

roles-create = Lag rolle

roles-lede = Medlemer får løyva frå alle rollene dei har. Ei rolle kan berre styre rollene under seg, så rekkjefølgja er viktig: Dra for å flytte.

roles-count = { $max ->
    [one] { $count } av { $max } rolle
   *[other] { $count } av { $max } roller
}

roles-back = Alle roller

roles-everyone-lede = Det alle medlemer har før dei får nokon rolle. Ei rolle kan gi fleire løyve, men aldri ta frå nokon desse.

roles-custom-colour = Eigen farge

roles-preview-unnamed = ny rolle

roles-new = Ny rolle

roles-read-only = Denne rolla er på nivå med eller over di eiga, så du kan sjå på ho, men ikkje endre ho.

roles-name = Rollenamn

roles-colour = Rollefarge

roles-display-separately = Vis medlemene for seg
    .desc = Medlemene står under namnet på rolla i medlemslista.

roles-mentionable = La alle nemne denne rolla
    .desc = Elles er det berre medlemer som kan nemne @everyone, som varslar rolla.

roles-access = Tilgang

roles-access-every-channel = Alle kanalar

roles-access-only = Berre #{ $channel }

roles-access-hint = Ei rolle for ein privat kanal er tilgangslista til kanalen: Berre dei som har rolla, kan lese der. Dette kan ikkje endrast når rolla er oppretta.

roles-access-scoped = Berre #{ $channel }. Dei som har denne rolla, kan lese kanalen.

roles-access-everywhere = Alle kanalar.

roles-permissions-lede = Du kan berre slå på løyve du har sjølv.

roles-all-hold = Alle har alt denne rolla.

roles-no-matches = Ingen treff.

roles-cancel = Avbryt

roles-adding = Legg til…

roles-add = Legg til

roles-add-count = Legg til { $count }

roles-nobody = Ingen har denne rolla enno.

roles-remove = Fjern frå rolla

roles-members = Medlemer

roles-add-members = Legg til medlemer

roles-delete = Slett rolla

roles-new-name = ny rolle

roles-this-role = denne rolla

roles-delete-title = Slett rolla

roles-delete-text = { $holders ->
    [0] Slette { $name }? Dette kan ikkje angrast.
    [one] Slette { $name }? Medlemen som har rolla, mistar løyva ho gir. Dette kan ikkje angrast.
   *[other] Slette { $name }? Dei { $holders } medlemene som har rolla, mistar løyva ho gir. Dette kan ikkje angrast.
}

roles-switch-title = Byt til dei nye rollene

roles-switch-text = Då får du @everyone, kanalløyve og roller som kan slettast. Alle rollene blir med vidare. Medlemer med ein eldre versjon av Vector har framleis rollene frå før bytet, og ser ikkje seinare endringar før dei oppdaterer.

roles-switch = Byt

roles-name-required = Ei rolle må ha eit namn

roles-change-failed = Klarte ikkje å endre rollene

roles-holders-failed = Klarte ikkje å endre kven som har denne rolla
