### pl: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = Nazwij ten link
invite-label-text = Opcjonalnie. Etykieta pozwala zobaczyć, przez który link ludzie dołączają (np. „Reddit”, „Twitter”). Zostaw puste, aby pominąć.
invite-label-create = Utwórz link
invite-label-placeholder = Etykieta (opcjonalnie)

## Progress

invite-creating = Tworzenie linku...
invite-revoking = Unieważnianie…
invite-privatizing = Ustawianie społeczności jako prywatnej
invite-privatized = Społeczność jest teraz prywatna
invite-privatize-failed = Nie udało się ustawić jako prywatnej

## Making a community public or private through its links

invite-public-title = Uczynić społeczność publiczną?
invite-public-text = Utworzenie linku zaproszenia czyni tę społeczność <b>publiczną</b>: każdy z linkiem może dołączyć. Możesz znów ustawić ją jako prywatną, unieważniając wszystkie linki.
invite-public-confirm = Uczyń publiczną
invite-private-title = Uczynić społeczność prywatną?
invite-private-text = Unieważnienie ostatniego linku zaproszenia znów czyni tę społeczność <b>prywatną</b>. Może to potrwać kilka sekund.
invite-private-confirm = Uczyń prywatną

## Inviting people directly

invite-sending = { $count ->
    [one] Zapraszanie { $count } osoby…
    [few] Zapraszanie { $count } osób…
    [many] Zapraszanie { $count } osób…
   *[other] Zapraszanie { $count } osoby…
}
invite-sent = { $count ->
    [one] Zaproszono { $count } osobę!
    [few] Zaproszono { $count } osoby!
    [many] Zaproszono { $count } osób!
   *[other] Zaproszono { $count } osoby!
}
invite-partial = Zaproszono: { $ok }, niepowodzenia: { $failed }.

## A community link's visibility tag. Shown in capitals.

invite-public = Publiczna
invite-private = Prywatna

## The invite screen

invite-public-tip = Każdy z linkiem może dołączyć
invite-private-tip = Tylko na zaproszenie — bez publicznych linków
invite-view-others = { $count ->
    [one] Zobacz { $count } inne zaproszenie
    [few] Zobacz { $count } inne zaproszenia
    [many] Zobacz { $count } innych zaproszeń
   *[other] Zobacz { $count } innego zaproszenia
}
invite-member-links = { $count ->
    [one] { $name }: { $count } aktywny link zaproszenia
    [few] { $name }: { $count } aktywne linki zaproszeń
    [many] { $name }: { $count } aktywnych linków zaproszeń
   *[other] { $name }: { $count } aktywnego linku zaproszeń
}
invite-none-yet = Brak aktywnych linków. Utwórz jeden, aby zacząć zapraszać.
invite-none-own = Nie masz jeszcze własnych linków. Utwórz jeden, aby zacząć zapraszać.
invite-links-title = Linki zaproszeń
invite-links-text = Każdy z linkiem może dołączyć. Unieważnij wszystkie linki, aby znów być prywatnym.
invite-link-unlabelled = Zaproszenie · { $tail }
invite-link-joins = { $count ->
    [one] { $count } członek dołączył przez ten link
    [few] { $count } członków dołączyło przez ten link
    [many] { $count } członków dołączyło przez ten link
   *[other] { $count } członka dołączyło przez ten link
}
invite-copy-link = Kopiuj link
invite-revoke-link = Unieważnij link
invite-creating-short = Tworzenie…
invite-create-link = Utwórz link zaproszenia
invite-title = Zaproś do { $name }
invite-lead = Przyprowadź ludzi do swojej społeczności.
invite-direct-title = Zaproszenia bezpośrednie
invite-direct-text = Wybierz kontakty do zaproszenia lub wklej npub, aby dodać kogoś nowego.
invite-send = Zaproś: { $count }
invite-done = Gotowe
