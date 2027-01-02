### sv: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector har inte kunnat nå servern på sistone. Filer laddas upp någon annanstans tills den svarar igen.

server-notice-maxed = En kvot på servern är slut. Filer laddas upp någon annanstans tills det finns plats igen.

server-notice-no-access = Servern tar inte emot filer från ditt konto.

server-notice-disabled = Avstängd – inget laddas upp hit.

server-remove = Ta bort

server-add-failed = Det gick inte att lägga till servern

server-disable = Stäng av

server-enable = Slå på

server-latency = Svarstid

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
    [one] Hastigheten på din senaste uppladdning
   *[other] Hastigheten på dina { $count } senaste uppladdningar
}

server-meter-of = av { $size }

server-accepts-up-to = Tar emot filer upp till { $size }.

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

server-resets = nollställs 00:00 UTC

server-caps-title = Det Vector har lärt sig

server-caps-blurb = Servern säger inte vad den tar emot, så Vector lär sig medan du skickar: den största filen av varje typ som gått igenom och de typer som nekats. Filer laddas automatiskt upp till den server som passar bäst.

server-caps-loading = Laddar…

server-caps-error = Det gick inte att ladda uppgifterna.

server-caps-none = Inget än. Vector lär sig vilka filtyper och storlekar varje server tar emot medan du skickar filer.

server-caps-accepts = Tar emot

server-caps-limited = Storleksgräns

server-caps-rejects = Nekar

server-cap-encrypted = Krypterat
    .tip = Testat med krypterade filer från chattar

server-cap-public = Offentlig
    .tip = Testat med offentliga filer (profilbild, banner m.m.)

server-cap-max = högst { $size }

server-cap-rejects-from = nekar ≥ { $size }

server-exists = Servern finns redan

server-not-found = Servern hittades inte

server-is-default = En standardserver går inte att lägga till som egen
