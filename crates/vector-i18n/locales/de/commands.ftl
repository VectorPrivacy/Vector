### de: machine-drafted, awaiting review by native speakers.

command-text-arg = Die Nachricht, die gefärbt werden soll
command-message-arg = Was davor gesagt werden soll
command-rainbow = Sende deine Nachricht in Regenbogenfarben
command-gradient = Lass deine Nachricht von einer Farbe in eine andere übergehen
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

command-arg-too-long = „{ $name }“ ist zu lang (max. 1024 Zeichen)
command-arg-whole-number = „{ $name }“ muss eine ganze Zahl sein
command-arg-number = „{ $name }“ muss eine Zahl sein
command-arg-bool = „{ $name }“ muss true oder false sein
command-arg-user = „{ $name }“ muss ein Nutzer (npub) sein
command-arg-choice = „{ $name }“ muss eines von diesen sein: { $choices }
command-arg-colour = „{ $name }“ muss ein Farbname oder #hex sein
command-arg-missing = Pflichtargument „{ $name }“ fehlt
command-unclosed-quote = Nicht geschlossenes Anführungszeichen in /{ $command }
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } Bot wird geladen…
   *[other] { $count } Bots werden geladen…
}
command-finding-bots = Suche nach Bots…
command-recent = Zuletzt verwendet
command-checking-updates = Suche nach Updates
command-using = Verwende <b>{ $command }</b> mit <bot>{ $bot }</bot>
