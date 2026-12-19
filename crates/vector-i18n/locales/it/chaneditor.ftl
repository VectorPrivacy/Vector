### it: machine-drafted, awaiting review by native speakers.

channel-editor-page-overview = Panoramica
channel-editor-page-permissions = Permessi

channel-editor-section-name = Nome
    .keys = nome rinomina titolo name rename
channel-editor-section-topic = Argomento
    .keys = argomento descrizione info topic description
channel-editor-section-view = Si apre come
    .keys = vista testo vocale si apre view text voice
channel-editor-section-private = Privacy
    .keys = privato privacy pubblico nascosto chiave private public hidden key
channel-editor-section-timer = Timer di autodistruzione
    .keys = autodistruzione timer scomparsa scadenza effimero elimina self destruct disappearing expire delete
channel-editor-section-sync = Sincronizzazione categoria
    .keys = sincronizza categoria eredita sync category inherit
channel-editor-section-lock = Blocco
    .keys = blocco bloccato spam sola lettura annunci lock lockdown read only announcements
channel-editor-section-targets = Ruoli e membri
    .keys = ruoli membri tutti eccezioni chi roles members everyone overwrite
channel-editor-section-perm-channel = Canale
    .keys = vedere inviare thread allegare file reazioni cronologia gestire messaggi nascondere view send threads attach files reactions history
channel-editor-section-perm-voice = Vocale
    .keys = connettersi parlare video priorità silenziare disattivare audio spostare timeout connect speak mute deafen move

channel-editor-perm-view = Visualizza canale
    .desc = Vedi il canale e lo leggi. La chiave di un canale privato segue questo permesso.
channel-editor-perm-send = Invia messaggi
    .desc = Scrivi qui. Se manca a @everyone, possono scrivere solo quelli che autorizzi.
channel-editor-perm-threads = Scrivi nei thread
    .desc = Rispondi all'interno di un thread.
channel-editor-perm-attach = Allega file
    .desc = Condividi immagini, video e file.
channel-editor-perm-react = Aggiungi reazioni
    .desc = Reagisci ai messaggi.
channel-editor-perm-history = Leggi la cronologia
    .desc = Leggi quanto è stato detto prima che potessero vedere il canale.
channel-editor-perm-manage = Gestisci messaggi
    .desc = Nascondi qui i messaggi dei membri di grado inferiore.
channel-editor-perm-connect = Connetti
    .desc = Entra nella chiamata del canale.
channel-editor-perm-speak = Parla
    .desc = Fatti sentire nella chiamata.
channel-editor-perm-video = Video
    .desc = Condividi una fotocamera o uno schermo.
channel-editor-perm-priority = Priorità di parola
    .desc = Abbassa il volume degli altri mentre parli.
channel-editor-perm-mute = Silenzia membri
    .desc = Silenzia gli altri nella chiamata.
channel-editor-perm-deafen = Disattiva audio ai membri
    .desc = Impedisci agli altri di sentire la chiamata.
channel-editor-perm-move = Sposta membri
    .desc = Sposta gli altri tra le chiamate.
channel-editor-perm-timeout = Metti in timeout i membri
    .desc = Metti in timeout qui i membri di grado inferiore.
channel-editor-perm-closed = Un canale privato si apre solo ai ruoli e ai membri che autorizzi.

channel-editor-view-chat = Testo
    .desc = Prima i messaggi.
channel-editor-view-voice = Vocale
    .desc = Apre la sua chiamata, con la chat accanto.
channel-editor-category-name = Nome categoria
channel-editor-channel-name = Nome canale
channel-editor-topic-hint = A cosa serve questo canale
channel-editor-timer-lede = I nuovi messaggi qui vengono eliminati per tutti dopo questo tempo, su ogni dispositivo e sui relay. I membri possono scegliere un timer più breve per i propri messaggi. Le modifiche valgono solo per i nuovi messaggi.
channel-editor-timer-lede-category = I nuovi messaggi nei canali di questa categoria vengono eliminati per tutti dopo questo tempo, a meno che un canale non imposti il proprio.
channel-editor-timer-inherit = Categoria ({ $duration })
channel-editor-timer-inherit-off = Categoria (Off)
channel-editor-timer-off = Off
channel-editor-opens-as-lede = Come il client di un membro apre il canale. Non cambia nulla su chi può fare cosa.
channel-editor-private = Canale privato
channel-editor-private-voice = Solo i membri e i ruoli che fai entrare possono unirsi.
channel-editor-private-text = Solo i membri e i ruoli che fai entrare possono vederlo.

