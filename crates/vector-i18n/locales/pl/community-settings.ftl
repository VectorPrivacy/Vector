### pl: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Przegląd
community-settings-page-relays = Przekaźniki
community-settings-page-roles = Role
community-settings-page-bans = Bany
community-settings-page-audit = Dziennik audytu

## Sections inside the pages. Each section's .keys are the words a search finds it by, separated by spaces.

community-settings-section-identity = Ikona i nazwa
    .keys = ikona awatar logo zdjęcie obraz nazwa tytuł zmiana nazwy icon avatar logo picture image name title rename
community-settings-section-banner = Baner
    .keys = baner okładka nagłówek grafika tło zdjęcie obraz banner cover header art background picture image
community-settings-section-description = Opis
    .keys = opis o nas bio podsumowanie description about summary
community-settings-section-system-messages = Wiadomości systemowe
    .keys = wiadomości systemowe dołączenie wyjście dołączył wyszedł powitanie kanał system messages join leave joined left welcome channel
community-settings-section-landing-channel = Kanał startowy
    .keys = kanał startowy pierwszy start nowi członkowie zasady powitanie weryfikacja captcha wdrożenie landing channel first start new members rules welcome verify onboarding
community-settings-section-relay-list = Przekaźniki hostujące
    .keys = przekaźniki serwery hosting sieć nostr relays servers hosting network
community-settings-section-voice-relays = Przekaźniki głosowe
    .keys = przekaźniki głosowe iroh połączenia dźwięk voice relays calls audio
community-settings-section-ban-list = Zbanowani członkowie
    .keys = bany zbanowani odbanuj zablokowani usunięci lista banów bans banned unban blocked removed
community-settings-section-audit-list = Dziennik audytu
    .keys = audyt dziennik historia zmiany działania kto kiedy zapis audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = To nie jest adres przekaźnika.
community-settings-relay-scheme = Użyj wss:// lub ws:// dla adresu .onion albo .i2p.
community-settings-relay-listed = Ten przekaźnik jest już na liście.
community-settings-voice-relay-scheme = Przekaźnik głosowy to adres https://.
community-settings-voice-relays-max = { $count ->
    [one] Maksymalnie { $count } przekaźnik głosowy.
    [few] Maksymalnie { $count } przekaźniki głosowe.
    [many] Maksymalnie { $count } przekaźników głosowych.
   *[other] Maksymalnie { $count } przekaźnika głosowego.
}

## Overview

community-settings-new = Nowe
community-settings-add-banner = Dodaj baner
community-settings-no-banner = Brak banera
community-settings-change-icon = Zmień ikonę
community-settings-change-banner = Zmień baner
community-settings-remove = Usuń
community-settings-remove-banner = Usuń baner
community-settings-name = Nazwa społeczności
community-settings-icon-hint = Ikona pokazuje się na pasku i obok każdego zaproszenia. Najlepiej przycinają się kwadratowe obrazy.
community-settings-description-hint = O czym jest ta społeczność
community-settings-system-messages = Wiadomości o dołączeniu i wyjściu
community-settings-system-messages-hint = Na kanale prywatnym widzą je tylko członkowie, którzy mogą go czytać.
community-settings-landing = Gdzie zaczynają nowi członkowie
community-settings-landing-hint = Otwiera się jako pierwszy po dołączeniu, dopóki nie wybiorą innego kanału.
community-settings-landing-first = Pierwszy kanał, który mogą czytać
community-settings-system-messages-off = Wyłączone

## Relays

community-settings-auth-tip = Co oznacza AUTH
community-settings-add = Dodaj
community-settings-no-relays = Brak zapisanych przekaźników dla tej społeczności.
community-settings-iroh-relays = Używa publicznych przekaźników iroh, prowadzonych przez n0.
community-settings-learn-more = Dowiedz się więcej
community-settings-relays-lede = Każda wiadomość, kanał i lista członków tej społeczności znajduje się na tych przekaźnikach, szyfrowana end-to-end.
community-settings-relays-hint = Nowy przekaźnik jest sprawdzany i dostaje całą historię społeczności, zanim ktokolwiek się na niego przeniesie, a stare przekaźniki informują członków, dokąd wszyscy poszli.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Kanały głosowe łączą się przez te przekaźniki, szyfrowane end-to-end. Każdy przekaźnik widzi, skąd łączą się rozmówcy.

