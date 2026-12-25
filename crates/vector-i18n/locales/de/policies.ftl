### de: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = Locker
    .desc = Schlägt erst bei zwei Treffern in einer Nachricht an, mit geringerer Sicherheit.
policies-balanced = Ausgewogen
    .desc = Ein Treffer reicht, mit der Sicherheit, die in der Vorlage steht.
policies-strict = Streng
    .desc = Ein Treffer reicht, mit höherer Sicherheit.
policies-sensitivity = Empfindlichkeit
policies-sensitivity-intro = Die Empfindlichkeit bestimmt, wie leicht eine Regel anschlägt und wie sicher das Ergebnis ist.
policies-sensitivity-relaxed = Locker: zwei Treffer in einer Nachricht, mit geringerer Sicherheit.
policies-sensitivity-balanced = Ausgewogen: ein Treffer, mit der Sicherheit aus der Vorlage.
policies-sensitivity-strict = Streng: ein Treffer, mit höherer Sicherheit.

## Why a policy can't be previewed yet

policies-not-ready = Diese Richtlinie ist noch nicht bereit.
policies-no-rules = Füge erst mindestens eine Regel hinzu, dann gibt es eine Vorschau.
policies-no-domains = Eine deiner Regeln enthält keine Domains.
policies-no-words = Eine deiner Regeln enthält keine Wörter.
policies-invalid = Diese Richtlinie ist ungültig.
policies-save-failed = Die Richtlinie konnte nicht gespeichert werden

## The policy list

policies-builtin = Standardregeln von Vector
policies-builtin-running = Achtet auf Raid-Wellen · aktiv
policies-builtin-replaced = Ersetzt durch deine eigene Version weiter unten.
policies-inspect = Regeln ansehen
policies-active = { $count ->
    [one] { $count } Regel · aktiv
   *[other] { $count } Regeln · aktiv
}
policies-paused = { $count ->
    [one] { $count } Regel · pausiert
   *[other] { $count } Regeln · pausiert
}
policies-not-running = Läuft nicht: { $reason }
policies-not-running-invalid = Läuft nicht: ungültig

## Templates and the editor

policies-templates = Mit einer Vorlage beginnen
policies-catches = Erkennt: { $example }
policies-after-another = nur, wenn vorher eine andere Regel anschlägt
policies-no-channels = Diese Community hat keine Kanäle.
policies-loading-channels = Kanäle werden geladen…
policies-words-placeholder = ein Wort pro Zeile
policies-spoiler-placeholder = Spoiler-Filter

## The preview

policies-preview-failed = Nicht bereit: { $reason }
policies-preview-head = In den letzten 7 Tagen wären { $count ->
    [one] <b>{ $count }</b> Mitglied
   *[other] <b>{ $count }</b> Mitglieder
} aufgefallen, mit { $cited ->
    [one] <b>{ $cited }</b> Nachricht
   *[other] <b>{ $cited }</b> Nachrichten
} als Beleg.
policies-preview-nothing = { $count ->
    [one] { $count } Nachricht geprüft, und diese Regel hat nicht angeschlagen. Meistens ist das gut, aber die Vorschau kann dir dann auch nicht zeigen, ob die Regel funktioniert. Probiere ein Wort, das hier bestimmt schon mal gefallen ist.
   *[other] { $count } Nachrichten geprüft, und diese Regel hat nie angeschlagen. Meistens ist das gut, aber die Vorschau kann dir dann auch nicht zeigen, ob die Regel funktioniert. Probiere ein Wort, das hier bestimmt schon mal gefallen ist.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } Nachr.)
   *[other] { $name } ({ $count } Nachr.)
}
policies-shielded = { $count ->
    [one] Die Regel hat auch bei { $count } vertrauenswürdigen Mitglied angeschlagen, das nur wegen seines Status verschont blieb: { $names }. Wenn sie Raids stoppen soll, trifft sie gerade ganz normale Unterhaltungen.
   *[other] Die Regel hat auch bei { $count } vertrauenswürdigen Mitgliedern angeschlagen, die nur wegen ihres Status verschont blieben: { $names }. Wenn sie Raids stoppen soll, trifft sie gerade ganz normale Unterhaltungen.
}
policies-unchecked = Hier nicht geprüft: { $rules }
policies-suspected = { $score } · Verdacht
policies-provable = { $score } · eindeutig
policies-checking = Echter Verlauf wird geprüft…
policies-preview = Vorschau mit echtem Verlauf
policies-enable = Diese Richtlinie aktivieren
policies-preview-first = Erst Vorschau, dann aktivieren
