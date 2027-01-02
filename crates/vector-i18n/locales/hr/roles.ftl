### Uloge zajednice: popis uloga i stranice jedne uloge.

## Odjeljci. .keys su riječi po kojima ih pretraga pronalazi, odvojene razmakom.

roles-section-role-list = Popis uloga
    .keys = uloge ulogu popis redoslijed rang poredak izradi stvori dopuštenja
roles-section-everyone-permissions = Dopuštenja
    .keys = svi everyone uloga dopuštenja ban zabrana izbaci upravljanje
roles-section-role-display = Prikaz
    .keys = uloga naziv ime boja pristup kanal opseg
roles-section-role-permissions = Dopuštenja
    .keys = uloga dopuštenja ban zabrana izbaci upravljanje
roles-section-role-members = Članovi
    .keys = uloga članovi nositelji dodijeli daj

## Dopuštenja koja uloga može imati. Svako ima naziv i, u .desc, što dopušta.

roles-perm-manage-community = Upravljanje zajednicom
    .desc = Mijenjanje naziva, ikone i opisa zajednice.
roles-perm-manage-channels = Upravljanje kanalima
    .desc = Izrada, preimenovanje i brisanje kanala.
roles-perm-manage-roles = Upravljanje ulogama
    .desc = Izrada i uređivanje uloga ispod vlastite te njihovo dodjeljivanje članovima.
roles-perm-create-invites = Izrada pozivnica
    .desc = Izrada poveznica za pozivnice i izravno pozivanje ljudi.
roles-perm-view-audit-log = Pregled zapisnika aktivnosti
    .desc = Uvid u zapis radnji moderiranja i upravljanja.
roles-perm-kick = Izbacivanje članova
    .desc = Uklanjanje članova ispod sebe. Izbačeni član može se ponovno pridružiti.
roles-perm-ban = Banovanje članova
    .desc = Banovanje članova ispod sebe, čime ih se utišava i trajno odsijeca.
roles-perm-manage-messages = Upravljanje porukama
    .desc = Skrivanje poruka članova ispod sebe.
roles-perm-pin = Prikvačivanje poruka
    .desc = Prikvačivanje poruka u kanal da ih svi vide.
roles-perm-manage-threads = Upravljanje nitima
    .desc = Zaključavanje objava, uređivanje naslova i oznaka svake objave.
roles-perm-timeout = Privremeno utišavanje članova
    .desc = Utišavanje članova ispod sebe na neko vrijeme.
roles-perm-manage-nicknames = Upravljanje nadimcima
    .desc = Mijenjanje nadimaka članova ispod sebe.
roles-perm-view-channels = Pregled kanala
    .desc = Vidjeti kanale i čitati što se u njima objavljuje.
roles-perm-view-channels-locks = Dok je isključeno, kanali postaju privatni: mogu ih čitati samo uloge i članovi kojima kanal to dopusti.
roles-perm-send = Slanje poruka
    .desc = Objavljivanje u kanalima.
roles-perm-threads = Slanje u nitima
    .desc = Odgovaranje u nitima.
roles-perm-attach = Prilaganje datoteka
    .desc = Dijeljenje slika, videa i datoteka.
roles-perm-react = Dodavanje reakcija
    .desc = Reagiranje na poruke.
roles-perm-history = Čitanje povijesti poruka
    .desc = Čitanje onoga što je objavljeno prije nego što su mogli vidjeti kanal.
roles-perm-connect = Spajanje
    .desc = Pridruživanje pozivima.
roles-perm-speak = Govor
    .desc = Razgovor u pozivima.
roles-perm-video = Video
    .desc = Dijeljenje kamere ili zaslona u pozivima.
roles-perm-priority = Prioritetni govornik
    .desc = Biti čujan iznad drugih dok govore.
roles-perm-mute = Utišavanje članova
    .desc = Utišavanje članova ispod sebe u pozivima.
roles-perm-deafen = Isključivanje zvuka članovima
    .desc = Isključivanje zvuka članovima ispod sebe u pozivima.
roles-perm-move = Premještanje članova
    .desc = Premještanje članova ispod sebe između poziva.
roles-perm-mention-everyone = Spominjanje @everyone
    .desc = Obavještavanje svih odjednom i spominjanje bilo koje uloge.
roles-perm-change-nickname = Promjena nadimka
    .desc = Odabir imena pod kojim ih se zna u ovoj zajednici.

