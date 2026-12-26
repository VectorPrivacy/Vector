### sq: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector nuk e arriti dot këtë server së fundi. Ngarkimet dërgohen gjetkë derisa të përgjigjet sërish.

server-notice-maxed = Është arritur një kufi në këtë server. Ngarkimet dërgohen gjetkë derisa të lirohet vend.

server-notice-no-access = Ky server nuk pranon ngarkime nga llogaria jote.

server-notice-disabled = I çaktivizuar: ngarkimet nuk dërgohen këtu.

server-remove = Hiq

server-add-failed = Serveri nuk u shtua dot

server-disable = Çaktivizo

server-enable = Aktivizo

server-latency = Vonesa

server-upload = Ngarkimi

server-best = Më e mira

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } ngarkim
   *[other] { $count } ngarkime
}

server-speed-of-last = { $count ->
    [one] Shpejtësia e ngarkimit të fundit
   *[other] Shpejtësia e { $count } ngarkimeve të fundit
}

server-meter-of = nga { $size }

server-accepts-up-to = Pranon skedarë deri në { $size }.

server-no-access = Pa qasje

server-member = Anëtar

server-your-plan = Plani yt

server-per-file = për skedar

server-storage = Hapësira

server-files = { $count ->
    [one] { $count } skedar
   *[other] { $count } skedarë
}

server-today = Sot

server-resets = rifillon në 00:00 UTC

server-caps-title = Çfarë kemi mësuar

server-caps-blurb = Ky server nuk tregon çfarë pranon, prandaj Vector mëson ndërsa ti dërgon: skedarin më të madh që ka pranuar për çdo lloj dhe llojet që ka refuzuar. Ngarkimet dërgohen automatikisht te serveri më i përshtatshëm.

server-caps-loading = Po ngarkohet…

server-caps-error = Të dhënat e serverit nuk u ngarkuan dot.

server-caps-none = Ende s’ka të dhëna. Vector i mëson kufijtë e çdo serveri për llojin dhe madhësinë e skedarëve ndërsa ti dërgon.

server-caps-accepts = Pranon

server-caps-limited = Me kufi madhësie

server-caps-rejects = Refuzon

server-cap-encrypted = Të enkriptuara
    .tip = E provuar me të dhëna bisede të enkriptuara

server-cap-public = Publike
    .tip = E provuar me ngarkime publike (foto profili, banderolë etj.)

server-cap-max = maks. { $size }

server-cap-rejects-from = refuzon ≥ { $size }

server-exists = Serveri ekziston tashmë

server-not-found = Serveri nuk u gjet

server-is-default = Një server i parazgjedhur nuk shtohet dot si i personalizuar
