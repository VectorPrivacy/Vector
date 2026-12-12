### pl: machine-drafted, awaiting review by native speakers.

## Sensitivity, how much it takes to trip a rule

policies-relaxed = Łagodna
    .desc = Dwa trafienia w jednej wiadomości, zanim cokolwiek zgłosi, z niższą pewnością.
policies-balanced = Zrównoważona
    .desc = Wystarczy jedno trafienie, z własną pewnością tego szablonu.
policies-strict = Ścisła
    .desc = Wystarczy jedno trafienie, z wyższą pewnością.
policies-sensitivity = Czułość
policies-sensitivity-intro = Czułość określa, ile trzeba, aby uruchomić regułę, i jak pewny jest wynik.
policies-sensitivity-relaxed = Łagodna: dwa trafienia w jednej wiadomości, z niższą pewnością.
policies-sensitivity-balanced = Zrównoważona: jedno trafienie, z własną pewnością szablonu.
policies-sensitivity-strict = Ścisła: jedno trafienie, z wyższą pewnością.

## Why a policy can't be previewed yet

policies-not-ready = Ta zasada nie jest jeszcze gotowa.
policies-no-rules = Dodaj co najmniej jedną regułę przed podglądem.
policies-no-domains = Jedna z twoich reguł nie ma domen.
policies-no-words = Jedna z twoich reguł nie ma słów.
policies-invalid = Ta zasada jest nieprawidłowa.
policies-save-failed = Nie udało się zapisać zasady

## The policy list

policies-builtin = Domyślne Vectora
policies-builtin-running = Wypatruje fal rajdów · działa
policies-builtin-replaced = Zastąpione twoją własną wersją poniżej.
policies-inspect = Zobacz reguły
policies-active = { $count ->
    [one] { $count } reguła · aktywna
    [few] { $count } reguły · aktywne
    [many] { $count } reguł · aktywne
   *[other] { $count } reguły · aktywne
}
policies-paused = { $count ->
    [one] { $count } reguła · wstrzymana
    [few] { $count } reguły · wstrzymane
    [many] { $count } reguł · wstrzymane
   *[other] { $count } reguły · wstrzymane
}
policies-not-running = Nie działa: { $reason }
policies-not-running-invalid = Nie działa: nieprawidłowa

## Templates and the editor

policies-templates = Zacznij od szablonu
policies-catches = Wykrywa: { $example }
policies-after-another = tylko po uruchomieniu innej reguły
policies-no-channels = Ta społeczność nie ma kanałów.
policies-loading-channels = Wczytywanie kanałów…
policies-words-placeholder = jedno słowo na wiersz
policies-spoiler-placeholder = Filtr spoilerów

## The preview

policies-preview-failed = Niegotowe: { $reason }
policies-preview-head = W ciągu ostatnich 7 dni oznaczyłoby to: { $count ->
    [one] <b>{ $count }</b> członka
    [few] <b>{ $count }</b> członków
    [many] <b>{ $count }</b> członków
   *[other] <b>{ $count }</b> członka
} i zacytowało { $cited ->
    [one] <b>{ $cited }</b> wiadomość
    [few] <b>{ $cited }</b> wiadomości
    [many] <b>{ $cited }</b> wiadomości
   *[other] <b>{ $cited }</b> wiadomości
}.
policies-preview-nothing = { $count ->
    [one] Sprawdzono { $count } wiadomość i nic nie uruchomiło tej reguły. Zwykle to dobra wiadomość, ale znaczy też, że podgląd nie powie, czy reguła działa. Spróbuj słowa, o którym wiesz, że ktoś go użył.
    [few] Sprawdzono { $count } wiadomości i nic nie uruchomiło tej reguły. Zwykle to dobra wiadomość, ale znaczy też, że podgląd nie powie, czy reguła działa. Spróbuj słowa, o którym wiesz, że ktoś go użył.
    [many] Sprawdzono { $count } wiadomości i nic nie uruchomiło tej reguły. Zwykle to dobra wiadomość, ale znaczy też, że podgląd nie powie, czy reguła działa. Spróbuj słowa, o którym wiesz, że ktoś go użył.
   *[other] Sprawdzono { $count } wiadomości i nic nie uruchomiło tej reguły. Zwykle to dobra wiadomość, ale znaczy też, że podgląd nie powie, czy reguła działa. Spróbuj słowa, o którym wiesz, że ktoś go użył.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } wiad.)
    [few] { $name } ({ $count } wiad.)
    [many] { $name } ({ $count } wiad.)
   *[other] { $name } ({ $count } wiad.)
}
policies-shielded = { $count ->
    [one] { $count } zaufany członek też pasował do tej reguły i oszczędziła go tylko jego pozycja: { $names }. Jeśli ta reguła ma dotyczyć rajdujących, łapie zwykłą rozmowę.
    [few] { $count } zaufani członkowie też pasowali do tej reguły i oszczędziła ich tylko pozycja: { $names }. Jeśli ta reguła ma dotyczyć rajdujących, łapie zwykłą rozmowę.
    [many] { $count } zaufanych członków też pasowało do tej reguły i oszczędziła ich tylko pozycja: { $names }. Jeśli ta reguła ma dotyczyć rajdujących, łapie zwykłą rozmowę.
   *[other] { $count } zaufanego członka też pasowało do tej reguły i oszczędziła ich tylko pozycja: { $names }. Jeśli ta reguła ma dotyczyć rajdujących, łapie zwykłą rozmowę.
}
policies-unchecked = Nie sprawdzono tutaj: { $rules }
policies-suspected = { $score } · podejrzane
policies-provable = { $score } · udowodnione
policies-checking = Sprawdzanie prawdziwej historii…
policies-preview = Podgląd na prawdziwej historii
policies-enable = Włącz tę zasadę
policies-preview-first = Podejrzyj przed włączeniem
