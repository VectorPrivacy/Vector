### it: machine-drafted, awaiting review by native speakers.
### La chat: cronologia, intestazione, eventi e richieste.

## Separatori di data nella cronologia

day-today = Oggi
day-yesterday = Ieri

## Scrittura

typing-dm = Sta scrivendo...

typing-group = { $count ->
    [1] { $first } sta scrivendo...
    [2] { $first } e { $second } stanno scrivendo...
    [3] { $first }, { $second } e { $third } stanno scrivendo...
   *[other] Più persone stanno scrivendo...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> sta scrivendo
    [2] <b>{ $first }</b> e <b>{ $second }</b> stanno scrivendo
    [3] <b>{ $first }</b>, <b>{ $second }</b> e <b>{ $third }</b> stanno scrivendo
   *[other] Più persone stanno scrivendo
}

## Messaggi compressi

hidden-blocked = Messaggio bloccato
hidden-unauthorized = Mittente non autorizzato
hidden-no-send = Pubblicato dove non può scrivere
hidden-timed-out = Inviato durante un timeout
hidden-blocked-run = { $count ->
    [one] { $count } messaggio bloccato
    [many] { $count } di messaggi bloccati
   *[other] { $count } messaggi bloccati
}
hidden-hide = { $what } · Nascondi

## Eventi di appartenenza e di chat

system-left = <b>{ $name }</b> ha lasciato la community
system-joined = <b>{ $name }</b> è ora nella community
system-joined-via = <b>{ $name }</b> è ora nella community tramite { $link }
system-removed = <b>{ $name }</b> è stato rimosso
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> ha cambiato lo sfondo
    [many] <b>{ $name }</b> ha cambiato lo sfondo { $count } di volte
   *[other] <b>{ $name }</b> ha cambiato lo sfondo { $count } volte
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> ha rimosso lo sfondo
    [many] <b>{ $name }</b> ha rimosso lo sfondo { $count } di volte
   *[other] <b>{ $name }</b> ha rimosso lo sfondo { $count } volte
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> ha modificato i messaggi fissati
    [many] <b>{ $name }</b> ha modificato i messaggi fissati { $count } di volte
   *[other] <b>{ $name }</b> ha modificato i messaggi fissati { $count } volte
}
system-hide-title = { $count ->
    [one] Nascondere questo messaggio di sistema?
   *[other] Nascondere questi { $count } messaggi di sistema?
}
system-hide-text = { $count ->
    [one] Nasconde per sempre questo messaggio di sistema a tutta la community. Non si può annullare.
   *[other] Nasconde per sempre questi messaggi di sistema a tutta la community. Non si può annullare.
}
system-timer-set = <b>{ $name }</b> ha impostato il Timer di autodistruzione su { $duration }
system-timer-off = <b>{ $name }</b> ha disattivato il Timer di autodistruzione
system-via-tip = Link di invito di { $name }

## Perché il composer non può inviare

compose-lock-blocked = Sblocca per inviare messaggi
compose-lock-dissolved = Questa community è stata sciolta.
compose-lock-no-permission = Non puoi inviare messaggi in questo canale
compose-lock-key-pending = La tua chiave per scrivere qui sta arrivando
compose-lock-timed-out = Sei in timeout fino a { $until }

## Cosa chiude la cronologia

chat-end-blocked = Bloccato: non riceverai nuovi messaggi da questa persona
chat-end-dissolved = Questa community è stata sciolta dal proprietario.
chat-end-dissolved-named = { $name } è stata sciolta dal proprietario.

## Sfondo di una chat

wallpaper-remove-title = Rimuovere lo sfondo?
wallpaper-remove-text = Lo sfondo verrà rimosso e tornerà il tema predefinito. La modifica si sincronizza con il tuo contatto e con gli altri tuoi dispositivi.
wallpaper-uploading = Caricamento…
wallpaper-uploading-percent = Caricamento… { $percent }%

## Bloccare qualcuno da una chat

block-user-title = Blocca utente
block-user-text = Vuoi davvero bloccare questo utente? Non riceverai più i suoi messaggi diretti.

## Titoli del popup se un'impostazione di notifica non si salva

chat-notify-failed = Impostazioni di notifica
chat-mute-failed = Silenziamento

## Saltare al primo messaggio non letto

unread-jump-syncing = Sincronizzazione…
unread-jump-syncing-percent = Sincronizzazione… { $percent }%
unread-jump-unreachable = Impossibile raggiungere il primo messaggio non letto.

## Un emoji personalizzato che non si è caricato

emoji-unavailable-title = Emoji non disponibile
emoji-unavailable-text = Non è stato possibile caricare questo emoji (il server potrebbe essere offline o il file è stato rimosso).
emoji-unavailable-why = Non è stato possibile caricare questo emoji ({ $why }).

## Bloccare e sbloccare: il toast a operazione finita

