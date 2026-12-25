### sl: machine-drafted, awaiting review by native speakers.

moderation-title = Moderiranje

moderation-unnamed = Skupnost

moderation-epoch = Obdobje { $epoch }

moderation-close = Zapri

moderation-tab-members = Člani

moderation-tab-policies = Pravilniki

moderation-search = Poišči člane ...

moderation-ago-unknown = neznano

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min

moderation-ago-hours = { $count } h

moderation-ago-days = { $count } d

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } l.

moderation-raid = { $count ->
    [one] Množični napad: { $count } označen račun.
    [two] Množični napad: { $count } označena računa.
    [few] Množični napad: { $count } označeni računi.
   *[other] Množični napad: { $count } označenih računov.
}

moderation-raid-cohort = Enaka objava »{ $sample }«, število računov: { $count }.

moderation-raid-burst = Pridružitve v razmiku { $span }: { $count }.

moderation-raid-unticked = Na začetku niso obkljukani, torej bodo odstranjeni.

moderation-publishing = Objavljanje. Pusti to okno odprto, dokler se ne konča.

moderation-stat-members = Člani

moderation-stat-trusted = Zaupanja vredni

moderation-stat-staff = Ekipa

moderation-stat-flagged = Označeni

moderation-filter-all = Vsi

moderation-filter-removing = Za odstranitev

moderation-filter-staying = Ostanejo

moderation-kept-note = Privzeto ostanejo vsi. Odstrani kljukico pri tistem, ki naj ob naslednji zamenjavi ključev izgubi dostop.

moderation-no-match = Noben član ne ustreza.

moderation-protected = Zaščiteno

moderation-badge-owner = Lastnik

moderation-badge-you = Ti

moderation-badge-staff = Ekipa

moderation-badge-regular = Stalni član

moderation-badge-check = Preveri

moderation-meta-here = tu že <b>{ $age }</b>

moderation-meta-age-unknown = starost neznana

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> sporočilo
    [two] <b>{ $count }</b> sporočili
    [few] <b>{ $count }</b> sporočila
   *[other] <b>{ $count }</b> sporočil
}

moderation-meta-distinct = različnih: <b>{ $count }</b>

moderation-meta-via = prek { $label }

moderation-staying = ostanejo: <b>{ $count }</b>

moderation-removing = za odstranitev: <b>{ $count }</b>

moderation-banlist = izobčeni { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Prekliči { $count } povabilo
    [two] Prekliči { $count } povabili
    [few] Prekliči { $count } povabila
   *[other] Prekliči { $count } povabil
}

moderation-no-invites = Ni povabilnih povezav

moderation-remove-rotate = Odstrani ({ $count }) in zamenjaj ključe

moderation-rotate = Zamenjaj ključe

moderation-ban-rotate-count = Izobči ({ $count }) in zamenjaj ključe

moderation-ban-rotate = Izobči in zamenjaj ključe

moderation-banlist-full = { $room ->
    [one] Na seznamu izobčenih je prostora za { $max }; prosto je samo še { $room } mesto. Raje zamenjaj ključe: to nima omejitve.
    [two] Na seznamu izobčenih je prostora za { $max }; prosti sta samo še { $room } mesti. Raje zamenjaj ključe: to nima omejitve.
    [few] Na seznamu izobčenih je prostora za { $max }; prosta so samo še { $room } mesta. Raje zamenjaj ključe: to nima omejitve.
   *[other] Na seznamu izobčenih je prostora za { $max }; prostih je samo še { $room } mest. Raje zamenjaj ključe: to nima omejitve.
}

moderation-revoke-title = Prekliči vse povabilne povezave

moderation-revoke-text = { $count ->
    [one] Želiš preklicati { $count } javno povabilno povezavo? Kdor jo ima, se ne bo več mogel pridružiti. Na obstoječe člane to ne vpliva.
    [two] Želiš preklicati { $count } javni povabilni povezavi? Kdor ima katero od njiju, se ne bo več mogel pridružiti. Na obstoječe člane to ne vpliva.
    [few] Želiš preklicati vse { $count } javne povabilne povezave? Kdor ima katero od njih, se ne bo več mogel pridružiti. Na obstoječe člane to ne vpliva.
   *[other] Želiš preklicati vseh { $count } javnih povabilnih povezav? Kdor ima katero od njih, se ne bo več mogel pridružiti. Na obstoječe člane to ne vpliva.
}

moderation-remove-title = Odstrani člane in zamenjaj ključe