## Bans

community-settings-no-matches = Brak wyników.
community-settings-no-bans = Nikt nie jest zbanowany w tej społeczności.
community-settings-select-all = Zaznacz wszystkich ({ $count })
community-settings-deselect-all = Odznacz wszystkich ({ $count })
community-settings-select-matches = Zaznacz wyniki ({ $count })
community-settings-deselect-matches = Odznacz wyniki ({ $count })
community-settings-bans-lede = Zbanowany członek jest wyciszony w całej tej społeczności i nie może wrócić, dopóki nie zostanie odbanowany.
community-settings-bans-count = { $count } z { $max }
community-settings-unban-all = Odbanuj wszystkich
community-settings-unban = Odbanuj: { $count }
community-settings-unbanning = Odbanowywanie: { $count }...
community-settings-selected = { $count ->
    [one] Zaznaczono { $count } członka
    [few] Zaznaczono { $count } członków
    [many] Zaznaczono { $count } członków
   *[other] Zaznaczono { $count } członka
}
community-settings-clear = Wyczyść

## Audit Log

community-settings-audit-reading = Odczytywanie historii tej społeczności…
community-settings-audit-empty = Nic się tu jeszcze nie wydarzyło.
community-settings-show-more = Pokaż więcej
community-settings-audit-compacted = Część historii sprzed rotacji kluczy, której to urządzenie nie przeżyło, nie może zostać odczytana.
community-settings-sync-report = Raport synchronizacji
community-settings-refresh = Odśwież
community-settings-audit-lede = Każda zmiana w tej społeczności, podpisana przez osobę, która jej dokonała.

## The save bar

community-settings-saving-progress = Zapisywanie { $percent }%
community-settings-saving = Zapisywanie...
community-settings-save-before-closing = Zapisz lub zresetuj zmiany przed zamknięciem
community-settings-unsaved = Masz niezapisane zmiany
community-settings-reset = Resetuj
community-settings-save = Zapisz zmiany

community-settings-unnamed = Społeczność

## Sync Report, an Advanced-mode diagnostic. Its findings stay in English, as in the copied report.

community-settings-report-reading = Odczytywanie płaszczyzny kontrolnej…
community-settings-report-flagged = Warto sprawdzić
community-settings-report-full = Pełny raport
community-settings-report-lede = Jak to urządzenie odczytuje społeczność. Tylko wersje i krótkie ID, bezpieczne do udostępnienia.
community-settings-report-close = Zamknij
community-settings-report-copy = Kopiuj raport

## Leaving or deleting a community

community-settings-not-deleted = Nie usunięto
community-settings-not-deleted-text = Nazwa się nie zgadzała, więc nic nie zmieniono.
community-settings-delete-failed = Nie udało się usunąć
community-settings-leave-failed = Nie udało się opuścić

## Relays

community-settings-auth-title = Ten przekaźnik używa AUTH
community-settings-auth-text = Przekaźniki AUTH proszą każdą aplikację o zalogowanie kluczem Nostr. Vector loguje się jako ty, więc przekaźnik może powiązać twój npub z tą społecznością przy każdym połączeniu. Bez AUTH przekaźnik widzi tę społeczność tylko przez anonimowe klucze Concord.

    Aby uzyskać szybsze połączenia i większą prywatność, używaj przekaźników bez AUTH.
