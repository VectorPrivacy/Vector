### de: machine-drafted, awaiting review by native speakers.

command-text-arg = Die Nachricht, die eingefärbt werden soll
command-message-arg = Was davor stehen soll
command-rainbow = Sende deine Nachricht in Regenbogenfarben
command-gradient = Lass deine Nachricht von einer Farbe in eine andere verlaufen
command-gradient-from = Die Startfarbe: ein Name oder #hex
command-gradient-to = Die Zielfarbe: ein Name oder #hex
command-colour = Sende deine Nachricht in einer Farbe
command-colour-arg = Die Farbe: ein Name oder #hex
command-time = Eine Uhrzeit, die alle in ihrer eigenen Zeitzone sehen
command-time-arg = Zum Beispiel „friday 8pm“ oder „in 2 hours“
command-face = Füge { $face } zu deiner Nachricht hinzu
command-coinflip = Wirf eine Münze: Kopf oder Zahl
command-coinflip-heads = 🪙 Münzwurf: **Kopf**
command-coinflip-tails = 🪙 Münzwurf: **Zahl**
command-translate = Übersetze deine Nachricht und bearbeite sie vor dem Senden
command-translate-language = Eine Sprache oder ihr Kürzel, zum Beispiel „ja“ oder „German“
command-translate-text = Was übersetzt werden soll
command-translate-unknown = /translate: In „{ $language }“ kann Vector nicht übersetzen

command-arg-too-long = „{ $name }“ ist zu lang (max. 1024 Zeichen)
command-arg-whole-number = „{ $name }“ muss eine ganze Zahl sein
command-arg-number = „{ $name }“ muss eine Zahl sein
command-arg-bool = „{ $name }“ muss true oder false sein
command-arg-user = „{ $name }“ muss eine Person sein (npub)
command-arg-choice = „{ $name }“ muss einer dieser Werte sein: { $choices }
command-arg-colour = „{ $name }“ muss ein Farbname oder #hex sein
command-arg-missing = Pflichtargument „{ $name }“ fehlt
command-unclosed-quote = Nicht geschlossenes Anführungszeichen in /{ $command }
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } Bot wird geladen…
   *[other] { $count } Bots werden geladen…
}
command-finding-bots = Bots werden gesucht…
command-recent = Zuletzt verwendet
command-checking-updates = Es wird nach Updates gesucht
command-using = <b>{ $command }</b> mit <bot>{ $bot }</bot>