moderation-remove-text = { $count ->
    [one] Iz skupnosti bo odstranjen { $count } član, nato se začne novo obdobje ključev, ki mu lahko sledijo samo preostali ({ $kept }). Odstranjeni izgine s seznamov članov in izgubi dostop, ni pa izobčen.
    [two] Iz skupnosti bosta odstranjena { $count } člana, nato se začne novo obdobje ključev, ki mu lahko sledijo samo preostali ({ $kept }). Odstranjena izgineta s seznamov članov in izgubita dostop, nista pa izobčena.
    [few] Iz skupnosti bodo odstranjeni { $count } člani, nato se začne novo obdobje ključev, ki mu lahko sledijo samo preostali ({ $kept }). Odstranjeni izginejo s seznamov članov in izgubijo dostop, niso pa izobčeni.
   *[other] Iz skupnosti bo odstranjenih { $count } članov, nato se začne novo obdobje ključev, ki mu lahko sledijo samo preostali ({ $kept }). Odstranjeni izginejo s seznamov članov in izgubijo dostop, niso pa izobčeni.
}

moderation-remove-slow = Vsaka odstranitev se objavi posebej, zato bo to ({ $count }) trajalo nekaj časa.

moderation-rotate-title = Zamenjaj ključe

moderation-rotate-text = Začni novo obdobje ključev za vse, ki so zdaj v skupnosti. Uporabi to, če je povabilna povezava prišla v napačne roke, člani pa so vsi pravi.

moderation-links-live = { $count ->
    [one] Dejavna je še { $count } povabilna povezava. Kdor jo ima, se lahko takoj po tem znova pridruži. Najprej jo prekliči.
    [two] Dejavni sta še { $count } povabilni povezavi. Kdor ima katero od njiju, se lahko takoj po tem znova pridruži. Najprej ju prekliči.
    [few] Dejavne so še { $count } povabilne povezave. Kdor ima katero od njih, se lahko takoj po tem znova pridruži. Najprej jih prekliči.
   *[other] Dejavnih je še { $count } povabilnih povezav. Kdor ima katero od njih, se lahko takoj po tem znova pridruži. Najprej jih prekliči.
}

moderation-ban-title = Izobči in zamenjaj ključe

moderation-ban-text = { $count ->
    [one] Izobčen bo { $count } član, ključi pa zamenjani brez njega. Dodan bo na seznam izobčenih, izgubil bo vse vloge in se ne bo mogel vrniti, dokler izobčenje ni preklicano.
    [two] Izobčena bosta { $count } člana, ključi pa zamenjani brez njiju. Dodana bosta na seznam izobčenih, izgubila bosta vse vloge in se ne bosta mogla vrniti, dokler izobčenje ni preklicano.
    [few] Izobčeni bodo { $count } člani, ključi pa zamenjani brez njih. Dodani bodo na seznam izobčenih, izgubili bodo vse vloge in se ne bodo mogli vrniti, dokler izobčenje ni preklicano.
   *[other] Izobčenih bo { $count } članov, ključi pa zamenjani brez njih. Dodani bodo na seznam izobčenih, izgubili bodo vse vloge in se ne bodo mogli vrniti, dokler izobčenje ni preklicano.
}

moderation-revoking = Preklicevanje povabilnih povezav …

moderation-revoked = { $count ->
    [one] Preklicana { $count } povabilna povezava
    [two] Preklicani { $count } povabilni povezavi
    [few] Preklicane { $count } povabilne povezave
   *[other] Preklicanih { $count } povabilnih povezav
}

moderation-revoked-some = Preklicano: { $count }, neuspešno: { $failed }

moderation-revoke-failed = Preklic ni uspel

moderation-banning = Izobčanje ({ $count }) …

moderation-removing-progress = Odstranjevanje { $done }/{ $total }

moderation-removing-percent = { $percent } % – pusti to okno odprto, dokler se ne konča.

moderation-rotating = Menjava ključev …

moderation-banned = Izobčeni: { $count }. Ključi so zamenjani.

moderation-removed = Odstranjeni: { $count }. Ključi so zamenjani.

moderation-removed-refused = Odstranjeni: { $count }. Ključi so zamenjani. Zavrnitve: { $refused }.

moderation-rotated = Ključi so zamenjani.

moderation-ban-failed = Izobčenje ni uspelo

moderation-ban-unrotated = Izobčenje je uspelo, ključi pa NISO bili zamenjani

moderation-ban-unrotated-text = { $count ->
    [one] { $count } račun je izobčen in ne more objavljati. Še vedno ima trenutni ključ in lahko BERE do zamenjave ključev. Dokončaj z gumbom Zamenjaj ključe.
    [two] { $count } računa sta izobčena in ne moreta objavljati. Še vedno imata trenutni ključ in lahko BERETA do zamenjave ključev. Dokončaj z gumbom Zamenjaj ključe.
    [few] { $count } računi so izobčeni in ne morejo objavljati. Še vedno imajo trenutni ključ in lahko BEREJO do zamenjave ključev. Dokončaj z gumbom Zamenjaj ključe.
   *[other] { $count } računov je izobčenih in ne more objavljati. Še vedno imajo trenutni ključ in lahko BEREJO do zamenjave ključev. Dokončaj z gumbom Zamenjaj ključe.
}

moderation-remove-failed = Odstranitve ni bilo mogoče dokončati

moderation-no-data = Ni podatkov za moderiranje.
