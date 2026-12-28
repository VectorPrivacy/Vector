### sr-Latn: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Lista uloga
    .keys = uloge uloga lista redosled rang napravi dozvole

roles-section-everyone-permissions = Dozvole
    .keys = everyone svi uloga dozvole ban banovanje izbacivanje upravljanje

roles-section-role-display = Prikaz
    .keys = uloga naziv ime boja pristup kanal opseg

roles-section-role-permissions = Dozvole
    .keys = uloga dozvole ban banovanje izbacivanje upravljanje

roles-section-role-members = Članovi
    .keys = uloga članovi ko ima dodeli dodela

roles-perm-manage-community = Upravljanje zajednicom
    .desc = Promena naziva, ikonice i opisa zajednice.

roles-perm-manage-channels = Upravljanje kanalima
    .desc = Pravljenje, preimenovanje i brisanje kanala.

roles-perm-manage-roles = Upravljanje ulogama
    .desc = Pravljenje i izmena uloga ispod sopstvene i njihovo dodeljivanje članovima.

roles-perm-create-invites = Pravljenje pozivnica
    .desc = Pravljenje linkova pozivnica i direktno pozivanje ljudi.

roles-perm-view-audit-log = Pregled dnevnika aktivnosti
    .desc = Uvid u sve što rade moderatori i administratori.

roles-perm-kick = Izbacivanje članova
    .desc = Uklanjanje članova sa nižom ulogom. Izbačeni mogu da se vrate.

roles-perm-ban = Banovanje članova
    .desc = Banovanje članova sa nižom ulogom: više ne mogu da pišu i trajno gube pristup.

roles-perm-manage-messages = Upravljanje porukama
    .desc = Sakrivanje poruka članova sa nižom ulogom.

roles-perm-pin = Kačenje poruka
    .desc = Kačenje poruka u kanalu, tako da ih svi vide.

roles-perm-manage-threads = Upravljanje nitima
    .desc = Zaključavanje objava i izmena naslova i oznaka svake objave.

roles-perm-timeout = Ućutkavanje članova
    .desc = Privremeno ućutkavanje članova sa nižom ulogom.

roles-perm-manage-nicknames = Upravljanje nadimcima
    .desc = Promena nadimaka članovima sa nižom ulogom.

roles-perm-view-channels = Pregled kanala
    .desc = Pristup kanalima i čitanje onoga što se u njima objavi.
roles-perm-view-channels-locks = Dok je isključeno, kanali postaju privatni: mogu da ih čitaju samo uloge i članovi kojima kanal to dozvoli.

roles-perm-send = Slanje poruka
    .desc = Pisanje u kanalima.

roles-perm-threads = Slanje u nitima
    .desc = Odgovaranje u nitima.

roles-perm-attach = Prilaganje fajlova
    .desc = Deljenje slika, video-snimaka i fajlova.

roles-perm-react = Dodavanje reakcija
    .desc = Reagovanje na poruke.

roles-perm-history = Čitanje istorije poruka
    .desc = Čitanje onoga što je objavljeno pre nego što je član dobio pristup kanalu.

roles-perm-connect = Ulazak u pozive
    .desc = Pridruživanje pozivima.

roles-perm-speak = Govor
    .desc = Učešće u razgovoru tokom poziva.

roles-perm-video = Video
    .desc = Deljenje kamere ili ekrana u pozivima.

roles-perm-priority = Prioritet u govoru
    .desc = Ostali se utišavaju dok ovaj član govori.

roles-perm-mute = Isključivanje mikrofona članovima
    .desc = Isključivanje mikrofona u pozivima članovima sa nižom ulogom.

roles-perm-deafen = Isključivanje zvuka članovima
    .desc = Isključivanje zvuka u pozivima članovima sa nižom ulogom.

roles-perm-move = Premeštanje članova
    .desc = Premeštanje članova sa nižom ulogom iz poziva u poziv.

roles-perm-mention-everyone = Pominjanje @everyone
    .desc = Slanje obaveštenja svima odjednom i pominjanje bilo koje uloge.

roles-perm-change-nickname = Promena nadimka
    .desc = Izbor sopstvenog imena u ovoj zajednici.

roles-group-community = Zajednica

