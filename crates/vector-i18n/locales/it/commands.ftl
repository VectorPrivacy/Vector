### it: machine-drafted, awaiting review by native speakers.
### Il selettore dei comandi / e i comandi integrati in Vector.

command-text-arg = Il messaggio da colorare
command-message-arg = Cosa dire prima
command-rainbow = Invia il messaggio nei colori dell'arcobaleno
command-gradient = Sfuma il messaggio da un colore a un altro
command-gradient-from = Il colore di partenza: un nome o #hex
command-gradient-to = Il colore di arrivo: un nome o #hex
command-colour = Invia il messaggio in un solo colore
command-colour-arg = Il colore: un nome o #hex
command-time = Un orario che ognuno vede nel proprio fuso orario
command-time-arg = Come “friday 8pm” o “in 2 hours”
command-face = Aggiungi { $face } al messaggio
command-coinflip = Lancia una moneta: testa o croce
command-coinflip-heads = 🪙 Lancio della moneta: **Testa**
command-coinflip-tails = 🪙 Lancio della moneta: **Croce**

## Quando gli argomenti di un comando non vanno bene

command-arg-too-long = "{ $name }" è troppo lungo (max 1024 caratteri)
command-arg-whole-number = "{ $name }" deve essere un numero intero
command-arg-number = "{ $name }" deve essere un numero
command-arg-bool = "{ $name }" deve essere true o false
command-arg-user = "{ $name }" deve essere un utente (npub)
command-arg-choice = "{ $name }" deve essere uno tra: { $choices }
command-arg-colour = "{ $name }" deve essere un nome di colore o #hex
command-arg-missing = Manca l'argomento obbligatorio "{ $name }"
command-unclosed-quote = Virgolette non chiuse in /{ $command }
command-error = /{ $command }: { $error }

## Il selettore

command-loading-bots = { $count ->
    [one] Caricamento di { $count } bot…
    [many] Caricamento di { $count } di bot…
   *[other] Caricamento di { $count } bot…
}
command-finding-bots = Ricerca di bot…
command-recent = Usati di recente
command-checking-updates = Controllo degli aggiornamenti
command-using = Uso di <b>{ $command }</b> con <bot>{ $bot }</bot>
