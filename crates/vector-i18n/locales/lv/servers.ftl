### lv: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector nesen neizdevās sasniegt šo serveri. Kamēr tas neatbild, faili tiek augšupielādēti citur.

server-notice-maxed = Šajā serverī ir sasniegts kāds limits. Līdz tas atjaunosies, faili tiek augšupielādēti citur.

server-notice-no-access = Šis serveris nepieņem augšupielādes no tava konta.

server-notice-disabled = Izslēgts – faili uz šejieni netiek augšupielādēti.

server-remove = Noņemt

server-add-failed = Neizdevās pievienot serveri

server-disable = Izslēgt

server-enable = Ieslēgt

server-latency = Aizture

server-upload = Augšupielāde

server-best = Labākais

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [zero] { $count } augšupielāžu
    [one] { $count } augšupielāde
   *[other] { $count } augšupielādes
}

server-speed-of-last = { $count ->
    [1] Pēdējās augšupielādes ātrums
    [zero] Pēdējo { $count } augšupielāžu ātrums
    [one] Pēdējo { $count } augšupielāžu ātrums
   *[other] Pēdējo { $count } augšupielāžu ātrums
}

server-meter-of = no { $size }

server-accepts-up-to = Pieņem failus līdz { $size }.

server-no-access = Nav piekļuves

server-member = Dalībnieks

server-your-plan = Tavs plāns

server-per-file = vienam failam

server-storage = Krātuve

server-files = { $count ->
    [zero] { $count } failu
    [one] { $count } fails
   *[other] { $count } faili
}

server-today = Šodien

server-resets = atjaunojas 00:00 UTC

server-caps-title = Ko esam noskaidrojuši

server-caps-blurb = Šis serveris nenorāda, ko tas pieņem, tāpēc Vector to noskaidro pēc nosūtītā: lielākais pieņemtais katra veida fails un noraidītie failu veidi. Augšupielādei automātiski tiek izvēlēts piemērotākais serveris.

server-caps-loading = Ielādē…

server-caps-error = Neizdevās ielādēt servera iespēju datus.

server-caps-none = Datu par servera iespējām vēl nav. Kad sūti failus, Vector noskaidro katra servera atļautos failu veidus un lielumus.

server-caps-accepts = Pieņem

server-caps-limited = Ierobežots lielums

server-caps-rejects = Noraida

server-cap-encrypted = Šifrēts
    .tip = Pārbaudīts ar šifrētiem čata datiem

server-cap-public = Publisks
    .tip = Pārbaudīts ar publiskām augšupielādēm (profila attēls, vāka attēls u. c.)

server-cap-max = līdz { $size }

server-cap-rejects-from = noraida ≥ { $size }

server-exists = Šāds serveris jau ir

server-not-found = Serveris netika atrasts

server-is-default = Noklusējuma serveri nevar pievienot kā pielāgotu