roles-group-moderation = Moderacija

roles-group-channels = Kanali

roles-group-voice = Glas

roles-group-chat = Ćaskanje

roles-title = Uloge

roles-loading = Učitavanje...

roles-private-channel = privatni kanal

roles-owner = Vlasnik

roles-none = Još nema uloga. Napravi prvu da članovima dodeliš dozvole.

roles-unnamed = Uloga bez naziva

roles-held = { $count ->
    [one] { $count } član
    [few] { $count } člana
   *[other] { $count } članova
}

roles-held-everyone = svi članovi

roles-upgrade-title = Dostupne su nove uloge

roles-upgrade-text = @everyone, dozvole za kanale i glas, kao i uloge koje možeš da obrišeš. Sve uloge se prenose, a privatne kanale i dalje čitaju isti ljudi.

roles-upgrade = Pređi

roles-create = Napravi ulogu

roles-lede = Članovi imaju dozvole svih uloga koje su im dodeljene. Uloga može da upravlja samo ulogama ispod sebe, pa je redosled važan: promeni ga prevlačenjem.

roles-count = Uloge: { $count } od { $max }

roles-back = Sve uloge

roles-everyone-lede = Dozvole koje svaki član ima i bez ijedne uloge. Uloga može da doda nove, ali ne i da oduzme ove.

roles-custom-colour = Prilagođena boja

roles-preview-unnamed = nova uloga

roles-new = Nova uloga

roles-read-only = Ova uloga je u rangu tvoje ili iznad nje, pa možeš da je vidiš, ali ne i da je menjaš.

roles-name = Naziv uloge

roles-colour = Boja uloge

roles-display-separately = Prikaži članove odvojeno
    .desc = Na listi članova stoje pod nazivom ove uloge.

roles-mentionable = Dozvoli svima da pominju ovu ulogu
    .desc = Inače je obaveštavaju samo članovi koji mogu da pomenu @everyone.

roles-access = Pristup

roles-access-every-channel = Svi kanali

roles-access-only = Samo #{ $channel }

roles-access-hint = Uloga vezana za privatni kanal je njegova lista pristupa: ko ima ulogu, može da čita kanal. To ne može da se promeni kada se uloga napravi.

roles-access-scoped = Samo #{ $channel }. Ko ima ovu ulogu, može da čita taj kanal.

roles-access-everywhere = Svi kanali.

roles-permissions-lede = Možeš da uključiš samo dozvole koje i ti imaš.

roles-all-hold = Svi već imaju ovu ulogu.

roles-no-matches = Nema rezultata.

roles-cancel = Otkaži

roles-adding = Dodavanje...

roles-add = Dodaj

roles-add-count = Dodaj ({ $count })

roles-nobody = Još niko nema ovu ulogu.

roles-remove = Ukloni iz uloge

roles-members = Članovi

roles-add-members = Dodaj članove

roles-delete = Obriši ulogu

roles-new-name = nova uloga

roles-this-role = bez naziva

roles-delete-title = Brisanje uloge

roles-delete-text = { $holders ->
    [0] Obrisati ulogu „{ $name }”? Ovo ne može da se opozove.
    [1] Obrisati ulogu „{ $name }”? Član koji je ima gubi njene dozvole. Ovo ne može da se opozove.
    [one] Obrisati ulogu „{ $name }”? Njene dozvole gubi { $holders } član. Ovo ne može da se opozove.
    [few] Obrisati ulogu „{ $name }”? Njene dozvole gube { $holders } člana. Ovo ne može da se opozove.
   *[other] Obrisati ulogu „{ $name }”? Njene dozvole gubi { $holders } članova. Ovo ne može da se opozove.
}

roles-switch-title = Prelazak na nove uloge

roles-switch-text = Dobijaš @everyone, dozvole za kanale i brisanje uloga. Sve uloge se prenose. Članovi sa starijom verzijom aplikacije Vector zadržavaju uloge od pre prelaska, a kasnije izmene vide tek kad je ažuriraju.

roles-switch = Pređi

roles-name-required = Uloga mora da ima naziv

roles-change-failed = Uloge nisu promenjene

roles-holders-failed = Članovi sa ovom ulogom nisu promenjeni
