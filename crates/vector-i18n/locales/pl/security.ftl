### pl: machine-drafted, awaiting review by native speakers.

security-pin = PIN
security-password = Hasło
security-pin-desc = Kod z 6 cyfr. Szybki i wygodny.
security-password-desc = Hasło tekstowe. Bezpieczniejsze, ale wolniejsze do wpisania.
security-continue = Kontynuuj

security-checking-pin = Sprawdzanie PIN-u…
security-checking-password = Sprawdzanie hasła…
security-incorrect-pin = Nieprawidłowy PIN, spróbuj ponownie.
security-incorrect-password = Nieprawidłowe hasło, spróbuj ponownie.
security-locked-minutes = Zbyt wiele błędnych prób. Spróbuj ponownie za { $count } min.
security-locked-seconds = Zbyt wiele błędnych prób. Spróbuj ponownie za { $count } s.
security-verify-failed = Nie udało się zweryfikować

security-pin-rules = Wpisz 6-cyfrowy PIN.
security-password-rules = Wpisz hasło (co najmniej 4 znaki).
security-password-short = Za krótkie. Użyj co najmniej 4 znaków.
security-create-pin = Utwórz PIN
security-create-password = Utwórz hasło
security-confirm-pin = Potwierdź PIN
security-confirm-password = Potwierdź hasło
security-reenter-pin = Wpisz PIN ponownie.
security-reenter-password = Wpisz hasło ponownie.
security-mismatch-pin = PIN-y się nie zgadzają. Spróbuj ponownie.
security-mismatch-password = Hasła się nie zgadzają. Spróbuj ponownie.

security-enable-title = Skonfiguruj szyfrowanie
security-enable-text = Wybierz, jak chronić dane lokalne. Jeśli zapomnisz, nie ma odzyskiwania!
security-enabling = Włączanie szyfrowania
security-enabled = Szyfrowanie włączone
security-enable-failed = Szyfrowanie nie powiodło się
security-enable-failed-text = Nie udało się włączyć szyfrowania: { $error }

security-disable-title = Wyłączyć szyfrowanie?
security-disable-text = Spowoduje to odszyfrowanie wszystkich danych lokalnych i usunięcie ochrony PIN-em.<br><br><b>Twoje wiadomości i klucze będą przechowywane jawnym tekstem.</b><br><br>Przydaje się to do szybszego startu aplikacji na urządzeniach osobistych, ale obniża bezpieczeństwo, gdy urządzenie zostanie zgubione lub skradzione.
security-disable-enter-pin = Wpisz PIN
security-disable-enter-password = Wpisz hasło
security-disable-lead-pin = Wpisz PIN, aby wyłączyć szyfrowanie lokalne.
security-disable-lead-password = Wpisz hasło, aby wyłączyć szyfrowanie lokalne.
security-disabling = Wyłączanie szyfrowania
security-disabled = Szyfrowanie wyłączone
security-disable-failed = Odszyfrowanie nie powiodło się
security-disable-failed-text = Nie udało się wyłączyć szyfrowania: { $error }

security-current-pin = Wpisz obecny PIN
security-current-password = Wpisz obecne hasło
security-current-lead-pin = Wpisz obecny PIN, aby kontynuować.
security-current-lead-password = Wpisz obecne hasło, aby kontynuować.
security-change-pin = Zmień PIN
security-change-password = Zmień hasło
security-change-text = Wybierz nowy typ zabezpieczenia i dane uwierzytelniające.
security-changing = Zmiana danych uwierzytelniających
security-changed = Metoda odblokowania zaktualizowana
security-change-failed = Zmiana nie powiodła się
security-change-failed-text = Nie udało się zmienić danych uwierzytelniających: { $error }

security-preparing = Przygotowywanie...
security-phase-decrypting = Odszyfrowywanie wiadomości... { $done } / { $total }
security-phase-encrypting = Szyfrowanie wiadomości... { $done } / { $total }
security-phase-rekeying = Ponowne szyfrowanie wiadomości... { $done } / { $total }
security-phase-finalizing = Kończenie...
security-dont-close = Nie zamykaj aplikacji w trakcie tego procesu

