### is: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector náði ekki sambandi við þennan þjón síðast. Skrár fara annað þangað til hann svarar aftur.

server-notice-maxed = Kvótinn þinn á þessum þjóni er búinn. Skrár fara annað þangað til pláss losnar.

server-notice-no-access = Þessi þjónn tekur ekki við skrám frá aðganginum þínum.

server-notice-disabled = Óvirkur – engar skrár fara hingað.

server-remove = Fjarlægja

server-add-failed = Ekki tókst að bæta þjóninum við

server-disable = Gera óvirkan

server-enable = Virkja

server-latency = Svartími

server-upload = Upphleðsla

server-best = Best

server-unit-ms = ms

server-unit-mbits = Mb/s

server-mbits = { $speed } Mb/s

server-uploads = { $count ->
    [one] { $count } upphleðsla
   *[other] { $count } upphleðslur
}

server-speed-of-last = { $count ->
    [1] Hraði síðustu upphleðslu
    [one] Hraði síðustu { $count } upphleðslu
   *[other] Hraði síðustu { $count } upphleðslna
}

server-meter-of = af { $size }

server-accepts-up-to = Tekur við skrám allt að { $size }.

server-no-access = Enginn aðgangur

server-member = Meðlimur

server-your-plan = Áskriftin þín

server-per-file = á hverja skrá

server-storage = Geymslupláss

server-files = { $count ->
    [one] { $count } skrá
   *[other] { $count } skrár
}

server-today = Í dag

server-resets = núllstillist kl. 00:00 UTC

server-caps-title = Það sem vitað er um þjóninn

server-caps-blurb = Þessi þjónn gefur ekki upp hvaða skrám hann tekur við. Vector kemst að því jafnóðum og þú sendir: hver stærsta skráin af hverri gerð er og hvaða gerðum er hafnað. Skrárnar fara svo sjálfkrafa á þann þjón sem hentar best.

server-caps-loading = Hleð…

server-caps-error = Ekki tókst að sækja upplýsingar um þjóninn.

server-caps-none = Hér er ekkert enn. Þegar þú sendir skrár kemur í ljós hvaða gerðir og stærðir hver þjónn leyfir.

server-caps-accepts = Tekur við

server-caps-limited = Stærðarmörk

server-caps-rejects = Hafnar

server-cap-encrypted = Dulkóðað
    .tip = Prófað með dulkóðuðum gögnum úr spjalli

server-cap-public = Opinbert
    .tip = Prófað með opinberum skrám (prófílmynd, forsíðumynd o.s.frv.)

server-cap-max = hámark { $size }

server-cap-rejects-from = hafnar ≥ { $size }

server-exists = Þjónninn er þegar á listanum

server-not-found = Þjónninn fannst ekki

server-is-default = Þetta er sjálfgefinn þjónn, svo ekki þarf að bæta honum við
