### sl: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Seznam vlog
    .keys = vloge vloga seznam vrstni red rang položaj ustvari dovoljenja

roles-section-everyone-permissions = Dovoljenja
    .keys = everyone vsi vloga dovoljenja izobči izključi upravljanje

roles-section-role-display = Prikaz
    .keys = ime vloge barva dostop kanal obseg

roles-section-role-permissions = Dovoljenja
    .keys = vloga dovoljenja izobči izključi upravljanje

roles-section-role-members = Člani
    .keys = člani vloge imetniki dodeli daj

roles-perm-manage-community = Upravljanje skupnosti
    .desc = Spreminja ime, ikono in opis skupnosti.

roles-perm-manage-channels = Upravljanje kanalov
    .desc = Ustvarja, preimenuje in briše kanale.

roles-perm-manage-roles = Upravljanje vlog
    .desc = Ustvarja in ureja vloge pod svojo ter jih dodeljuje članom.

roles-perm-create-invites = Ustvarjanje povabil
    .desc = Ustvarja povabilne povezave in neposredno vabi ljudi.

roles-perm-view-audit-log = Ogled dnevnika dejanj
    .desc = Vidi zapise o moderiranju in upravljanju.

roles-perm-kick = Izključevanje članov
    .desc = Odstranjuje člane na nižjem položaju. Izključeni član se lahko znova pridruži.

roles-perm-ban = Izobčanje članov
    .desc = Izobča člane na nižjem položaju: utihnejo in za vedno izgubijo dostop.

roles-perm-manage-messages = Upravljanje sporočil
    .desc = Skriva sporočila članov na nižjem položaju.

roles-perm-pin = Pripenjanje sporočil
    .desc = Pripenja sporočila v kanalu, da jih vidijo vsi.

roles-perm-manage-threads = Upravljanje niti
    .desc = Zaklepa objave ter ureja naslov in oznake katere koli objave.

roles-perm-timeout = Začasno utišanje članov
    .desc = Člane na nižjem položaju utiša za nekaj časa.

roles-perm-manage-nicknames = Upravljanje vzdevkov
    .desc = Spreminja vzdevke članov na nižjem položaju.

roles-perm-view-channels = Ogled kanalov
    .desc = Vidi kanale in bere, kar je v njih objavljeno.
roles-perm-view-channels-locks = Ko je izklopljeno, kanali postanejo zasebni: berejo jih lahko le vloge in člani, ki jim kanal to dovoli.

roles-perm-send = Pošiljanje sporočil
    .desc = Objavlja v kanalih.

roles-perm-threads = Pošiljanje v niti
    .desc = Odgovarja v nitih.

roles-perm-attach = Prilaganje datotek
    .desc = Deli slike, videoposnetke in datoteke.

roles-perm-react = Dodajanje odzivov
    .desc = Odziva se na sporočila.

roles-perm-history = Branje zgodovine sporočil
    .desc = Bere tudi tisto, kar je bilo napisano, preden je kanal postal viden.

roles-perm-connect = Povezovanje
    .desc = Pridružuje se klicem.

roles-perm-speak = Govor
    .desc = Govori v klicih.

roles-perm-video = Video
    .desc = V klicih deli kamero ali zaslon.

roles-perm-priority = Prednostni govorec
    .desc = Ko govori, je glasnejši od drugih.

roles-perm-mute = Izklapljanje mikrofona članom
    .desc = V klicih izklaplja mikrofon članom na nižjem položaju.

roles-perm-deafen = Izklapljanje zvoka članom
    .desc = V klicih izklaplja zvok članom na nižjem položaju.

roles-perm-move = Premikanje članov
    .desc = Med klici premika člane na nižjem položaju.

roles-perm-mention-everyone = Omemba @everyone
    .desc = Obvesti vse hkrati in omenja katero koli vlogo.

roles-perm-change-nickname = Spreminjanje vzdevka
    .desc = Izbere si vzdevek, ki velja v tej skupnosti.

roles-group-community = Skupnost

roles-group-moderation = Moderiranje

roles-group-channels = Kanali

roles-group-voice = Glas

roles-group-chat = Klepet

roles-title = Vloge

roles-loading = Nalaganje ...

roles-private-channel = zasebni kanal

roles-owner = Lastnik