security-keys-ask = Pokazać klucze prywatne?
security-keys-title = Twoje klucze
security-keys-enter = Pokaż klucze prywatne
security-keys-lead-pin = Wpisz PIN, aby pokazać klucze.
security-keys-lead-password = Wpisz hasło, aby pokazać klucze.
security-keys-transfer = Zaloguj się na innym urządzeniu
security-keys-transfer-hint = Aby używać Vectora na innym urządzeniu, użyj zamiast tego <b>{ $button }</b>. To szybsze, a twoje klucze nigdy nie opuszczają tego urządzenia w postaci, którą ktoś mógłby odczytać.
security-keys-warning = Pokazuj klucze tylko po to, by zrobić ich kopię offline lub użyć ich w innej aplikacji Nostr. Każdy, kto je zobaczy, może czytać twoje wiadomości i działać jako ty.
security-keys-proceed = Pokaż klucze mimo to
security-keys-lead = Twoje klucze to twoje konto. Każdy, kto je ma, może czytać twoje wiadomości i pisać jako ty. <b>Zapisz je offline i nigdy nie udostępniaj.</b>
security-keys-seed = Fraza odzyskiwania
security-keys-nsec = Klucz prywatny
security-keys-copy = Kopiuj
security-keys-reveal = Dotknij, aby pokazać
security-keys-done = Gotowe
security-keys-moving = Przenosisz się na inne urządzenie? Zaloguj się tam kodem
security-export-failed = Eksport nie powiódł się

security-migration-running = Migracja jest już w toku
security-wait-for-change = Poczekaj, aż zmiana szyfrowania się zakończy
security-not-enabled = Szyfrowanie lokalne nie jest włączone
security-already-enabled = Szyfrowanie jest już włączone
security-account-changed = Konto się zmieniło, nic nie zmodyfikowano
security-export-external = To konto z zewnętrzną aplikacją podpisującą. Klucz tożsamości jest w twojej aplikacji podpisującej, nigdy na tym urządzeniu, więc nie ma tu czego eksportować.
security-export-account-changed = Konto się zmieniło, więc nic nie wyeksportowano

security-rekey-starting = Uruchamianie...
security-rekey-keep-open = Nie zamykaj aplikacji w trakcie tego procesu

security-biometric-offer-title = Chronić biometrią?
security-biometric-offer-text = Odblokowuj Vector odciskiem palca, twarzą lub PIN-em urządzenia. Bez osobnego PIN-u Vectora do zapamiętania.<br><br>Wybierz Anuluj, aby zamiast tego ustawić PIN lub hasło.
security-use-biometrics = Użyj biometrii
security-biometric-warning-title = Zanim przejdziesz dalej
security-biometric-warning-text = Vector będzie chroniony blokadą ekranu urządzenia: odciskiem palca, twarzą lub PIN-em urządzenia.<br><br><b>Nie usuwaj blokady ekranu telefonu bez wcześniejszego wyłączenia szyfrowania lokalnego w Vectorze</b>, bo to urządzenie straci dostęp do zaszyfrowanych danych i trzeba będzie zalogować się kluczami ponownie.<br><br>Zmiana PIN-u lub dodanie odcisków palców jest zawsze bezpieczne.
security-biometric-rejected = Sprzęt biometryczny odrzucił klucz, spróbuj ponownie
security-biometric-failed = Nie udało się włączyć biometrii
security-switch-credential-title = Przełącz na PIN lub hasło
security-switch-credential-text = Wybierz dane, które od teraz odblokują Vector. Jeśli zapomnisz, nie ma odzyskiwania!
security-switch-biometric-lead-pin = Wpisz obecny PIN, aby przełączyć na odblokowanie biometrią.
security-switch-biometric-lead-password = Wpisz obecne hasło, aby przełączyć na odblokowanie biometrią.
security-now-biometric = Odblokowywanie teraz biometrią
security-switch-failed = Nie udało się przełączyć
