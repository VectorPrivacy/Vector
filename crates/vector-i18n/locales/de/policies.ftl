### de: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = Locker
    .desc = Zwei Treffer in einer Nachricht, bevor etwas passiert, mit geringerer Sicherheit.
policies-balanced = Ausgewogen
    .desc = Ein Treffer genügt, mit der eigenen Sicherheit der Vorlage.
policies-strict = Streng
    .desc = Ein Treffer genügt, mit höherer Sicherheit.
policies-sensitivity = Empfindlichkeit
policies-sensitivity-intro = Die Empfindlichkeit legt fest, wie leicht eine Regel auslöst und wie sicher das Ergebnis ist.
policies-sensitivity-relaxed = Locker: zwei Treffer in einer Nachricht, mit geringerer Sicherheit.
policies-sensitivity-balanced = Ausgewogen: ein Treffer, mit der eigenen Sicherheit der Vorlage.
policies-sensitivity-strict = Streng: ein Treffer, mit höherer Sicherheit.

## Why a policy can't be previewed yet

policies-not-ready = Diese Richtlinie ist noch nicht bereit.
policies-no-rules = Füge vor der Vorschau mindestens eine Regel hinzu.
policies-no-domains = Eine deiner Regeln enthält keine Domains.
policies-no-words = Eine deiner Regeln enthält keine Wörter.
policies-invalid = Diese Richtlinie ist ungültig.
policies-save-failed = Die Richtlinie konnte nicht gespeichert werden

## The policy list

policies-builtin = Vectors Standardregeln
policies-builtin-running = Überwacht Raid-Wellen · aktiv
policies-builtin-replaced = Durch deine eigene Version unten ersetzt.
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
policies-after-another = erst, nachdem eine andere Regel auslöst
policies-no-channels = Diese Community hat keine Kanäle.
policies-loading-channels = Kanäle werden geladen …
policies-words-placeholder = ein Wort pro Zeile
policies-spoiler-placeholder = Spoiler-Filter

## The preview

policies-preview-failed = Nicht bereit: { $reason }
policies-preview-head = In den letzten 7 Tagen hätte das { $count ->
    [one] <b>{ $count }</b> Mitglied
   *[other] <b>{ $count }</b> Mitglieder
} markiert und { $cited ->
    [one] <b>{ $cited }</b> Nachricht
   *[other] <b>{ $cited }</b> Nachrichten
} angeführt.
policies-preview-nothing = { $count ->
    [one] Mit { $count } Nachricht abgeglichen, und nichts hat diese Regel ausgelöst. Meist eine gute Nachricht, aber die Vorschau kann dir so nicht sagen, ob die Regel funktioniert. Probiere ein Wort, von dem du weißt, dass es jemand benutzt hat.
   *[other] Mit { $count } Nachrichten abgeglichen, und nichts hat diese Regel ausgelöst. Meist eine gute Nachricht, aber die Vorschau kann dir so nicht sagen, ob die Regel funktioniert. Probiere ein Wort, von dem du weißt, dass es jemand benutzt hat.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } Nachr.)
   *[other] { $name } ({ $count } Nachr.)
}
policies-shielded = { $count ->
    [one] { $count } vertrauenswürdiges Mitglied hat diese Regel ebenfalls ausgelöst und wurde nur wegen seines Ansehens verschont: { $names }. Wenn diese Regel für Raider gedacht ist, erfasst sie normale Unterhaltungen.
   *[other] { $count } vertrauenswürdige Mitglieder haben diese Regel ebenfalls ausgelöst und wurden nur wegen ihres Ansehens verschont: { $names }. Wenn diese Regel für Raider gedacht ist, erfasst sie normale Unterhaltungen.
}
policies-unchecked = Hier nicht geprüft: { $rules }
policies-suspected = { $score } · vermutet
policies-provable = { $score } · nachweisbar
policies-checking = Echter Verlauf wird geprüft …
policies-preview = Vorschau mit echtem Verlauf
policies-enable = Diese Richtlinie aktivieren
policies-preview-first = Vor dem Aktivieren Vorschau ansehen
