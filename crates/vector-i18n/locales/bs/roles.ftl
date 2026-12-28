### bs: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Lista uloga
    .keys = uloge uloga lista redoslijed rang kreiraj dozvole

roles-section-everyone-permissions = Dozvole
    .keys = everyone svi uloga dozvole ban banovanje izbacivanje upravljanje

roles-section-role-display = Prikaz
    .keys = uloga naziv ime boja pristup kanal opseg

roles-section-role-permissions = Dozvole
    .keys = uloga dozvole ban banovanje izbacivanje upravljanje

roles-section-role-members = Članovi
    .keys = uloga članovi ko ima dodijeli dodjela

roles-perm-manage-community = Upravljanje zajednicom
    .desc = Promjena naziva, ikone i opisa zajednice.

roles-perm-manage-channels = Upravljanje kanalima
    .desc = Kreiranje, preimenovanje i brisanje kanala.

roles-perm-manage-roles = Upravljanje ulogama
    .desc = Kreiranje i uređivanje uloga ispod vlastite i njihovo dodjeljivanje članovima.

roles-perm-create-invites = Kreiranje pozivnica
    .desc = Kreiranje pozivnih linkova i direktno pozivanje ljudi.

roles-perm-view-audit-log = Pregled dnevnika aktivnosti
    .desc = Uvid u sve radnje moderacije i upravljanja.

roles-perm-kick = Izbacivanje članova
    .desc = Uklanjanje članova s nižom ulogom. Izbačeni se mogu vratiti.

roles-perm-ban = Banovanje članova
    .desc = Banovanje članova s nižom ulogom: više ne mogu pisati i trajno gube pristup.

roles-perm-manage-messages = Upravljanje porukama
    .desc = Sakrivanje poruka članova s nižom ulogom.

roles-perm-pin = Kačenje poruka
    .desc = Kačenje poruka u kanalu, vidljivo svima.

roles-perm-manage-threads = Upravljanje nitima
    .desc = Zaključavanje objava i izmjena naslova i oznaka svake objave.

roles-perm-timeout = Ušutkavanje članova
    .desc = Privremeno ušutkavanje članova s nižom ulogom.

roles-perm-manage-nicknames = Upravljanje nadimcima
    .desc = Promjena nadimaka članovima s nižom ulogom.

roles-perm-view-channels = Pregled kanala
    .desc = Pristup kanalima i čitanje onoga što se u njima objavi.
roles-perm-view-channels-locks = Dok je isključeno, kanali postaju privatni: mogu ih čitati samo uloge i članovi kojima kanal to dozvoli.

roles-perm-send = Slanje poruka
    .desc = Pisanje u kanalima.

roles-perm-threads = Slanje u nitima
    .desc = Odgovaranje unutar niti.

roles-perm-attach = Prilaganje fajlova
    .desc = Dijeljenje slika, videozapisa i fajlova.

roles-perm-react = Dodavanje reakcija
    .desc = Reagovanje na poruke.

roles-perm-history = Čitanje historije poruka
    .desc = Čitanje onoga što je napisano prije nego što je kanal postao vidljiv.

roles-perm-connect = Ulazak u pozive
    .desc = Pridruživanje pozivima.

roles-perm-speak = Govor
    .desc = Razgovor u pozivima.

roles-perm-video = Video
    .desc = Dijeljenje kamere ili ekrana u pozivima.

roles-perm-priority = Prioritet u govoru
    .desc = Ostali se stišavaju dok ovaj član govori.

roles-perm-mute = Isključivanje mikrofona članovima
    .desc = Isključivanje mikrofona u pozivima članovima s nižom ulogom.

roles-perm-deafen = Isključivanje zvuka članovima
    .desc = Isključivanje zvuka u pozivima članovima s nižom ulogom.

roles-perm-move = Premještanje članova
    .desc = Premještanje članova s nižom ulogom iz poziva u poziv.

roles-perm-mention-everyone = Spominjanje @everyone
    .desc = Slanje obavještenja svima odjednom i spominjanje bilo koje uloge.

roles-perm-change-nickname = Promjena nadimka
    .desc = Izbor vlastitog imena u ovoj zajednici.

