### eo: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector lastatempe ne povis atingi ĉi tiun servilon. Ĝis ĝi denove respondos, alŝutoj iras al aliaj serviloj.

server-notice-maxed = Iu kvoto en ĉi tiu servilo estas elĉerpita. Ĝis ĝi liberiĝos, alŝutoj iras al aliaj serviloj.

server-notice-no-access = Ĉi tiu servilo ne akceptas alŝutojn de via konto.

server-notice-disabled = Malŝaltita: alŝutoj ne iras ĉi tien.

server-remove = Forigi

server-add-failed = Ne eblis aldoni la servilon

server-disable = Malŝalti

server-enable = Ŝalti

server-latency = Prokrasto

server-upload = Alŝuto

server-best = Plej bona

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } alŝuto
   *[other] { $count } alŝutoj
}

server-speed-of-last = { $count ->
    [one] Rapido de via lasta alŝuto
   *[other] Rapido de viaj lastaj { $count } alŝutoj
}

server-meter-of = el { $size }

server-accepts-up-to = Akceptas dosierojn ĝis { $size }.

server-no-access = Sen aliro

server-member = Membro

server-your-plan = Via abono

server-per-file = por ĉiu dosiero

server-storage = Stokado

server-files = { $count ->
    [one] { $count } dosiero
   *[other] { $count } dosieroj
}

server-today = Hodiaŭ

server-resets = rekomenciĝas je 00:00 UTC

server-caps-title = Kion ni eksciis

server-caps-blurb = Ĉi tiu servilo ne diras, kion ĝi akceptas, do Vector lernas, dum vi sendas: ĝi memoras la plej grandan akceptitan dosieron de ĉiu tipo kaj la rifuzitajn tipojn. Ĉiu alŝuto aŭtomate iras al la plej taŭga servilo.

server-caps-loading = Ŝargado…

server-caps-error = Ne eblis ŝargi la informojn.

server-caps-none = Ankoraŭ mankas informoj. Dum vi sendas dosierojn, Vector lernas, kiajn tipojn kaj grandojn ĉiu servilo akceptas.

server-caps-accepts = Akceptas

server-caps-limited = Kun grandolimo

server-caps-rejects = Rifuzas

server-cap-encrypted = Ĉifrita
    .tip = Testita per ĉifritaj datumoj el babiloj

server-cap-public = Publika
    .tip = Testita per publikaj alŝutoj (profilbildo, rubando ktp.)

server-cap-max = maksimume { $size }

server-cap-rejects-from = rifuzas ≥ { $size }

server-exists = La servilo jam estas en la listo

server-not-found = Servilo ne trovita

server-is-default = Norman servilon ne eblas aldoni kiel propran
