### cs: machine-drafted, awaiting review by native speakers.

moderation-title = Moderace

moderation-unnamed = Komunita

moderation-epoch = Epocha { $epoch }

moderation-close = Zavřít

moderation-tab-members = Členové

moderation-tab-policies = Zásady

moderation-search = Hledat členy...

moderation-ago-unknown = neznámé

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min

moderation-ago-hours = { $count } h

moderation-ago-days = { $count } d

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } r

moderation-raid = { $count ->
    [one] Nájezd: označen { $count } účet.
    [few] Nájezd: označeny { $count } účty.
    [many] Nájezd: označeno { $count } účtu.
   *[other] Nájezd: označeno { $count } účtů.
}

moderation-raid-cohort = { $count } napsalo „{ $sample }“.

moderation-raid-burst = { $count } se připojilo během { $span } od sebe.

moderation-raid-unticked = Začínají neoznačení, takže jsou ti, kdo budou odebráni.

moderation-publishing = Publikuji. Nech toto otevřené, dokud neskončí.

moderation-stat-members = Členové

moderation-stat-trusted = Důvěryhodní

moderation-stat-staff = Tým

moderation-stat-flagged = Označení

moderation-filter-all = Všichni

moderation-filter-removing = Odebírají se

moderation-filter-staying = Zůstávají

moderation-kept-note = Všichni jsou ve výchozím stavu ponecháni. Zruš označení u někoho, abys ho při další výměně klíčů odřízl(a).

moderation-no-match = Žádní členové neodpovídají.

moderation-protected = Chráněn

moderation-badge-owner = Vlastník

moderation-badge-you = Ty

moderation-badge-staff = Tým

moderation-badge-regular = Štamgast

moderation-badge-check = Zkontrolovat

moderation-meta-here = tu je <b>{ $age }</b>

moderation-meta-age-unknown = stáří neznámé

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> zpr.
    [few] <b>{ $count }</b> zpr.
    [many] <b>{ $count }</b> zpr.
   *[other] <b>{ $count }</b> zpr.
}

moderation-meta-distinct = <b>{ $count }</b> různých

moderation-meta-via = přes { $label }

moderation-staying = zůstává <b>{ $count }</b>

moderation-removing = odebírá se <b>{ $count }</b>

moderation-banlist = seznam banů { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Zrušit { $count } pozvánku
    [few] Zrušit { $count } pozvánky
    [many] Zrušit { $count } pozvánky
   *[other] Zrušit { $count } pozvánek
}

moderation-no-invites = Žádné odkazy s pozvánkou

moderation-remove-rotate = Odebrat { $count } a vyměnit klíče

moderation-rotate = Vyměnit klíče

moderation-ban-rotate-count = Zabanovat { $count } a vyměnit klíče

moderation-ban-rotate = Zabanovat a vyměnit klíče

moderation-banlist-full = { $room ->
    [one] Seznam banů pojme { $max }; volné je jen { $room } místo. Raději vyměň klíče: nemá limit.
    [few] Seznam banů pojme { $max }; volná jsou jen { $room } místa. Raději vyměň klíče: nemá limit.
    [many] Seznam banů pojme { $max }; volného je jen { $room } místa. Raději vyměň klíče: nemá limit.
   *[other] Seznam banů pojme { $max }; volných je jen { $room } míst. Raději vyměň klíče: nemá limit.
}

moderation-revoke-title = Zrušit všechny odkazy s pozvánkou

moderation-revoke-text = { $count ->
    [one] Vyřadit veřejný odkaz s pozvánkou? Kdokoli, kdo ho má, se už nemůže připojit. Stávající členové zůstanou nedotčeni.
    [few] Vyřadit všechny { $count } veřejné odkazy s pozvánkou? Kdokoli, kdo nějaký má, se už nemůže připojit. Stávající členové zůstanou nedotčeni.
    [many] Vyřadit všech { $count } veřejného odkazu s pozvánkou? Kdokoli, kdo nějaký má, se už nemůže připojit. Stávající členové zůstanou nedotčeni.
   *[other] Vyřadit všech { $count } veřejných odkazů s pozvánkou? Kdokoli, kdo nějaký má, se už nemůže připojit. Stávající členové zůstanou nedotčeni.
}

moderation-remove-title = Odebrat členy a vyměnit klíče