roles-none = Ni še vlog. Ustvari prvo in članom dodeli dovoljenja.

roles-unnamed = Vloga brez imena

roles-held = { $count ->
    [one] { $count } član
    [two] { $count } člana
    [few] { $count } člani
   *[other] { $count } članov
}

roles-held-everyone = vsi člani

roles-upgrade-title = Na voljo so nove vloge

roles-upgrade-text = @everyone, dovoljenja za kanale in glas ter vloge, ki jih lahko izbrišeš. Vse vloge se prenesejo, zasebne kanale pa še naprej berejo isti ljudje.

roles-upgrade = Preklopi

roles-create = Ustvari vlogo

roles-lede = Član dobi dovoljenja vseh svojih vlog. Vloga lahko upravlja samo vloge pod seboj, zato je vrstni red pomemben: razporedi jih z vlečenjem.

roles-count = { $max ->
    [one] { $count } od { $max } vloge
    [two] { $count } od { $max } vlog
    [few] { $count } od { $max } vlog
   *[other] { $count } od { $max } vlog
}

roles-back = Vse vloge

roles-everyone-lede = Kar ima vsak član še pred vlogami. Vloga lahko temu kaj doda, nikoli pa ne odvzame.

roles-custom-colour = Barva po meri

roles-preview-unnamed = nova vloga

roles-new = Nova vloga

roles-read-only = Ta vloga je enaka ali višja od tvoje, zato jo lahko vidiš, ne moreš pa je spremeniti.

roles-name = Ime vloge

roles-colour = Barva vloge

roles-display-separately = Prikaži člane posebej
    .desc = Na seznamu članov so njeni člani zbrani pod imenom vloge.

roles-mentionable = To vlogo lahko omeni kdor koli
    .desc = Sicer jo lahko obvestijo samo člani, ki smejo omeniti @everyone.

roles-access = Dostop

roles-access-every-channel = Vsi kanali

roles-access-only = Samo #{ $channel }

roles-access-hint = Vloga, omejena na zasebni kanal, je hkrati njegov seznam dostopa: kdor jo ima, lahko bere kanal. Ko je vloga ustvarjena, tega ni več mogoče spremeniti.

roles-access-scoped = Samo #{ $channel }. Kanal lahko bere, kdor ima to vlogo.

roles-access-everywhere = Vsi kanali.

roles-permissions-lede = Vklopiš lahko samo dovoljenja, ki jih imaš tudi ti.

roles-all-hold = To vlogo že imajo vsi.

roles-no-matches = Ni zadetkov.

roles-cancel = Prekliči

roles-adding = Dodajanje ...

roles-add = Dodaj

roles-add-count = Dodaj ({ $count })

roles-nobody = Te vloge še nima nihče.

roles-remove = Odvzemi vlogo

roles-members = Člani

roles-add-members = Dodaj člane

roles-delete = Izbriši vlogo

roles-new-name = nova vloga

roles-this-role = brez imena

roles-delete-title = Izbriši vlogo

roles-delete-text = { $holders ->
    [0] Želiš izbrisati vlogo { $name }? Tega ni mogoče razveljaviti.
    [one] Želiš izbrisati vlogo { $name }? Njena dovoljenja bo izgubil { $holders } član. Tega ni mogoče razveljaviti.
    [two] Želiš izbrisati vlogo { $name }? Njena dovoljenja bosta izgubila { $holders } člana. Tega ni mogoče razveljaviti.
    [few] Želiš izbrisati vlogo { $name }? Njena dovoljenja bodo izgubili { $holders } člani. Tega ni mogoče razveljaviti.
   *[other] Želiš izbrisati vlogo { $name }? Njena dovoljenja bo izgubilo { $holders } članov. Tega ni mogoče razveljaviti.
}

roles-switch-title = Preklopi na nove vloge

roles-switch-text = Doda @everyone, dovoljenja za kanale in brisanje vlog. Vse vloge se prenesejo. Člani s starejšim Vectorjem obdržijo vloge izpred preklopa in poznejših sprememb ne vidijo, dokler ne posodobijo.

roles-switch = Preklopi

roles-name-required = Vloga potrebuje ime

roles-change-failed = Vlog ni bilo mogoče spremeniti

roles-holders-failed = Ni bilo mogoče spremeniti, kdo ima to vlogo
