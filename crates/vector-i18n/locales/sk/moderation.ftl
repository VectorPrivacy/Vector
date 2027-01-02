moderation-title = Moderácia
moderation-unnamed = Komunita
moderation-epoch = Epocha { $epoch }
moderation-close = Zavrieť
moderation-tab-members = Členovia
moderation-tab-policies = Politiky
moderation-search = Hľadať členov...
moderation-ago-unknown = neznáme
moderation-ago-seconds = { $count } s
moderation-ago-minutes = { $count } min
moderation-ago-hours = { $count } h
moderation-ago-days = { $count } d
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } r
moderation-raid = { $count ->
    [one] Nájazd: { $count } označený účet.
    [few] Nájazd: { $count } označené účty.
    [many] Nájazd: { $count } označeného účtu.
   *[other] Nájazd: { $count } označených účtov.
}
moderation-raid-cohort = { $count } napísalo „{ $sample }“.
moderation-raid-burst = { $count } sa pripojilo v rozmedzí { $span }.
moderation-raid-unticked = Začínajú nezačiarknutí, takže sú to tí, ktorí budú odstránení.
moderation-publishing = Zverejňujem. Nechaj toto otvorené, kým sa to nedokončí.
moderation-stat-members = Členovia
moderation-stat-trusted = Dôveryhodní
moderation-stat-staff = Tím
moderation-stat-flagged = Označení
moderation-filter-all = Všetci
moderation-filter-removing = Odstraňovaní
moderation-filter-staying = Zostávajúci
moderation-kept-note = Predvolene zostanú všetci. Zruš začiarknutie pri niekom, aby bol pri ďalšej rotácii odrezaný.
moderation-no-match = Nezodpovedajú žiadni členovia.
moderation-protected = Chránený
moderation-badge-owner = Vlastník
moderation-badge-you = Ty
moderation-badge-staff = Tím
moderation-badge-regular = Stály
moderation-badge-check = Skontrolovať
moderation-meta-here = tu <b>{ $age }</b>
moderation-meta-age-unknown = vek neznámy
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> správa
    [few] <b>{ $count }</b> správy
    [many] <b>{ $count }</b> správy
   *[other] <b>{ $count }</b> správ
}
moderation-meta-distinct = <b>{ $count }</b> rôznych
moderation-meta-via = cez { $label }
moderation-staying = <b>{ $count }</b> zostáva
moderation-removing = <b>{ $count }</b> sa odstraňuje
moderation-banlist = zoznam banov { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Odvolať { $count } pozvánku
    [few] Odvolať { $count } pozvánky
    [many] Odvolať { $count } pozvánky
   *[other] Odvolať { $count } pozvánok
}
moderation-no-invites = Žiadne pozývacie odkazy
moderation-remove-rotate = Odstrániť { $count } a rotovať
moderation-rotate = Rotovať kľúče
moderation-ban-rotate-count = Zabanovať { $count } a rotovať
moderation-ban-rotate = Zabanovať a rotovať
moderation-banlist-full = { $room ->
    [one] Zoznam banov pojme { $max }; voľné je len { $room } miesto. Radšej rotuj: nemá žiadny strop.
    [few] Zoznam banov pojme { $max }; voľné sú len { $room } miesta. Radšej rotuj: nemá žiadny strop.
    [many] Zoznam banov pojme { $max }; voľného je len { $room } miesta. Radšej rotuj: nemá žiadny strop.
   *[other] Zoznam banov pojme { $max }; voľných je len { $room } miest. Radšej rotuj: nemá žiadny strop.
}
moderation-revoke-title = Odvolať všetky pozývacie odkazy
moderation-revoke-text = { $count ->
    [one] Vyradiť verejný pozývací odkaz? Nikto, kto ho má, sa už nebude môcť pripojiť. Existujúcich členov sa to netýka.
    [few] Vyradiť všetky { $count } verejné pozývacie odkazy? Nikto, kto niektorý má, sa už nebude môcť pripojiť. Existujúcich členov sa to netýka.
    [many] Vyradiť všetkých { $count } verejného pozývacieho odkazu? Nikto, kto niektorý má, sa už nebude môcť pripojiť. Existujúcich členov sa to netýka.
   *[other] Vyradiť všetkých { $count } verejných pozývacích odkazov? Nikto, kto niektorý má, sa už nebude môcť pripojiť. Existujúcich členov sa to netýka.
}
moderation-remove-title = Odstrániť členov a rotovať
moderation-remove-text = { $count ->
    [one] Odstrániť { $count } člena z komunity a potom vytvoriť novú epochu, ktorú môže sledovať len { $kept } zostávajúcich. Budú vyradení zo zoznamu členov všetkých a stratia prístup, bez zabanovania.
    [few] Odstrániť { $count } členov z komunity a potom vytvoriť novú epochu, ktorú môže sledovať len { $kept } zostávajúcich. Budú vyradení zo zoznamu členov všetkých a stratia prístup, bez zabanovania.
    [many] Odstrániť { $count } člena z komunity a potom vytvoriť novú epochu, ktorú môže sledovať len { $kept } zostávajúcich. Budú vyradení zo zoznamu členov všetkých a stratia prístup, bez zabanovania.
   *[other] Odstrániť { $count } členov z komunity a potom vytvoriť novú epochu, ktorú môže sledovať len { $kept } zostávajúcich. Budú vyradení zo zoznamu členov všetkých a stratia prístup, bez zabanovania.
}
moderation-remove-slow = Zverejní sa jedno odstránenie na člena, takže { $count } chvíľu potrvá.
moderation-rotate-title = Rotovať kľúče
moderation-rotate-text = Vytvorí novú epochu pre všetkých, ktorí sú práve v komunite. Použi to, keď unikol pozývací odkaz, ale všetci členovia sú skutoční.
moderation-links-live = { $count ->
    [one] { $count } pozývací odkaz stále funguje. Ktokoľvek, kto ho má, sa hneď po tomto môže vrátiť. Najprv ho odvolaj.
    [few] { $count } pozývacie odkazy stále fungujú. Ktokoľvek, kto niektorý má, sa hneď po tomto môže vrátiť. Najprv ich odvolaj.
    [many] { $count } pozývacieho odkazu stále funguje. Ktokoľvek, kto niektorý má, sa hneď po tomto môže vrátiť. Najprv ich odvolaj.
   *[other] { $count } pozývacích odkazov stále funguje. Ktokoľvek, kto niektorý má, sa hneď po tomto môže vrátiť. Najprv ich odvolaj.
}
moderation-ban-title = Zabanovať a rotovať
moderation-ban-text = { $count ->
    [one] Zabanovať { $count } člena a rotovať kľúče okolo neho. Bude pridaný do zoznamu banov, zbavený všetkých rolí a nebude sa môcť vrátiť, kým mu ban nezrušíš.
    [few] Zabanovať { $count } členov a rotovať kľúče okolo nich. Budú pridaní do zoznamu banov, zbavení všetkých rolí a nebudú sa môcť vrátiť, kým im ban nezrušíš.
    [many] Zabanovať { $count } člena a rotovať kľúče okolo nich. Budú pridaní do zoznamu banov, zbavení všetkých rolí a nebudú sa môcť vrátiť, kým im ban nezrušíš.
   *[other] Zabanovať { $count } členov a rotovať kľúče okolo nich. Budú pridaní do zoznamu banov, zbavení všetkých rolí a nebudú sa môcť vrátiť, kým im ban nezrušíš.
}
moderation-revoking = Odvolávam pozývacie odkazy…
moderation-revoked = { $count ->
    [one] Odvolaný { $count } pozývací odkaz
    [few] Odvolané { $count } pozývacie odkazy
    [many] Odvolaného { $count } pozývacieho odkazu
   *[other] Odvolaných { $count } pozývacích odkazov
}
moderation-revoked-some = Odvolané: { $count }, zlyhalo: { $failed }
moderation-revoke-failed = Odvolanie sa nepodarilo
moderation-banning = Banujem { $count }…
moderation-removing-progress = Odstraňujem { $done }/{ $total }
moderation-removing-percent = { $percent }% — nechaj toto otvorené, kým sa to nedokončí.
moderation-rotating = Rotujem kľúče…
moderation-banned = Zabanovaných: { $count }, kľúče rotované.
moderation-removed = Odstránených: { $count }, kľúče rotované.
moderation-removed-refused = Odstránených: { $count }, kľúče rotované. Odmietlo: { $refused }.
moderation-rotated = Kľúče rotované.
moderation-ban-failed = Ban sa nepodaril
moderation-ban-unrotated = Zabanované, ale kľúče sa NErotovali
moderation-ban-unrotated-text = { $count ->
    [one] { $count } účet je zabanovaný a nemôže písať. Stále má aktuálny kľúč a môže ČÍTAŤ, kým sa rotácia neuskutoční. Dokonči to cez Rotovať kľúče.
    [few] { $count } účty sú zabanované a nemôžu písať. Stále majú aktuálny kľúč a môžu ČÍTAŤ, kým sa rotácia neuskutoční. Dokonči to cez Rotovať kľúče.
    [many] { $count } účtu je zabanovaného a nemôže písať. Stále majú aktuálny kľúč a môžu ČÍTAŤ, kým sa rotácia neuskutoční. Dokonči to cez Rotovať kľúče.
   *[other] { $count } účtov je zabanovaných a nemôžu písať. Stále majú aktuálny kľúč a môžu ČÍTAŤ, kým sa rotácia neuskutoční. Dokonči to cez Rotovať kľúče.
}
moderation-remove-failed = Odstránenie sa nepodarilo dokončiť
moderation-no-data = Žiadne údaje o moderácii.