roles-group-community = Zajednica

roles-group-moderation = Moderacija

roles-group-channels = Kanali

roles-group-voice = Glas

roles-group-chat = Chat

roles-title = Uloge

roles-loading = Učitavanje...

roles-private-channel = privatni kanal

roles-owner = Vlasnik

roles-none = Još nema uloga. Kreiraj prvu da članovima dodijeliš dozvole.

roles-unnamed = Uloga bez naziva

roles-held = { $count ->
    [one] { $count } član
    [few] { $count } člana
   *[other] { $count } članova
}

roles-held-everyone = svi članovi

roles-upgrade-title = Dostupne su nove uloge

roles-upgrade-text = @everyone, dozvole za kanale i glas, te uloge koje možeš izbrisati. Sve uloge se prenose, a privatne kanale i dalje čitaju isti ljudi.

roles-upgrade = Pređi

roles-create = Kreiraj ulogu

roles-lede = Članovi imaju dozvole svih uloga koje su im dodijeljene. Uloga može upravljati samo ulogama ispod sebe, pa je redoslijed važan: promijeni ga prevlačenjem.

roles-count = Uloge: { $count } od { $max }

roles-back = Sve uloge

roles-everyone-lede = Ono što ima svaki član i bez ijedne uloge. Uloga može dodati dozvole, ali ih ne može oduzeti.

roles-custom-colour = Prilagođena boja

roles-preview-unnamed = nova uloga

roles-new = Nova uloga

roles-read-only = Ova uloga je u rangu tvoje ili iznad nje, pa je možeš vidjeti, ali ne i mijenjati.

roles-name = Naziv uloge

roles-colour = Boja uloge

roles-display-separately = Prikaži članove zasebno
    .desc = Na listi članova prikazuju se pod nazivom uloge.

roles-mentionable = Dozvoli svima da spominju ovu ulogu
    .desc = Inače obavještenje šalju samo članovi koji mogu spomenuti @everyone.

roles-access = Pristup

roles-access-every-channel = Svi kanali

roles-access-only = Samo #{ $channel }

roles-access-hint = Uloga vezana za privatni kanal služi kao njegova lista pristupa: ko ima ulogu, može čitati kanal. To se ne može promijeniti nakon što se uloga kreira.

roles-access-scoped = Samo #{ $channel }. Ko ima ovu ulogu, može čitati taj kanal.

roles-access-everywhere = Svi kanali.

roles-permissions-lede = Možeš uključiti samo dozvole koje i ti imaš.

roles-all-hold = Ovu ulogu već imaju svi.

roles-no-matches = Nema rezultata.

roles-cancel = Otkaži

roles-adding = Dodavanje...

roles-add = Dodaj

roles-add-count = Dodaj ({ $count })

roles-nobody = Još niko nema ovu ulogu.

roles-remove = Ukloni iz uloge

roles-members = Članovi

roles-add-members = Dodaj članove

roles-delete = Izbriši ulogu

roles-new-name = nova uloga

roles-this-role = ova uloga

roles-delete-title = Brisanje uloge

roles-delete-text = { $holders ->
    [0] Izbrisati ulogu ({ $name })? Ovo se ne može poništiti.
    [one] Izbrisati ulogu ({ $name })? Dozvole te uloge gubi { $holders } član. Ovo se ne može poništiti.
    [few] Izbrisati ulogu ({ $name })? Dozvole te uloge gube { $holders } člana. Ovo se ne može poništiti.
   *[other] Izbrisati ulogu ({ $name })? Dozvole te uloge gubi { $holders } članova. Ovo se ne može poništiti.
}

roles-switch-title = Prelazak na nove uloge

roles-switch-text = Dobijaš @everyone, dozvole za kanale i brisanje uloga. Sve uloge se prenose. Članovi sa starijom verzijom Vectora zadržavaju uloge od prije prelaska, a kasnije izmjene vide tek kad ga ažuriraju.

roles-switch = Pređi

roles-name-required = Uloga mora imati naziv

roles-change-failed = Uloge nisu promijenjene

roles-holders-failed = Članovi s ovom ulogom nisu promijenjeni
