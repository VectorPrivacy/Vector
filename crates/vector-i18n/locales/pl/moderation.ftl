### pl: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Moderacja
moderation-unnamed = Społeczność
moderation-epoch = Epoka { $epoch }
moderation-close = Zamknij
moderation-tab-members = Członkowie
moderation-tab-policies = Zasady
moderation-search = Szukaj członków...

## Lengths of time, written short: 5s, 3m, 2h, 4d, 1.5y

moderation-ago-unknown = nieznany
moderation-ago-seconds = { $count } s
moderation-ago-minutes = { $count } min
moderation-ago-hours = { $count } godz.
moderation-ago-days = { $count } d
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } r.

## The raid warning

moderation-raid = { $count ->
    [one] Rajd: oznaczono { $count } konto.
    [few] Rajd: oznaczono { $count } konta.
    [many] Rajd: oznaczono { $count } kont.
   *[other] Rajd: oznaczono { $count } konta.
}
moderation-raid-cohort = { $count }: napisano „{ $sample }”.
moderation-raid-burst = { $count }: dołączenie w odstępie do { $span } od siebie.
moderation-raid-unticked = Zaczynają odznaczeni, więc to oni są usuwani.
moderation-publishing = Publikowanie. Zostaw to otwarte do końca.

## Counts across the top, shown in capitals

moderation-stat-members = Członkowie
moderation-stat-trusted = Zaufani
moderation-stat-staff = Obsługa
moderation-stat-flagged = Oznaczeni

## The member list

moderation-filter-all = Wszyscy
moderation-filter-removing = Usuwani
moderation-filter-staying = Zostają
moderation-kept-note = Domyślnie zostają wszyscy. Odznacz kogoś, aby odciąć go przy następnej rotacji.
moderation-no-match = Brak pasujących członków.
moderation-protected = Chroniony
moderation-badge-owner = Właściciel
moderation-badge-you = Ty
moderation-badge-staff = Obsługa
moderation-badge-regular = Stały
moderation-badge-check = Sprawdź
moderation-meta-here = tu od <b>{ $age }</b>
moderation-meta-age-unknown = wiek nieznany
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> wiad.
    [few] <b>{ $count }</b> wiad.
    [many] <b>{ $count }</b> wiad.
   *[other] <b>{ $count }</b> wiad.
}
moderation-meta-distinct = <b>{ $count }</b> różnych
moderation-meta-via = przez { $label }

## The footer

moderation-staying = zostaje: <b>{ $count }</b>
moderation-removing = usuwanych: <b>{ $count }</b>
moderation-banlist = lista banów { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Unieważnij { $count } zaproszenie
    [few] Unieważnij { $count } zaproszenia
    [many] Unieważnij { $count } zaproszeń
   *[other] Unieważnij { $count } zaproszenia
}
moderation-no-invites = Brak linków zaproszeń
moderation-remove-rotate = Usuń: { $count } i rotuj
moderation-rotate = Rotuj klucze
moderation-ban-rotate-count = Zbanuj: { $count } i rotuj
moderation-ban-rotate = Zbanuj i rotuj
moderation-banlist-full = { $room ->
    [one] Lista banów mieści { $max }; wolne jest tylko { $room } miejsce. Zamiast tego rotuj: nie ma limitu.
    [few] Lista banów mieści { $max }; wolne są tylko { $room } miejsca. Zamiast tego rotuj: nie ma limitu.
    [many] Lista banów mieści { $max }; wolnych jest tylko { $room } miejsc. Zamiast tego rotuj: nie ma limitu.
   *[other] Lista banów mieści { $max }; wolnego jest tylko { $room } miejsca. Zamiast tego rotuj: nie ma limitu.
}

## Confirming an action

