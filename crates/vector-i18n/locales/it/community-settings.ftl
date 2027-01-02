### it: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Panoramica
community-settings-page-relays = Relay
community-settings-page-roles = Ruoli
community-settings-page-bans = Ban
community-settings-page-audit = Registro di controllo

community-settings-section-identity = Icona e nome
    .keys = icona avatar logo immagine foto nome titolo rinomina icon picture image name title rename
community-settings-section-banner = Banner
    .keys = banner copertina intestazione immagine sfondo cover header art background picture image
community-settings-section-description = Descrizione
    .keys = descrizione informazioni bio riassunto description about summary
community-settings-section-system-messages = Messaggi di sistema
    .keys = messaggi di sistema entrata uscita entrati usciti benvenuto canale system messages join leave welcome channel
community-settings-section-landing-channel = Canale iniziale
    .keys = canale iniziale primo inizio nuovi membri regole benvenuto verifica captcha onboarding landing channel first start new members rules welcome verify
community-settings-section-relay-list = Relay di hosting
    .keys = relay server hosting rete nostr relays servers network
community-settings-section-voice-relays = Relay vocali
    .keys = relay vocali voce iroh chiamate audio voice relays calls
community-settings-section-ban-list = Membri bannati
    .keys = ban bannati banna revoca ban bloccati rimossi bans banned unban blocked removed
community-settings-section-audit-list = Registro di controllo
    .keys = registro controllo cronologia modifiche azioni chi quando audit log history changes actions who when record

community-settings-relay-invalid = Questo non è un indirizzo di relay.
community-settings-relay-scheme = Usa wss://, oppure ws:// per un indirizzo .onion o .i2p.
community-settings-relay-listed = Questo relay è già nell'elenco.
community-settings-voice-relay-scheme = Un relay vocale è un indirizzo https://.
community-settings-voice-relays-max = { $count ->
    [one] Al massimo { $count } relay vocale.
   *[other] Al massimo { $count } relay vocali.
}

community-settings-new = Nuovo
community-settings-add-banner = Aggiungi un banner
community-settings-no-banner = Nessun banner
community-settings-change-icon = Cambia icona
community-settings-change-banner = Cambia banner
community-settings-remove = Rimuovi
community-settings-remove-banner = Rimuovi banner
community-settings-name = Nome della community
community-settings-icon-hint = L'icona appare nella barra laterale e accanto a ogni invito. Le immagini quadrate si ritagliano meglio.
community-settings-description-hint = Di cosa parla questa community
community-settings-system-messages = Messaggi di entrata e uscita
community-settings-system-messages-hint = In un canale privato li vedono solo i membri che possono leggerlo.
community-settings-landing = Da dove iniziano i nuovi membri
community-settings-landing-hint = Si apre per primo dopo l'ingresso, finché non scelgono un altro canale.
community-settings-landing-first = Primo canale che possono leggere
community-settings-system-messages-off = Disattivati

community-settings-auth-tip = Cosa significa AUTH
community-settings-add = Aggiungi
community-settings-no-relays = Nessun relay registrato per questa community.
community-settings-iroh-relays = Si usano i relay pubblici di iroh, gestiti da n0.
community-settings-learn-more = Scopri di più
community-settings-relays-lede = Ogni messaggio, canale ed elenco di membri di questa community risiede su questi relay, con crittografia end-to-end.
community-settings-relays-hint = Un nuovo relay viene verificato e riceve l'intera cronologia della community prima che qualcuno ci passi, e i vecchi relay dicono ai membri dove si sono spostati tutti.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = I canali vocali si collegano tramite questi relay, con crittografia end-to-end. Ogni relay vede da dove si collegano i partecipanti.

community-settings-no-matches = Nessuna corrispondenza.
community-settings-no-bans = Nessuno è bannato da questa community.
community-settings-select-all = Seleziona tutti ({ $count })
community-settings-deselect-all = Deseleziona tutti ({ $count })
community-settings-select-matches = Seleziona corrispondenze ({ $count })
community-settings-deselect-matches = Deseleziona corrispondenze ({ $count })
community-settings-bans-lede = Un membro bannato è silenziato ovunque in questa community e non può rientrare finché non gli viene revocato il ban.
community-settings-bans-count = { $count } su { $max }
community-settings-unban-all = Revoca tutti i ban
community-settings-unban = Revoca { $count } ban
community-settings-unbanning = Revoca di { $count } ban...
community-settings-selected = { $count ->
    [one] { $count } membro selezionato
   *[other] { $count } membri selezionati
}
community-settings-clear = Svuota

