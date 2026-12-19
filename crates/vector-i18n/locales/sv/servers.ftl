### sv: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector kunde inte nå den här servern nyligen. Uppladdningar dirigeras någon annanstans tills den svarar igen.

server-notice-maxed = En kvot på den här servern är förbrukad. Uppladdningar dirigeras någon annanstans tills den frigörs.

server-notice-no-access = Den här servern tar inte emot uppladdningar från ditt konto.

server-notice-disabled = Inaktiverad – uppladdningar dirigeras inte hit.

server-remove = Ta bort

server-add-failed = Det gick inte att lägga till servern

server-disable = Inaktivera

server-enable = Aktivera

server-latency = Latens

server-upload = Uppladdning

server-best = Bäst

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } uppladdning
   *[other] { $count } uppladdningar
}

server-speed-of-last = { $count ->
    [one] Hastighet på din senaste uppladdning
   *[other] Hastighet på dina senaste { $count } uppladdningar
}

server-meter-of = av { $size }

server-accepts-up-to = Accepterar filer upp till { $size }.

server-no-access = Ingen åtkomst

server-member = Medlem

server-your-plan = Din plan

server-per-file = per fil

server-storage = Lagring

server-files = { $count ->
    [one] { $count } fil
   *[other] { $count } filer
}

server-today = Idag

server-resets = återställs 00:00 UTC

server-caps-title = Vad vi har lärt oss

server-caps-blurb = Den här servern anger inte vad den accepterar, så Vector lär sig medan du skickar: den största filen av varje typ som tagits emot, och de typer som avvisats. Uppladdningar dirigeras automatiskt till den mest lämpade servern.

server-caps-loading = Läser in…

server-caps-error = Det gick inte att läsa in kapacitetsdata.

server-caps-none = Inga kapacitetsdata än. Vector lär sig varje servers filtyper och storleksgränser medan du skickar filer.

server-caps-accepts = Accepterar

server-caps-limited = Storleksbegränsad

server-caps-rejects = Avvisar

server-cap-encrypted = Krypterad
    .tip = Testad med krypterad chattdata

server-cap-public = Offentlig
    .tip = Testad med offentliga uppladdningar (avatar, banner osv.)

server-cap-max = max { $size }

server-cap-rejects-from = avvisar ≥ { $size }

server-exists = Servern finns redan

server-not-found = Servern hittades inte

server-is-default = Det går inte att lägga till en standardserver som egen
