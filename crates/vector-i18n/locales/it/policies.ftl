### it: machine-drafted, awaiting review by native speakers.

policies-relaxed = Rilassata
    .desc = Due corrispondenze in un messaggio prima di intervenire, con minore sicurezza.
policies-balanced = Equilibrata
    .desc = Basta una corrispondenza, con la sicurezza propria del modello.
policies-strict = Rigida
    .desc = Basta una corrispondenza, con maggiore sicurezza.
policies-sensitivity = Sensibilità
policies-sensitivity-intro = La sensibilità stabilisce quanto serve per far scattare una regola e quanto è sicuro il risultato.
policies-sensitivity-relaxed = Rilassata: due corrispondenze in un messaggio, con minore sicurezza.
policies-sensitivity-balanced = Equilibrata: una corrispondenza, con la sicurezza propria del modello.
policies-sensitivity-strict = Rigida: una corrispondenza, con maggiore sicurezza.

policies-not-ready = Queste regole non sono ancora pronte.
policies-no-rules = Aggiungi almeno una regola prima dell'anteprima.
policies-no-domains = Una delle tue regole non contiene domini.
policies-no-words = Una delle tue regole non contiene parole.
policies-invalid = Queste regole non sono valide.
policies-save-failed = Impossibile salvare le regole

policies-builtin = Regole di Vector
policies-builtin-running = Controlla le ondate di raid · attive
policies-builtin-replaced = Sostituite dalla tua versione qui sotto.
policies-inspect = Vedi le regole
policies-active = { $count ->
    [one] { $count } regola · attiva
    [many] { $count } di regole · attive
   *[other] { $count } regole · attive
}
policies-paused = { $count ->
    [one] { $count } regola · in pausa
    [many] { $count } di regole · in pausa
   *[other] { $count } regole · in pausa
}
policies-not-running = Non in esecuzione: { $reason }
policies-not-running-invalid = Non in esecuzione: non valide

policies-templates = Parti da un modello
policies-catches = Intercetta: { $example }
policies-after-another = solo dopo che un'altra regola scatta
policies-no-channels = Questa community non ha canali.
policies-loading-channels = Caricamento dei canali…
policies-words-placeholder = una parola per riga
policies-spoiler-placeholder = Filtro spoiler

policies-preview-failed = Non pronte: { $reason }
policies-preview-head = Negli ultimi 7 giorni avrebbe segnalato { $count ->
    [one] <b>{ $count }</b> membro
    [many] <b>{ $count }</b> di membri
   *[other] <b>{ $count }</b> membri
} e citato { $cited ->
    [one] <b>{ $cited }</b> messaggio
    [many] <b>{ $cited }</b> di messaggi
   *[other] <b>{ $cited }</b> messaggi
}.
policies-preview-nothing = { $count ->
    [one] Verificato su { $count } messaggio e nulla ha fatto scattare questa regola. Di solito è una buona notizia, ma significa anche che l'anteprima non può dirti se la regola funziona. Prova una parola che sai che qualcuno ha usato.
    [many] Verificato su { $count } di messaggi e nulla ha fatto scattare questa regola. Di solito è una buona notizia, ma significa anche che l'anteprima non può dirti se la regola funziona. Prova una parola che sai che qualcuno ha usato.
   *[other] Verificato su { $count } messaggi e nulla ha fatto scattare questa regola. Di solito è una buona notizia, ma significa anche che l'anteprima non può dirti se la regola funziona. Prova una parola che sai che qualcuno ha usato.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } msg)
    [many] { $name } ({ $count } di msg)
   *[other] { $name } ({ $count } msg)
}
policies-shielded = { $count ->
    [one] { $count } membro fidato ha corrisposto a questa regola ed è stato risparmiato solo per la sua reputazione: { $names }. Se la regola serve contro i raider, sta intercettando conversazioni normali.
    [many] { $count } di membri fidati hanno corrisposto a questa regola e sono stati risparmiati solo per la loro reputazione: { $names }. Se la regola serve contro i raider, sta intercettando conversazioni normali.
   *[other] { $count } membri fidati hanno corrisposto a questa regola e sono stati risparmiati solo per la loro reputazione: { $names }. Se la regola serve contro i raider, sta intercettando conversazioni normali.
}
policies-unchecked = Non verificato qui: { $rules }
policies-suspected = { $score } · sospetto
policies-provable = { $score } · dimostrabile
policies-checking = Verifica della cronologia reale…
policies-preview = Anteprima sulla cronologia reale
policies-enable = Attiva queste regole
policies-preview-first = Guarda l'anteprima prima di attivare
