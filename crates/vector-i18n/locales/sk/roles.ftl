roles-section-role-list = Zoznam rolí
    .keys = roly rola zoznam poradie hodnosť hodnost vytvoriť vytvorit oprávnenia opravnenia
roles-section-everyone-permissions = Oprávnenia
    .keys = všetci vsetci rola oprávnenia opravnenia ban vyhodiť vyhodit spravovať spravovat
roles-section-role-display = Zobrazenie
    .keys = rola názov nazov farba prístup pristup kanál kanal rozsah
roles-section-role-permissions = Oprávnenia
    .keys = rola oprávnenia opravnenia ban vyhodiť vyhodit spravovať spravovat
roles-section-role-members = Členovia
    .keys = rola členovia clenovia držitelia drzitelia prideliť prideliť dať dat
roles-perm-manage-community = Spravovať komunitu
    .desc = Meniť názov, ikonu a popis komunity.
roles-perm-manage-channels = Spravovať kanály
    .desc = Vytvárať, premenovávať a odstraňovať kanály.
roles-perm-manage-roles = Spravovať roly
    .desc = Vytvárať a upravovať roly pod vlastnou a prideľovať ich členom.
roles-perm-create-invites = Vytvárať pozvánky
    .desc = Vytvárať pozývacie odkazy a pozývať ľudí priamo.
roles-perm-view-audit-log = Zobraziť denník auditu
    .desc = Vidieť záznam moderátorských a správcovských akcií.
roles-perm-kick = Vyhadzovať členov
    .desc = Odstrániť členov pod vlastnou rolou. Vyhodený člen sa môže vrátiť.
roles-perm-ban = Banovať členov
    .desc = Zabanovať členov pod vlastnou rolou, čím sa umlčia a natrvalo odrežú.
roles-perm-manage-messages = Spravovať správy
    .desc = Skrývať správy členov pod vlastnou rolou.
roles-perm-pin = Pripínať správy
    .desc = Pripnúť správy do kanála, aby ich videli všetci.
roles-perm-manage-threads = Spravovať vlákna
    .desc = Zamykať príspevky, upravovať názov a štítky ľubovoľného príspevku.
roles-perm-timeout = Dočasne umlčať členov
    .desc = Na chvíľu umlčať členov pod vlastnou rolou.
roles-perm-manage-nicknames = Spravovať prezývky
    .desc = Meniť prezývky členov pod vlastnou rolou.
roles-perm-view-channels = Zobraziť kanály
    .desc = Vidieť kanály a čítať, čo sa v nich píše.
roles-perm-view-channels-locks = Kým je to vypnuté, kanály sú súkromné: čítať ich môžu len roly a členovia, ktorým to kanál povolí.
roles-perm-send = Posielať správy
    .desc = Písať do kanálov.
roles-perm-threads = Písať vo vláknach
    .desc = Odpovedať vo vláknach.
roles-perm-attach = Prikladať súbory
    .desc = Zdieľať obrázky, videá a súbory.
roles-perm-react = Pridávať reakcie
    .desc = Reagovať na správy.
roles-perm-history = Čítať históriu správ
    .desc = Čítať, čo bolo napísané predtým, než kanál mohli vidieť.
roles-perm-connect = Pripojiť sa
    .desc = Pripájať sa k hovorom.
roles-perm-speak = Hovoriť
    .desc = Rozprávať v hovoroch.
roles-perm-video = Video
    .desc = Zdieľať kameru alebo obrazovku v hovoroch.
roles-perm-priority = Prioritný hovoriaci
    .desc = Byť počuť nad ostatnými, keď hovoria.
roles-perm-mute = Stlmiť členov
    .desc = Stlmiť členov pod vlastnou rolou v hovoroch.
roles-perm-deafen = Ohlušiť členov
    .desc = Ohlušiť členov pod vlastnou rolou v hovoroch.
roles-perm-move = Presúvať členov
    .desc = Presúvať členov pod vlastnou rolou medzi hovormi.
roles-perm-mention-everyone = Označiť @everyone
    .desc = Upozorniť všetkých naraz a označiť ľubovoľnú rolu.
roles-perm-change-nickname = Zmeniť prezývku
    .desc = Vybrať si, ako ich volajú v tejto komunite.