channel-editor-loading = Caricamento...
channel-editor-needs-manage-roles = Per cambiare chi può fare cosa qui serve il permesso Gestisci ruoli.
channel-editor-not-activated = I permessi dei canali arrivano con i nuovi ruoli. Passa a questi nelle Impostazioni della community, sotto Ruoli.
channel-editor-synced = Questo canale segue i permessi della sua categoria. Modificali dalla categoria, oppure interrompi la sincronizzazione per impostare i suoi.
channel-editor-synced-held = Questo canale segue i permessi della sua categoria. Modificali dalla categoria, oppure interrompi la sincronizzazione per impostare i suoi. Interromperla cambierebbe regole impostate sopra i tuoi ruoli, quindi può farlo solo chi ha un grado superiore al tuo.
channel-editor-own = Questo canale imposta i propri permessi.
channel-editor-own-held = Questo canale imposta i propri permessi. Sincronizzarlo sostituirebbe regole impostate sopra i tuoi ruoli, quindi può farlo solo chi ha un grado superiore al tuo.
channel-editor-stop-sync = Interrompi sincronizzazione
channel-editor-sync = Sincronizza con la categoria
channel-editor-locked = Bloccato. Solo i ruoli e i membri che autorizzi possono scrivere, reagire o unirsi alle chiamate qui.
channel-editor-lock-note = Solo i ruoli e i membri che autorizzi possono scrivere, reagire o unirsi alle chiamate, e nulla di ciò che inviano gli altri raggiunge chi legge.
channel-editor-unlock = Sblocca
channel-editor-lock-category = Blocca categoria
channel-editor-lock-channel = Blocca canale
channel-editor-add = Aggiungi
channel-editor-no-rules = nessuna regola
channel-editor-cant-change = Non puoi modificare queste regole
channel-editor-category-targets = I canali sincronizzati con questa categoria seguono queste regole.
channel-editor-targets = Scegli per chi impostare le regole. Tutto ciò che lasci com'è segue quanto hanno nella community.
channel-editor-for = per { $target }
channel-editor-roles = Ruoli
channel-editor-members = Membri
channel-editor-search-more = { $count ->
    [one] Cerca per trovare l'altro.
    [many] Cerca per trovare gli altri { $count } di membri.
   *[other] Cerca per trovare gli altri { $count }.
}
channel-editor-no-match = Nessuno corrisponde a "{ $query }".
channel-editor-deleted-role = Ruolo eliminato
channel-editor-why-support = Le sue regole qui includono permessi che i tuoi ruoli non ti danno, quindi può modificarle solo chi ha un grado superiore al tuo.
channel-editor-why-everyone = Per cambiare @everyone qui serve Gestisci ruoli da uno dei tuoi ruoli.
channel-editor-why-self = Queste sono le tue regole qui, quindi può modificarle solo chi ha un grado superiore al tuo.
channel-editor-why-member = Questo membro ha un ruolo pari o superiore al tuo, quindi puoi vedere le sue regole qui ma non modificarle.
channel-editor-why-role = Questo ruolo è pari o superiore al tuo, quindi puoi vedere le sue regole qui ma non modificarle.

channel-editor-saving = Salvataggio...
channel-editor-save-first = Salva o ripristina prima le regole per { $target }
channel-editor-save-first-unnamed = Salva o ripristina prima le regole per questo destinatario
channel-editor-save-before-closing = Salva o ripristina le modifiche prima di chiudere
channel-editor-unsaved = Hai modifiche non salvate
channel-editor-reset = Ripristina
channel-editor-save = Salva modifiche
channel-editor-category = Categoria
channel-editor-channel = Canale
channel-editor-delete-category = Elimina categoria
channel-editor-delete-channel = Elimina canale

channel-editor-topic-placeholder = Mostrato in cima al canale
channel-editor-find-target = Trova un ruolo o un membro

channel-editor-delete-category-title = Elimina categoria
channel-editor-delete-channel-title = Elimina canale
channel-editor-delete-category-text = Eliminare <b>{ $name }</b>? I suoi canali restano, senza categoria.
channel-editor-delete-text-channel-text = Eliminare <b>#{ $name }</b>? Viene eliminato per tutti, con tutti i suoi messaggi e file.
channel-editor-delete-voice-channel-text = Eliminare <b>{ $name }</b>? Viene eliminato per tutti, con tutti i suoi messaggi e file.
channel-editor-delete-category-failed = Impossibile eliminare la categoria
channel-editor-delete-channel-failed = Impossibile eliminare il canale
