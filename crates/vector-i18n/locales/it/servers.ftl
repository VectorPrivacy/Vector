### it: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector non è riuscito a raggiungere questo server di recente. I caricamenti passano da un altro server finché non risponde di nuovo.
server-notice-maxed = Un limite di questo server è esaurito. I caricamenti passano da un altro server finché non si libera spazio.
server-notice-no-access = Questo server non accetta caricamenti dal tuo account.
server-notice-disabled = Disattivato: qui non si caricano file.
server-remove = Rimuovi
server-add-failed = Impossibile aggiungere il server
server-disable = Disattiva
server-enable = Attiva
server-latency = Latenza
server-upload = Upload
server-best = Migliore
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } caricamento
    [many] { $count } di caricamenti
   *[other] { $count } caricamenti
}
server-speed-of-last = { $count ->
    [one] Velocità dell'ultimo caricamento
    [many] Velocità degli ultimi { $count } di caricamenti
   *[other] Velocità degli ultimi { $count } caricamenti
}
server-meter-of = di { $size }
server-accepts-up-to = Accetta file fino a { $size }.
server-no-access = Nessun accesso
server-member = Membro
server-your-plan = Il tuo piano
server-per-file = per file
server-storage = Archiviazione
server-files = { $count ->
    [one] { $count } file
    [many] { $count } di file
   *[other] { $count } file
}
server-today = Oggi
server-resets = si azzera alle 00:00 UTC
server-caps-title = Cosa abbiamo imparato
server-caps-blurb = Questo server non dichiara cosa accetta, quindi Vector lo impara man mano che invii: il file più grande accettato per ogni tipo e i tipi rifiutati. I caricamenti passano automaticamente dal server più adatto.
server-caps-loading = Caricamento…
server-caps-error = Impossibile caricare cosa accetta ogni server.
server-caps-none = Ancora nessun dato. Vector impara i limiti di tipo e dimensione dei file di ogni server mentre invii file.
server-caps-accepts = Accetta
server-caps-limited = Con limite di dimensione
server-caps-rejects = Rifiuta
server-cap-encrypted = Cifrato
    .tip = Testato con dati di chat cifrati
server-cap-public = Pubblico
    .tip = Testato con caricamenti pubblici (avatar, banner, ecc.)
server-cap-max = max { $size }
server-cap-rejects-from = rifiuta ≥ { $size }

server-exists = Il server esiste già
server-not-found = Server non trovato
server-is-default = Impossibile aggiungere un server predefinito come personalizzato