block-user-done = Utente bloccato
unblock-user-done = Utente sbloccato
unblock-user-title = Sblocca utente
unblock-user-text = Vuoi davvero sbloccare { $name }?
request-accept-failed = Impossibile accettare
wallpaper-remove-failed = Sfondo non rimosso
self-destruct-share-failed = Timer di autodistruzione non modificato
self-destruct-unshared = Il messaggio più recente di { $name } non è impostato per scomparire. Forse la sua app non condivide ancora il timer.
wallpaper-processing = Elaborazione dell'immagine...
wallpaper-bad-image = Impossibile usare questa immagine
wallpaper-edit-mode = La modalità di modifica è attiva.
wallpaper-static-title = Solo sfondi statici
wallpaper-static-text = Gli sfondi di Vector non sono animati. Abbiamo preso il primo fotogramma della tua immagine da usare al suo posto.
wallpaper-hidden-title = Sfondo
wallpaper-hidden-text = Il tuo sfondo è impostato. Per vederlo, attiva <b>Impostazioni → Schermo → Sfondo</b>.
wallpaper-not-sent = Sfondo non inviato

## Intestazione di una chat

chat-notes = Note
chat-notes-subtitle = Note cifrate per te
chat-call = Chiama
chat-options = Opzioni della chat
chat-menu-self-destruct = Timer di autodistruzione
chat-menu-auto-translate = Traduzione automatica
chat-menu-edit-channel = Modifica canale
chat-menu-wallpaper-change = Cambia sfondo
chat-menu-wallpaper-remove = Rimuovi sfondo

## Quanto durano i nuovi messaggi

self-destruct-permanent = Permanente
self-destruct-channel = Timer del canale ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } anno
    [many] { $count } di anni
   *[other] { $count } anni
}
self-destruct-weeks = { $count ->
    [one] { $count } settimana
    [many] { $count } di settimane
   *[other] { $count } settimane
}
self-destruct-days = { $count ->
    [one] { $count } giorno
    [many] { $count } di giorni
   *[other] { $count } giorni
}
self-destruct-hours = { $count ->
    [one] { $count } ora
    [many] { $count } di ore
   *[other] { $count } ore
}
self-destruct-minutes = { $count ->
    [one] { $count } minuto
    [many] { $count } di minuti
   *[other] { $count } minuti
}
self-destruct-seconds = { $count ->
    [one] { $count } secondo
    [many] { $count } di secondi
   *[other] { $count } secondi
}

## La cronologia

chat-timeline = Messaggi
day-divider = <b>{ $day }</b>, { $time }
history-loading = Caricamento dei messaggi precedenti…
history-failed = Impossibile caricare i messaggi precedenti
history-retry = Riprova
chat-unread-divider = Nuovi
chat-start-channel-title = Ti diamo il benvenuto in #{ $name }
chat-start-channel = Questo è l'inizio del canale.
chat-start-channel-alone = Questo è proprio l'inizio del canale, saluta! 👋
chat-start-limited = Questo è l'inizio della tua cronologia.
chat-start-notes = Questo è l'inizio delle tue note.
chat-start-dm = Questo è l'inizio della vostra conversazione.
unread-jump-lots = Tanta cronologia non letta: continuare a caricare?
unread-jump-count = { NUMBER($count) }+ nuovi messaggi

## Richiesta di messaggio

request-title = Richiesta di messaggio
request-load-pictures = Accetta per caricare contenuti e profilo
request-load = Accetta per caricare i contenuti
request-block = Blocca
request-accept = Accetta
emoji-why-cancelled = Annullato
emoji-why-not-found = Non trovato
emoji-why-invalid = Immagine non valida
emoji-why-too-large = Immagine troppo grande
emoji-why-no-cache = Nessuna cartella della cache
emoji-why-bad-url = URL dell'emoji non valido
emoji-why-integrity = L'immagine non ha superato il controllo di integrità
wallpaper-blur = Sfocatura
wallpaper-brightness = Luminosità

## Chi ha reagito, passando sopra una reazione

react-by-1 = reazione di { $a }
react-by-2 = reazione di { $a } e { $b }
react-by-3 = reazione di { $a }, { $b } e { $c }
react-by-more = { $count ->
    [one] reazione di { $a }, { $b }, { $c } e { $count } altra persona
    [many] reazione di { $a }, { $b }, { $c } e { $count } di altri
   *[other] reazione di { $a }, { $b }, { $c } e { $count } altre persone
}
react-details = Clic destro per i dettagli

## Il pulsante per tornare al messaggio più recente

jump-present = Vai all'ultimo messaggio
jump-new = { $count ->
    [one] { $count } nuovo messaggio
    [many] { $count } di nuovi messaggi
   *[other] { $count } nuovi messaggi
}
jump-new-many = Più di 99 nuovi messaggi
share-choose-chat = Scegli una chat a cui inoltrare