community-settings-relays-max = Maksymalnie { $max } przekaźników.
community-settings-relays-checking = Sprawdzanie nowych przekaźników
community-settings-relay-refused = Ten przekaźnik nie może hostować społeczności
community-settings-relay-cant-hold = { $relay } nie może pomieścić tej społeczności.
community-settings-move-title = Zanim społeczność się przeniesie
community-settings-move-text = { $cautions }<br><br>Przenieść mimo to?
community-settings-move-anyway = Przenieś mimo to
community-settings-moving = Przenoszenie na nowe przekaźniki
community-settings-moved = Wszyscy podążą za społecznością na nowe przekaźniki
community-settings-moved-gaps = Przeniesiono, z kilkoma lukami
community-settings-unban-failed = Odbanowanie się nie udało
community-settings-report-copied = Skopiowano raport synchronizacji
community-settings-report-unread = Nie udało się odczytać raportu.
community-settings-audit-unread = Nie udało się odczytać dziennika audytu.

## What could go wrong moving to these relays. $relays is a list of relay addresses and
## $count how many there are.

community-settings-caution-throttled = { $relays } spowolniły krótką serię zdarzeń testowych. Społeczność na przekaźniku z limitem szybkości może gubić wpisy i tracić synchronizację, gdy jest ruch.
community-settings-caution-tor = { $count ->
    [one] { $relays } jest dostępny tylko przez Tor. Członkowie używający Vectora przez Standard lub I2P nie dotrą do niego.
    [few] { $relays } są dostępne tylko przez Tor. Członkowie używający Vectora przez Standard lub I2P nie dotrą do nich.
    [many] { $relays } są dostępne tylko przez Tor. Członkowie używający Vectora przez Standard lub I2P nie dotrą do nich.
   *[other] { $relays } są dostępne tylko przez Tor. Członkowie używający Vectora przez Standard lub I2P nie dotrą do nich.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } jest dostępny tylko przez Tor. Członkowie używający Vectora przez Standard lub I2P nie dotrą do niego, a bez innego przekaźnika straciliby tę społeczność.
    [few] { $relays } są dostępne tylko przez Tor. Członkowie używający Vectora przez Standard lub I2P nie dotrą do nich, a bez innego przekaźnika straciliby tę społeczność.
    [many] { $relays } są dostępne tylko przez Tor. Członkowie używający Vectora przez Standard lub I2P nie dotrą do nich, a bez innego przekaźnika straciliby tę społeczność.
   *[other] { $relays } są dostępne tylko przez Tor. Członkowie używający Vectora przez Standard lub I2P nie dotrą do nich, a bez innego przekaźnika straciliby tę społeczność.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } jest dostępny tylko przez I2P. Członkowie używający Vectora przez Standard lub Tor nie dotrą do niego.
    [few] { $relays } są dostępne tylko przez I2P. Członkowie używający Vectora przez Standard lub Tor nie dotrą do nich.
    [many] { $relays } są dostępne tylko przez I2P. Członkowie używający Vectora przez Standard lub Tor nie dotrą do nich.
   *[other] { $relays } są dostępne tylko przez I2P. Członkowie używający Vectora przez Standard lub Tor nie dotrą do nich.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } jest dostępny tylko przez I2P. Członkowie używający Vectora przez Standard lub Tor nie dotrą do niego, a bez innego przekaźnika straciliby tę społeczność.
    [few] { $relays } są dostępne tylko przez I2P. Członkowie używający Vectora przez Standard lub Tor nie dotrą do nich, a bez innego przekaźnika straciliby tę społeczność.
    [many] { $relays } są dostępne tylko przez I2P. Członkowie używający Vectora przez Standard lub Tor nie dotrą do nich, a bez innego przekaźnika straciliby tę społeczność.
   *[other] { $relays } są dostępne tylko przez I2P. Członkowie używający Vectora przez Standard lub Tor nie dotrą do nich, a bez innego przekaźnika straciliby tę społeczność.
}

## Changing a community's icon or banner

community-art-upload-stopped = Przesyłanie zatrzymane
community-art-icon-failed = Nie udało się zaktualizować ikony
community-art-pick-icon = Wybierz ikonę społeczności
community-art-pick-image = Wybierz obraz
community-art-unreadable = Nie udało się odczytać tego obrazu