roles-group-community = Komunita
roles-group-moderation = Moderácia
roles-group-channels = Kanály
roles-group-voice = Hlas
roles-group-chat = Chat
roles-title = Roly
roles-loading = Načítavam...
roles-private-channel = súkromný kanál
roles-owner = Vlastník
roles-none = Zatiaľ žiadne roly. Vytvor jednu a začni členom prideľovať oprávnenia.
roles-unnamed = Rola bez názvu
roles-held = { $count ->
    [one] { $count } člen
    [few] { $count } členovia
    [many] { $count } člena
   *[other] { $count } členov
}
roles-held-everyone = všetci členovia
roles-upgrade-title = Sú dostupné nové roly
roles-upgrade-text = @everyone, oprávnenia pre kanály a hlas a roly, ktoré môžeš odstrániť. Každá rola sa prenesie a súkromné kanály si zachovajú, kto ich môže čítať.
roles-upgrade = Prepnúť
roles-create = Vytvoriť rolu
roles-lede = Členovia dostanú oprávnenia každej roly, ktorú majú. Rola môže spravovať iba roly pod sebou, takže na poradí záleží: usporiadaj ich presúvaním.
roles-count = { $max ->
    [one] { $count } z { $max } roly
    [few] { $count } z { $max } rolí
    [many] { $count } z { $max } roly
   *[other] { $count } z { $max } rolí
}
roles-back = Všetky roly
roles-everyone-lede = Čo majú všetci členovia ešte pred akoukoľvek rolou. Rola k tomu môže pridať, nikdy však nič odobrať.
roles-custom-colour = Vlastná farba
roles-preview-unnamed = nová rola
roles-new = Nová rola
roles-read-only = Táto rola je na úrovni tvojej vlastnej alebo nad ňou, takže ju môžeš zobraziť, ale nie zmeniť.
roles-name = Názov roly
roles-colour = Farba roly
roles-display-separately = Zobraziť členov samostatne
    .desc = Zoznam jej členov sa v zozname členov zobrazí pod názvom roly.
roles-mentionable = Povoliť komukoľvek označiť túto rolu
    .desc = Inak ju upozornia iba členovia, ktorí môžu označiť @everyone.
roles-access = Prístup
roles-access-every-channel = Každý kanál
roles-access-only = Iba #{ $channel }
roles-access-hint = Rola obmedzená na súkromný kanál je zoznamom prístupu k tomuto kanálu: kto ju má, môže tam čítať. Po vytvorení roly sa to nedá zmeniť.
roles-access-scoped = Iba #{ $channel }. Kto má túto rolu, môže čítať tento kanál.
roles-access-everywhere = Každý kanál.
roles-permissions-lede = Zapnúť môžeš iba oprávnenia, ktoré máš sám.
roles-all-hold = Túto rolu už majú všetci.
roles-no-matches = Nič sa nenašlo.
roles-cancel = Zrušiť
roles-adding = Pridávam...
roles-add = Pridať
roles-add-count = Pridať { $count }
roles-nobody = Túto rolu zatiaľ nemá nikto.
roles-remove = Odstrániť z roly
roles-members = Členovia
roles-add-members = Pridať členov
roles-delete = Odstrániť rolu
roles-new-name = nová rola
roles-this-role = táto rola
roles-delete-title = Odstrániť rolu
roles-delete-text = { $holders ->
    [0] Odstrániť { $name }? Toto sa nedá vrátiť späť.
    [one] Odstrániť { $name }? Člen, ktorý ju má, stratí jej oprávnenia. Toto sa nedá vrátiť späť.
    [few] Odstrániť { $name }? { $holders } členovia, ktorí ju majú, stratia jej oprávnenia. Toto sa nedá vrátiť späť.
    [many] Odstrániť { $name }? { $holders } člena, ktorí ju majú, stratia jej oprávnenia. Toto sa nedá vrátiť späť.
   *[other] Odstrániť { $name }? { $holders } členov, ktorí ju majú, stratia jej oprávnenia. Toto sa nedá vrátiť späť.
}
roles-switch-title = Prepnúť na nové roly
roles-switch-text = Pridá @everyone, oprávnenia pre kanály a odstraňovanie rolí. Každá rola sa prenesie. Členovia so staršou verziou Vectora si ponechajú roly spred prepnutia a neuvidia neskoršie zmeny, kým neaktualizujú.
roles-switch = Prepnúť
roles-name-required = Rola potrebuje názov
roles-change-failed = Roly sa nepodarilo zmeniť
roles-holders-failed = Nepodarilo sa zmeniť, kto túto rolu má