community-settings-audit-reading = Lettura della cronologia della community…
community-settings-audit-empty = Qui non è ancora successo nulla.
community-settings-show-more = Mostra altro
community-settings-audit-compacted = Parte della cronologia precedente a un rinnovo delle chiavi non si può leggere, perché questo dispositivo non era ancora nella community.
community-settings-sync-report = Rapporto di sincronizzazione
community-settings-refresh = Aggiorna
community-settings-audit-lede = Ogni modifica a questa community, firmata da chi l'ha fatta.

community-settings-saving-progress = Salvataggio { $percent }%
community-settings-saving = Salvataggio...
community-settings-save-before-closing = Salva o ripristina le modifiche prima di chiudere
community-settings-unsaved = Hai modifiche non salvate
community-settings-reset = Ripristina
community-settings-save = Salva modifiche

community-settings-unnamed = Community

community-settings-report-reading = Lettura del piano di controllo…
community-settings-report-flagged = Da controllare
community-settings-report-full = Rapporto completo
community-settings-report-lede = Come questo dispositivo legge la community. Solo versioni e ID brevi, sicuro da condividere.
community-settings-report-close = Chiudi
community-settings-report-copy = Copia rapporto

community-settings-not-deleted = Non eliminata
community-settings-not-deleted-text = Il nome non corrispondeva, quindi nulla è stato modificato.
community-settings-delete-failed = Eliminazione non riuscita
community-settings-leave-failed = Uscita non riuscita

community-settings-auth-title = Questo relay usa AUTH
community-settings-auth-text = I relay AUTH chiedono a ogni app di accedere con la sua chiave Nostr. Vector accede come te, quindi il relay può collegare la tua npub a questa community a ogni connessione. Senza AUTH, il relay vede questa community solo tramite le chiavi anonime di Concord.

    Per connessioni più veloci e più privacy, usa relay senza AUTH.
community-settings-relays-max = Al massimo { $max } relay.
community-settings-relays-checking = Verifica dei nuovi relay
community-settings-relay-refused = Questo relay non può ospitare la community
community-settings-relay-cant-hold = { $relay } non può ospitare questa community.
community-settings-move-title = Prima di spostare la community
community-settings-move-text = { $cautions }<br><br>Spostare comunque?
community-settings-move-anyway = Sposta comunque
community-settings-moving = Spostamento sui nuovi relay
community-settings-moved = Tutti seguiranno la community sui suoi nuovi relay
community-settings-moved-gaps = Spostata, con qualche lacuna
community-settings-unban-failed = Revoca del ban non riuscita
community-settings-report-copied = Rapporto di sincronizzazione copiato
community-settings-report-unread = Impossibile leggere il rapporto.
community-settings-audit-unread = Impossibile leggere il registro di controllo.

community-settings-caution-throttled = { $relays } ha rallentato una breve raffica di eventi di prova. Una community su un relay con limite di richieste può perdere messaggi e andare fuori sincronia quando è molto attiva.
community-settings-caution-tor = { $count ->
    [one] { $relays } è raggiungibile solo tramite Tor. I membri che usano Vector con Standard o I2P non lo raggiungeranno.
   *[other] { $relays } sono raggiungibili solo tramite Tor. I membri che usano Vector con Standard o I2P non li raggiungeranno.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } è raggiungibile solo tramite Tor. I membri che usano Vector con Standard o I2P non lo raggiungeranno e, senza altri relay, perderebbero questa community.
   *[other] { $relays } sono raggiungibili solo tramite Tor. I membri che usano Vector con Standard o I2P non li raggiungeranno e, senza altri relay, perderebbero questa community.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } è raggiungibile solo tramite I2P. I membri che usano Vector con Standard o Tor non lo raggiungeranno.
   *[other] { $relays } sono raggiungibili solo tramite I2P. I membri che usano Vector con Standard o Tor non li raggiungeranno.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } è raggiungibile solo tramite I2P. I membri che usano Vector con Standard o Tor non lo raggiungeranno e, senza altri relay, perderebbero questa community.
   *[other] { $relays } sono raggiungibili solo tramite I2P. I membri che usano Vector con Standard o Tor non li raggiungeranno e, senza altri relay, perderebbero questa community.
}

community-art-upload-stopped = Il caricamento si è interrotto
community-art-icon-failed = Impossibile aggiornare l'icona
community-art-pick-icon = Scegli l'icona della community
community-art-pick-image = Scegli immagine
community-art-unreadable = Impossibile leggere quell'immagine