moderation-remove-text = { $count ->
    [one] Odebrat { $count } člena z komunity a vytvořit novou epochu, kterou mohou následovat jen zbývající ({ $kept }). Zmizí ze seznamu členů všech a ztratí přístup, aniž by byli zabanováni.
    [few] Odebrat { $count } členy z komunity a vytvořit novou epochu, kterou mohou následovat jen zbývající ({ $kept }). Zmizí ze seznamu členů všech a ztratí přístup, aniž by byli zabanováni.
    [many] Odebrat { $count } člena z komunity a vytvořit novou epochu, kterou mohou následovat jen zbývající ({ $kept }). Zmizí ze seznamu členů všech a ztratí přístup, aniž by byli zabanováni.
   *[other] Odebrat { $count } členů z komunity a vytvořit novou epochu, kterou mohou následovat jen zbývající ({ $kept }). Zmizí ze seznamu členů všech a ztratí přístup, aniž by byli zabanováni.
}

moderation-remove-slow = Publikuje se jedno odebrání na člena, takže { $count } bude chvíli trvat.

moderation-rotate-title = Vyměnit klíče

moderation-rotate-text = Vytvoří novou epochu pro všechny, kdo jsou právě v komunitě. Použij, když unikl odkaz s pozvánkou, ale všichni členové jsou skuteční.

moderation-links-live = { $count ->
    [one] 1 odkaz s pozvánkou stále platí. Kdokoli, kdo ho má, se může hned potom znovu připojit. Nejdřív ho zruš.
    [few] { $count } odkazy s pozvánkou stále platí. Kdokoli, kdo nějaký má, se může hned potom znovu připojit. Nejdřív je zruš.
    [many] { $count } odkazu s pozvánkou stále platí. Kdokoli, kdo nějaký má, se může hned potom znovu připojit. Nejdřív je zruš.
   *[other] { $count } odkazů s pozvánkou stále platí. Kdokoli, kdo nějaký má, se může hned potom znovu připojit. Nejdřív je zruš.
}

moderation-ban-title = Zabanovat a vyměnit klíče

moderation-ban-text = { $count ->
    [one] Zabanovat { $count } člena a vyměnit klíče kolem něj. Bude přidán na seznam banů, zbaven všech rolí a nemůže se vrátit, dokud mu ban nezrušíš.
    [few] Zabanovat { $count } členy a vyměnit klíče kolem nich. Budou přidáni na seznam banů, zbaveni všech rolí a nemohou se vrátit, dokud jim ban nezrušíš.
    [many] Zabanovat { $count } člena a vyměnit klíče kolem nich. Budou přidáni na seznam banů, zbaveni všech rolí a nemohou se vrátit, dokud jim ban nezrušíš.
   *[other] Zabanovat { $count } členů a vyměnit klíče kolem nich. Budou přidáni na seznam banů, zbaveni všech rolí a nemohou se vrátit, dokud jim ban nezrušíš.
}

moderation-revoking = Ruším odkazy s pozvánkou…

moderation-revoked = { $count ->
    [one] Zrušen { $count } odkaz s pozvánkou
    [few] Zrušeny { $count } odkazy s pozvánkou
    [many] Zrušeno { $count } odkazu s pozvánkou
   *[other] Zrušeno { $count } odkazů s pozvánkou
}

moderation-revoked-some = Zrušeno { $count }, { $failed } se nezdařilo

moderation-revoke-failed = Zrušení se nezdařilo

moderation-banning = Banuji { $count }…

moderation-removing-progress = Odebírám { $done }/{ $total }

moderation-removing-percent = { $percent }% — nech toto otevřené, dokud neskončí.

moderation-rotating = Vyměňuji klíče…

moderation-banned = Zabanováno { $count }, klíče vyměněny.

moderation-removed = Odebráno { $count }, klíče vyměněny.

moderation-removed-refused = Odebráno { $count }, klíče vyměněny. { $refused } odmítlo.

moderation-rotated = Klíče vyměněny.

moderation-ban-failed = Ban se nezdařil

moderation-ban-unrotated = Zabanováno, ale klíče se NEVYMĚNILY

moderation-ban-unrotated-text = { $count ->
    [one] { $count } účet je zabanovaný a nemůže psát. Stále má aktuální klíč a může ČÍST, dokud neproběhne výměna klíčů. Dokonči to pomocí Vyměnit klíče.
    [few] { $count } účty jsou zabanované a nemohou psát. Stále mají aktuální klíč a mohou ČÍST, dokud neproběhne výměna klíčů. Dokonči to pomocí Vyměnit klíče.
    [many] { $count } účtu je zabanovaných a nemohou psát. Stále mají aktuální klíč a mohou ČÍST, dokud neproběhne výměna klíčů. Dokonči to pomocí Vyměnit klíče.
   *[other] { $count } účtů je zabanovaných a nemohou psát. Stále mají aktuální klíč a mohou ČÍST, dokud neproběhne výměna klíčů. Dokonči to pomocí Vyměnit klíče.
}

moderation-remove-failed = Odebrání se nepodařilo dokončit

moderation-no-data = Žádná data moderace.