## Skupine pod kojima su dopuštenja navedena

roles-group-community = Zajednica
roles-group-moderation = Moderiranje
roles-group-channels = Kanali
roles-group-voice = Glas
roles-group-chat = Chat

## Popis uloga

roles-title = Uloge
roles-loading = Učitavanje...
roles-private-channel = privatni kanal
roles-owner = Vlasnik
roles-none = Još nema uloga. Izradi jednu da članovima počneš davati dopuštenja.
roles-unnamed = Uloga bez naziva
roles-held = { $count ->
    [one] { $count } član
    [few] { $count } člana
   *[other] { $count } članova
}
roles-held-everyone = svi članovi
roles-upgrade-title = Dostupne su nove uloge
roles-upgrade-text = @everyone, dopuštenja za kanale i glas te uloge koje možeš izbrisati. Sve uloge se prenose, a privatni kanali zadržavaju tko ih može čitati.
roles-upgrade = Prebaci
roles-create = Izradi ulogu
roles-lede = Članovi dobivaju dopuštenja svake uloge koju imaju. Uloga može upravljati samo ulogama ispod sebe, pa je redoslijed važan: povuci za slaganje.
roles-count = { $max ->
    [one] { $count } od { $max } uloge
    [few] { $count } od { $max } uloge
   *[other] { $count } od { $max } uloga
}

## Stranice jedne uloge

roles-back = Sve uloge
roles-everyone-lede = Što svaki član ima prije bilo koje uloge. Uloga to može dopuniti, ali nikad oduzeti.
roles-custom-colour = Prilagođena boja
roles-preview-unnamed = nova uloga
roles-new = Nova uloga
roles-read-only = Ova uloga je na istoj razini kao tvoja ili iznad nje, pa je možeš pregledati, ali ne i mijenjati.
roles-name = Naziv uloge
roles-colour = Boja uloge
roles-display-separately = Prikaži članove zasebno
    .desc = Navedi njezine članove pod nazivom uloge na popisu članova.
roles-mentionable = Dopusti svima spominjanje ove uloge
    .desc = Inače je obavještavaju samo članovi koji mogu spomenuti @everyone.
roles-access = Pristup
roles-access-every-channel = Svaki kanal
roles-access-only = samo #{ $channel }
roles-access-hint = Uloga ograničena na privatni kanal je popis pristupa tom kanalu: tko je ima, može čitati ondje. To se ne može promijeniti nakon što uloga postoji.
roles-access-scoped = Samo #{ $channel }. Tko ima ovu ulogu, može čitati taj kanal.
roles-access-everywhere = Svaki kanal.
roles-permissions-lede = Možeš uključiti samo dopuštenja koja i sam imaš.
roles-all-hold = Svi već imaju ovu ulogu.
roles-no-matches = Nema rezultata.
roles-cancel = Odustani
roles-adding = Dodavanje...
roles-add = Dodaj
roles-add-count = Dodaj { $count }
roles-nobody = Nitko još nema ovu ulogu.
roles-remove = Ukloni iz uloge
roles-members = Članovi
roles-add-members = Dodaj članove
roles-delete = Izbriši ulogu

## Brisanje uloge i prebacivanje zajednice na nove uloge

roles-new-name = nova uloga
roles-this-role = ova uloga
roles-delete-title = Brisanje uloge
roles-delete-text = { $holders ->
    [0] Izbrisati { $name }? Ovo se ne može poništiti.
    [one] Izbrisati { $name }? { $holders } član koji je ima gubi njezina dopuštenja. Ovo se ne može poništiti.
    [few] Izbrisati { $name }? { $holders } člana koja je imaju gube njezina dopuštenja. Ovo se ne može poništiti.
   *[other] Izbrisati { $name }? { $holders } članova koji je imaju gube njezina dopuštenja. Ovo se ne može poništiti.
}
roles-switch-title = Prelazak na nove uloge
roles-switch-text = Dodaje @everyone, dopuštenja za kanale i brisanje uloga. Sve uloge se prenose. Članovi sa starijim Vectorom zadržavaju uloge od prije prelaska i neće vidjeti kasnije promjene dok ne ažuriraju.
roles-switch = Prebaci
roles-name-required = Uloga treba naziv
roles-change-failed = Uloge nisu mogle biti promijenjene
roles-holders-failed = Nije moguće promijeniti tko ima ovu ulogu