moderation-revoke-title = Unieważnij wszystkie linki zaproszeń
moderation-revoke-text = { $count ->
    [one] Wycofać publiczny link zaproszenia? Nikt, kto go ma, nie będzie mógł już dołączyć. Obecni członkowie nie zostaną naruszeni.
    [few] Wycofać wszystkie { $count } publiczne linki zaproszeń? Nikt, kto ma któryś z nich, nie będzie mógł już dołączyć. Obecni członkowie nie zostaną naruszeni.
    [many] Wycofać wszystkie { $count } publicznych linków zaproszeń? Nikt, kto ma któryś z nich, nie będzie mógł już dołączyć. Obecni członkowie nie zostaną naruszeni.
   *[other] Wycofać wszystkie { $count } publicznego linku zaproszeń? Nikt, kto ma któryś z nich, nie będzie mógł już dołączyć. Obecni członkowie nie zostaną naruszeni.
}
moderation-remove-title = Usuń członków i rotuj
moderation-remove-text = { $count ->
    [one] Usunąć { $count } członka ze społeczności, a potem utworzyć nową epokę, za którą mogą podążyć tylko pozostali ({ $kept }). Zostaną usunięci z list członków wszystkich i stracą dostęp, bez bana.
    [few] Usunąć { $count } członków ze społeczności, a potem utworzyć nową epokę, za którą mogą podążyć tylko pozostali ({ $kept }). Zostaną usunięci z list członków wszystkich i stracą dostęp, bez bana.
    [many] Usunąć { $count } członków ze społeczności, a potem utworzyć nową epokę, za którą mogą podążyć tylko pozostali ({ $kept }). Zostaną usunięci z list członków wszystkich i stracą dostęp, bez bana.
   *[other] Usunąć { $count } członka ze społeczności, a potem utworzyć nową epokę, za którą mogą podążyć tylko pozostali ({ $kept }). Zostaną usunięci z list członków wszystkich i stracą dostęp, bez bana.
}
moderation-remove-slow = To publikuje jedno usunięcie na członka, więc { $count } zajmie chwilę.
moderation-rotate-title = Rotuj klucze
moderation-rotate-text = Tworzy nową epokę dla wszystkich obecnie w społeczności. Użyj, gdy link zaproszenia wyciekł, ale wszyscy członkowie są prawdziwi.
moderation-links-live = { $count ->
    [one] 1 link zaproszenia nadal działa. Każdy, kto go ma, może wrócić zaraz po tym. Najpierw go unieważnij.
    [few] { $count } linki zaproszeń nadal działają. Każdy, kto ma któryś z nich, może wrócić zaraz po tym. Najpierw je unieważnij.
    [many] { $count } linków zaproszeń nadal działa. Każdy, kto ma któryś z nich, może wrócić zaraz po tym. Najpierw je unieważnij.
   *[other] { $count } linku zaproszeń nadal działa. Każdy, kto ma któryś z nich, może wrócić zaraz po tym. Najpierw je unieważnij.
}
moderation-ban-title = Zbanuj i rotuj
moderation-ban-text = { $count ->
    [one] Zbanować { $count } członka i rotować klucze wokół niego? Trafi na listę banów, straci wszystkie role i nie będzie mógł wrócić do odbanowania.
    [few] Zbanować { $count } członków i rotować klucze wokół nich? Trafią na listę banów, stracą wszystkie role i nie będą mogli wrócić do odbanowania.
    [many] Zbanować { $count } członków i rotować klucze wokół nich? Trafią na listę banów, stracą wszystkie role i nie będą mogli wrócić do odbanowania.
   *[other] Zbanować { $count } członka i rotować klucze wokół nich? Trafią na listę banów, stracą wszystkie role i nie będą mogli wrócić do odbanowania.
}

## Progress and results

moderation-revoking = Unieważnianie linków zaproszeń…
moderation-revoked = { $count ->
    [one] Unieważniono { $count } link zaproszenia
    [few] Unieważniono { $count } linki zaproszeń
    [many] Unieważniono { $count } linków zaproszeń
   *[other] Unieważniono { $count } linku zaproszeń
}
moderation-revoked-some = Unieważniono: { $count }, niepowodzenia: { $failed }
moderation-revoke-failed = Nie udało się unieważnić
moderation-banning = Banowanie: { $count }…
moderation-removing-progress = Usuwanie { $done }/{ $total }
moderation-removing-percent = { $percent }% — zostaw to otwarte do końca.
moderation-rotating = Rotacja kluczy…
moderation-banned = Zbanowano: { $count }, klucze zrotowane.
moderation-removed = Usunięto: { $count }, klucze zrotowane.
moderation-removed-refused = Usunięto: { $count }, klucze zrotowane. Odmówiono: { $refused }.
moderation-rotated = Klucze zrotowane.
moderation-ban-failed = Nie udało się zbanować
moderation-ban-unrotated = Zbanowano, ale klucze NIE zostały zrotowane
moderation-ban-unrotated-text = { $count ->
    [one] { $count } konto jest zbanowane i nie może pisać. Nadal ma bieżący klucz i może CZYTAĆ, dopóki rotacja nie dojdzie do skutku. Dokończ przez Rotuj klucze.
    [few] { $count } konta są zbanowane i nie mogą pisać. Nadal mają bieżący klucz i mogą CZYTAĆ, dopóki rotacja nie dojdzie do skutku. Dokończ przez Rotuj klucze.
    [many] { $count } kont jest zbanowanych i nie mogą pisać. Nadal mają bieżący klucz i mogą CZYTAĆ, dopóki rotacja nie dojdzie do skutku. Dokończ przez Rotuj klucze.
   *[other] { $count } konta jest zbanowane i nie mogą pisać. Nadal mają bieżący klucz i mogą CZYTAĆ, dopóki rotacja nie dojdzie do skutku. Dokończ przez Rotuj klucze.
}
moderation-remove-failed = Nie udało się dokończyć usuwania
moderation-no-data = Brak danych moderacji.
