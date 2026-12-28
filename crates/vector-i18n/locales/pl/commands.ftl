### pl: machine-drafted, awaiting review by native speakers.

command-text-arg = Wiadomość do pokolorowania
command-message-arg = Co napisać przed nią
command-rainbow = Wyślij wiadomość w tęczowych kolorach
command-gradient = Płynnie zmień kolor wiadomości z jednego na drugi
command-gradient-from = Kolor początkowy: nazwa lub #hex
command-gradient-to = Kolor końcowy: nazwa lub #hex
command-colour = Wyślij wiadomość w jednym kolorze
command-colour-arg = Kolor: nazwa lub #hex
command-time = Czas, który każdy widzi w swojej strefie
command-time-arg = Np. „friday 8pm” lub „in 2 hours”
command-face = Dodaj { $face } do wiadomości
command-coinflip = Rzuć monetą: orzeł lub reszka
command-coinflip-heads = 🪙 Rzut monetą: **Orzeł**
command-coinflip-tails = 🪙 Rzut monetą: **Reszka**
command-translate = Przetłumacz wiadomość, a potem popraw ją przed wysłaniem
command-translate-language = Język lub jego kod, np. „ja” albo „German”
command-translate-text = Co przetłumaczyć
command-translate-unknown = /translate: „{ $language }” to nie jest język, na który Vector umie tłumaczyć

command-arg-too-long = „{ $name }” jest za długie (maks. 1024 znaki)
command-arg-whole-number = „{ $name }” musi być liczbą całkowitą
command-arg-number = „{ $name }” musi być liczbą
command-arg-bool = „{ $name }” musi mieć wartość true lub false
command-arg-user = „{ $name }” musi być użytkownikiem (npub)
command-arg-choice = „{ $name }” musi być jednym z: { $choices }
command-arg-colour = „{ $name }” musi być nazwą koloru lub #hex
command-arg-missing = Brak wymaganego argumentu „{ $name }”
command-unclosed-quote = Niezamknięty cudzysłów w /{ $command }
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Wczytywanie { $count } bota…
    [few] Wczytywanie { $count } botów…
    [many] Wczytywanie { $count } botów…
   *[other] Wczytywanie { $count } bota…
}
command-finding-bots = Szukanie botów…
command-recent = Ostatnio używane
command-checking-updates = Sprawdzanie aktualizacji
command-using = Używasz <b>{ $command }</b> z <bot>{ $bot }</bot>
