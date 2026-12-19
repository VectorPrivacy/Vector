### it: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Upload bloccato: { $server } non ha accettato nulla per { $seconds } s ({ $sent } di { $total } byte inviati)
core-upload-stalled-received-all-bytes = Upload bloccato: { $server } ha ricevuto tutti i { $total } byte ma non ha risposto entro { $seconds } s
core-upload-request-failed = Richiesta di upload non riuscita: { $error }
core-upload-no-upload-attempts-were = Nessun tentativo di upload effettuato
core-upload-accepted-upload-but-blob = { $server } ha accettato l'upload ma il blob non è recuperabile
core-upload-no-media-server-configured = Nessun server multimediale configurato.
core-upload-accept-files = { $host } non accetta file di tipo { $kind }.
core-upload-refused-files-before = { $host } ha già rifiutato file da { $size }.
core-upload-today-upload-allowance-used = Il limite di upload di oggi ({ $limit }) su { $host } è esaurito ({ $used } caricati finora). Si azzera a mezzanotte UTC.
core-upload-today-s-upload-allowance-on-is = Il limite di upload di oggi su { $host } è esaurito. Si azzera a mezzanotte UTC.
core-upload-storage-full-delete-some = Il tuo spazio su { $host } è pieno ({ $used } di { $limit }). Elimina alcuni file lì, oppure usa un altro server.
core-upload-storage-full = Il tuo spazio su { $host } è pieno.
core-upload-allows-files-up-account = { $host } consente file fino a { $limit } per il tuo account.
core-upload-accept-file-large = { $host } non accetta un file così grande.
core-upload-accept-kind-file = { $host } non accetta questo tipo di file.
core-upload-only-takes-uploads-from = { $host } accetta upload solo da account Vector che riconosce. { $detail }
core-upload-rate-limiting-try-again = { $host } ti sta limitando le richieste; riprova tra { $seconds } s.
core-upload-is-rate-limiting-you-try-again = { $host } ti sta limitando le richieste; riprova tra poco.
core-upload-out-space = { $host } non ha più spazio.
core-upload-blocked-file = { $host } ha bloccato questo file.
core-upload-vector-checking-time-relays = Vector sta verificando l'ora con i tuoi relay; riprova tra un momento.
core-upload-turn-decentralised-clock-settings = Attiva Orologio decentralizzato in Impostazioni, oppure imposta l'orologio di questo dispositivo in modo che si aggiorni automaticamente.
core-upload-rejected-upload-signature-timestamp = { $host } ha rifiutato il timestamp della firma dell'upload: l'orologio di questo dispositivo potrebbe essere sbagliato.
core-upload-rejected-upload-authorization = { $host } ha rifiutato l'autorizzazione all'upload ({ $detail }).
core-upload-hit-internal-error = { $host } ha avuto un errore interno.
core-upload-refused-vector-upload-signature = { $host } ha rifiutato la firma di upload di Vector ({ $detail }).
core-upload-having-trouble-http = { $host } ha dei problemi (HTTP { $status }).
core-upload-request-failed-short = Richiesta di upload non riuscita
core-upload-cancelled = Upload annullato
core-upload-stalled = Upload bloccato
core-upload-stopped-accepting-file-mid = { $host } ha smesso di accettare il file a metà.
core-upload-could-not-reached = { $host } non è raggiungibile.
core-upload-altered-file-instead-storing = { $host } ha alterato il file invece di salvarlo.
core-upload-no-media-server-is-configured-add = Nessun server multimediale configurato. Aggiungine uno in Impostazioni → Rete.
core-upload-no-media-server-accepted = Nessun server multimediale ha accettato il file:
core-upload-i2p-only-media-servers = Solo I2P è attivo, quindi i tuoi server multimediali sono disattivati.
core-upload-take-uploads-from-account = { $host } non accetta upload da questo account.
core-upload-allows-files-up = { $host } consente file fino a { $bytes }.
core-upload-invalid-server-url = URL del server non valido: { $error }
core-upload-clock-slow = { $host } indica che l'orologio di questo dispositivo è indietro di circa { $span }. { $hint }
core-upload-clock-fast = { $host } indica che l'orologio di questo dispositivo è avanti di circa { $span }. { $hint }
core-span-seconds = { $count ->
    [one] { $count } secondo
    [many] { $count } di secondi
   *[other] { $count } secondi
}
core-span-minutes = { $count ->
    [one] { $count } minuto
    [many] { $count } di minuti
   *[other] { $count } minuti
}
core-span-hours = { $count ->
    [one] { $count } ora
    [many] { $count } di ore
   *[other] { $count } ore
}
core-span-days = { $count ->
    [one] { $count } giorno
    [many] { $count } di giorni
   *[other] { $count } giorni
}

core-media-server-url-cannot-empty = L'URL non può essere vuoto
core-media-server-url-must-use-https = L'URL deve usare https:// o http://
core-media-server-url-must-include-host = L'URL deve includere un host
core-media-server-invalid-url = URL non valido: { $error }

core-reaction-message-reached-reaction-limit = Questo messaggio ha raggiunto il limite di reazioni
core-reaction-used-all-new-reactions = Hai usato tutte le tue nuove reazioni su questo messaggio

core-call-calls-not-available = Le chiamate non sono disponibili
core-call-voice-available-platform-yet = La voce non è ancora disponibile su questa piattaforma
core-call-not-available-platform = Non disponibile su questa piattaforma
core-call-not-valid-npub = Non è una npub valida
core-call-leave-voice-channel-first = Esci prima dal canale vocale
core-call-already-call = Sei già in una chiamata
core-call-no-incoming-call-accept = Nessuna chiamata in arrivo da accettare
core-call-no-call = Nessuna chiamata
core-call-they-cannot-receive-video = Non può ricevere video
core-call-screen-recording-off-vector = La registrazione schermo è disattivata per Vector nelle Impostazioni di Sistema

core-voice-not-call = Non sei in questa chiamata
core-voice-unavailable = Voce non disponibile: { $error }
core-voice-end-call-first = Termina prima la tua chiamata
core-voice-channel = Non è un canale vocale
core-voice-channel-key-hasn-arrived = La chiave di questo canale non è ancora arrivata
core-voice-connect-channel = Non puoi connetterti a questo canale
core-voice-share-video-channel = Non puoi condividere video in questo canale
core-voice-not-in-that-call = Non sei in quella chiamata
core-voice-moderator-muted-call = Un moderatore ti ha silenziato in questa chiamata
core-voice-moderator-deafened-call = Un moderatore ti ha disattivato l'audio in ingresso in questa chiamata
core-voice-video-ready-call-yet = Il video non è ancora pronto in questa chiamata
core-voice-they-share-video-here = Non può condividere video qui
core-voice-no-such-channel = Canale inesistente

core-preset-one-message = { $count ->
    [one] { $count } rilevamento
    [many] { $count } di rilevamenti
   *[other] { $count } rilevamenti
} in un messaggio
core-preset-window = { $count ->
    [one] { $count } rilevamento
    [many] { $count } di rilevamenti
   *[other] { $count } rilevamenti
} nell'intervallo
core-preset-trips = Scatta a { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } parola
    [many] { $count } di parole
   *[other] { $count } parole
} nell'elenco, riconosciute come parole intere a meno che tu non le racchiuda tra *.
core-preset-link-domains = Domini dei link
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } dominio
    [many] { $count } di domini
   *[other] { $count } domini
} bloccati, sottodomini inclusi.
core-preset-same-message-repeated = Stesso messaggio ripetuto
core-preset-one-account-posting-same = Un account che pubblica la stessa cosa più volte nell'arco di { $minutes ->
    [one] { $minutes } minuto
    [many] { $minutes } di minuti
   *[other] { $minutes } minuti
}. Maiuscole, punteggiatura e cifre vengono ignorate, quindi cambiarle non serve.
core-preset-one-account-posting-the-same-thing = Un account che pubblica la stessa cosa più volte. Maiuscole, punteggiatura e cifre vengono ignorate, quindi cambiarle non serve.
core-preset-posting-too-fast = Pubblica troppo in fretta
core-preset-one-account-messages-counted = I messaggi di un account contati in qualsiasi intervallo di { $seconds ->
    [one] { $seconds } secondo
    [many] { $seconds } di secondi
   *[other] { $seconds } secondi
}, qualunque cosa dicano.
core-preset-mass-tagging = Tag di massa
core-preset-how-many-distinct-people = Quante persone DIVERSE cita un messaggio. Taggare più volte la stessa persona conta una volta sola.
core-preset-many-accounts-one-line = Molti account, una sola riga
core-preset-more-separate-accounts-posting = { $count } o più account distinti che pubblicano la stessa riga nello stesso momento. È la forma di un raid.
core-preset-join-flood = Raffica di ingressi
core-preset-more-joins-within-minutes = { $count } o più ingressi entro { $minutes ->
    [one] { $minutes } minuto
    [many] { $minutes } di minuti
   *[other] { $minutes } minuti
}.
core-preset-new-account = Account nuovo
core-preset-joined-less-than-hours = Entrato da meno di { $hours ->
    [one] { $hours } ora
    [many] { $hours } di ore
   *[other] { $hours } ore
}.
core-preset-barely-posted = Ha scritto pochissimo
core-preset-posted-most = Ha pubblicato al massimo { $count ->
    [one] { $count } messaggio
    [many] { $count } di messaggi
   *[other] { $count } messaggi
}.
core-preset-someone-posts-word-from = Qualcuno scrive una parola del tuo elenco.
core-preset-words-catch = Parole da intercettare
core-preset-one-per-line-use = Una per riga. Usa *parola* per cercare anche dentro parole più lunghe.
core-preset-someone-posts-link-domain = Qualcuno pubblica un link a un dominio del tuo elenco.
core-preset-domains-block = Domini da bloccare
core-preset-one-per-line-matches = Uno per riga. Vale per il dominio e i suoi sottodomini.
core-preset-one-account-posting-same-thing-over-over = Un account che pubblica la stessa cosa più volte nell'arco di mezz'ora. Maiuscole, punteggiatura e cifre vengono ignorate, quindi cambiarle non serve.
core-preset-one-message-naming-crowd = Un messaggio che cita una folla. Conta le persone diverse, quindi venti ping alla stessa persona valgono una persona: fastidioso, ma non è un raid.
core-preset-one-account-posting-faster = Un account che pubblica più in fretta di quanto una persona possa ragionevolmente scrivere, qualunque cosa dica. Intercetta chi fa spam variando il testo quel tanto che basta per sembrare sempre diverso.
core-preset-over-how-many-seconds = In quanti secondi
core-preset-span-counts-within-10 = L'intervallo entro cui conta. 10 intercetta un'ondata improvvisa; 60 intercetta un flusso prolungato.
core-preset-separate-accounts-posting-same = Account distinti che pubblicano la stessa riga nello stesso momento. È la forma di un raid.
core-preset-vector-defaults = Predefiniti di Vector
core-preset-raid-detection-running-here = Rilevamento dei raid, già attivo qui. Aprilo per leggere ogni regola, oppure salva la tua versione.
core-preset-swarm-fresh-accounts-posting = Uno sciame di account nuovi che pubblicano la stessa riga
core-preset-built-anti-raid-policy = Una policy anti-raid integrata: rileva i raid in anticipo e ti avvisa con un elenco di sospetti da gestire rapidamente.
core-preset-what-these-rules-do = Cosa fanno queste regole
core-preset-every-rule-runs-here = Ogni regola attiva qui, in ordine.
core-preset-how-much-takes-trip = Quanto serve perché una regola scatti, e quanto è affidabile il risultato.
core-preset-scam-links = Link truffa
core-preset-blocks-link-shorteners-redirectors = Blocca gli accorciatori di link e i redirect dietro cui si nascondono le truffe.
core-preset-claim-airdrop-bit-ly = Ritira il tuo airdrop su bit.ly/…
core-preset-only-catches-shorteners-bundled = Intercetta solo gli accorciatori dell'elenco incluso, più i domini che aggiungi.
core-preset-also-block-these-domains = Blocca anche questi domini
core-preset-one-per-line-bundled = Uno per riga. L'elenco di accorciatori incluso è sempre compreso.
core-preset-never-flag-these-domains = Non segnalare mai questi domini
core-preset-own-links-docs-anything = I tuoi link, documenti, qualsiasi cosa di cui ti fidi.
core-preset-no-spam = Niente spam
core-preset-same-message-over-over = Lo stesso messaggio ripetuto più volte, da un account o da molti.
core-preset-same-pitch-twelve-times = Lo stesso annuncio, dodici volte
core-preset-counts-shapes-not-words = Conta le forme, non le parole: cambiare maiuscole, punteggiatura o cifre non aiuta chi fa spam.
core-preset-word-filter = Filtro parole
core-preset-any-list-words-choose = Qualsiasi elenco di parole a tua scelta, con eccezioni per canale.
core-preset-spoilers-slurs-scam-phrase = Spoiler, insulti o una frase da truffa
core-preset-whole-words-default-filtering = Parole intere per impostazione predefinita, quindi filtrare "arte" non tocca "parte".
core-preset-allowed-these-channels = Consentite in questi canali
core-preset-filter-ignores-these-channels = Il filtro ignora completamente questi canali.
core-preset-mass-tagging-name = Tag di massa
core-preset-one-message-names-crowd = Un messaggio che cita una folla anziché una persona.
core-preset-post-tagging-twelve-people = Un post che tagga dodici persone insieme
core-preset-counts-distinct-people-per = Conta le persone diverse per messaggio: pingare una persona venti volte vale uno, perché lo è.
core-preset-announcement-channels-where-tagging = Canali di annunci in cui taggare tutti è proprio lo scopo.
core-preset-rate-limit = Limite di frequenza
core-preset-too-many-messages-too = Troppi messaggi troppo in fretta da un account, qualunque cosa dicano.
core-preset-twelve-messages-ten-seconds = Dodici messaggi in dieci secondi
core-preset-counts-messages-not-content = Conta i messaggi, non il contenuto: chi scrive veloce in un canale vivace potrebbe farla scattare, quindi guarda l'anteprima prima di attivarla.
core-preset-start-from-scratch = Parti da zero
core-preset-empty-policy-name-add = Una policy vuota. Dalle un nome, aggiungi le regole che vuoi, guarda l'anteprima prima che parta qualcosa.
core-preset-whatever-community-actually-needs = Qualunque cosa serva davvero a questa community
core-preset-policy-no-rules-catches = Una policy senza regole non intercetta nulla, e l'anteprima te lo dirà.
core-preset-policy-name = Nome della policy
core-preset-what-will-see-list = Quello che vedrai nell'elenco.
core-preset-add-many-like-any = Aggiungine quante vuoi. Ognuna può far scattare la condanna da sola.
core-preset-these-channels-ignored-entirely = Questi canali vengono ignorati completamente.
core-preset-new-policy = Nuova policy
core-preset-words = Parole
core-preset-patterns = Pattern
core-preset-rules = Regole
core-preset-expressions = { $count ->
    [one] { $count } espressione
    [many] { $count } di espressioni
   *[other] { $count } espressioni
} confrontate con ogni messaggio.
core-preset-hits = { $count ->
    [one] { $count } rilevamento
    [many] { $count } di rilevamenti
   *[other] { $count } rilevamenti
}
core-preset-then = { $first }, poi { $next }

core-policy-posted-same-message-other = Ha pubblicato lo stesso messaggio di { $count } { $count ->
    [one] altro membro
    [many] altri membri
   *[other] altri membri
} — “{ $quoted }”
core-policy-joined-burst = È entrato in un'ondata di { $count }
core-policy-barely-posted = Ha scritto pochissimo
core-policy-repeated-one-message-times = Ha ripetuto un messaggio { $count ->
    [one] una volta
    [many] { $count } di volte
   *[other] { $count } volte
}
core-policy-posted-flagged-link = Ha pubblicato { $count ->
    [one] { $count } link segnalato
    [many] { $count } di link segnalati
   *[other] { $count } link segnalati
}
core-policy-posted-flagged-link-s = Ha pubblicato { $count ->
    [one] { $count } link segnalato
    [many] { $count } di link segnalati
   *[other] { $count } link segnalati
}: { $domains }
core-policy-used-time = Ha usato { $name } { $count ->
    [one] (una volta)
    [many] ({ $count } di volte)
   *[other] ({ $count } volte)
}
core-policy-matched-rule = Ha fatto scattare la regola { $rule }
core-policy-long-standing-member = Membro di lunga data
core-policy-sent-messages = Ha inviato { $count ->
    [one] { $count } messaggio
    [many] { $count } di messaggi
   *[other] { $count } messaggi
} in { $seconds } s

core-raid-community-owner = Proprietario della community
core-raid-holds-role = Ha un ruolo
core-raid-posted-same-message-other = Ha pubblicato lo stesso messaggio di { $count } { $count ->
    [one] altro membro
    [many] altri membri
   *[other] altri membri
}
core-raid-joined-last-24h = È entrato nelle ultime 24 ore
core-raid-never-posted = Non ha mai scritto
core-raid-only-message = Solo { $count ->
    [one] { $count } messaggio
    [many] { $count } di messaggi
   *[other] { $count } messaggi
}
core-raid-repeats-one-message = Ripete un solo messaggio
core-raid-long-standing-active-member = Membro attivo di lunga data
core-raid-varied-conversation-history = Cronologia di conversazioni varia

core-community-svg-supported-community-icons = Gli SVG non sono supportati per icone o banner delle community
core-community-relay-stopped-answering = Il relay ha smesso di rispondere
core-community-still-connecting-wait-moment = { $network } si sta ancora connettendo. Aspetta un momento e riprova.
core-community-none-community-relays-reachable = Nessuno dei relay di questa community è raggiungibile su { $network }.
core-community-no-relay-accepted-event = Nessun relay ha accettato l'evento
core-community-no-relay-accepted-the-event-within = Nessun relay ha accettato l'evento entro { $seconds } s
core-community-only-community-staff-hold = Solo lo staff della community ha la chiave di scrittura di questa community; chiedi a un admin di rinviare la tua promozione
core-community-already-invite-link-labeled = Hai già un link d'invito con l'etichetta “{ $label }”. Scegli un'etichetta diversa.
core-community-needs-permission = { $action } richiede il permesso { $permission }
core-community-category-needs-name = Una categoria ha bisogno di un nome
core-community-holds-most-categories = Una community può avere al massimo { $max } categorie
core-community-no-room-another-category = Non c'è spazio per un'altra categoria
core-community-no-room-between-those = Non c'è spazio tra quelle categorie
core-community-no-room-between-those-channels = Non c'è spazio tra quei canali
core-community-category-sets-own-permissions = Questa categoria imposta i propri permessi, quindi un canale al suo interno richiede Gestisci ruoli per modificarli
core-community-duplicate-private-channel-read = Non puoi duplicare un canale privato che non puoi leggere
core-community-channel-permissions-set-above = Questo canale ha permessi impostati al di sopra dei tuoi ruoli, quindi solo chi sta sopra di te può duplicarlo
core-community-channel-made-but-not = Il canale è stato creato, ma non tutto è stato copiato al suo interno: { $error }
core-community-no-room-order-these = Non c'è spazio per ordinarli
core-community-making-channel-private-needs = Per rendere privato un canale, la community deve usare i nuovi ruoli
core-community-only-edit-private-channel = Puoi modificare solo un canale privato che puoi leggere
core-community-channel-public-every-member = Il canale è pubblico: ogni membro lo legge già
core-community-channel-is-public-every-member-already = Il canale è pubblico: ogni membro lo legge già
core-community-not-authorized-manage-channel = Non hai l'autorizzazione per gestire l'accesso a questo canale
core-community-channel-no-permission-less = Il canale non ha un ruolo d'accesso senza permessi da concedere
core-community-channel-public-there-no = Il canale è pubblico: non c'è nessun accesso da revocare
core-community-owner-supreme-cannot-removed = Il proprietario è supremo e non può essere rimosso
core-community-channel-access-role-not = Il ruolo d'accesso di questo canale non è ancora stato applicato: riprova quando il control plane lo fornisce
core-community-we-hold-no-key = Non abbiamo nessuna chiave per questo canale, quindi non possiamo ruotarla
core-community-roster-read-whole-no = Non è stato possibile leggere l'elenco completo, quindi nessun canale è stato ancora ruotato
core-community-the-roster-couldn-t-be-read = Non è stato possibile leggere l'elenco completo, quindi nessun canale è stato ancora ruotato; riprovo al prossimo aggiornamento
core-community-too-many-invite-links = Troppi link d'invito da sincronizzare: prima revocane qualcuno, o lascia che scadano
core-community-private-channel-key-not = La chiave di questo canale privato non è ancora arrivata
core-community-copy-invite-list-read = Non è stato possibile leggere una copia del tuo elenco di inviti, quindi non viene sovrascritta: { $error }
core-community-channel-pins-sealed-under = I messaggi fissati di questo canale sono sigillati con una chiave che non hai; fissarne uno li cancellerebbe
core-community-channel-already-holds-pins = Questo canale ha già { $max } messaggi fissati; rimuovine uno dai fissati prima
core-community-message-not-found-device = Messaggio non trovato nella cronologia di questo dispositivo
core-community-message-wrap-no-longer = Il wrap del messaggio non è più fornito dai relay di questa community
core-community-message-from-key-epoch = Quel messaggio appartiene a un'epoca della chiave che questo dispositivo non ha più
core-community-message-seal-form-cannot = La forma di sigillo di questo messaggio non può essere fissata
core-community-message-proof-did-not = La prova di questo messaggio non è stata verificata
core-community-message-from-root-epoch = Quel messaggio appartiene a un'epoca radice che questo dispositivo non ha più
core-community-no-invite-list-found = Nessun elenco di inviti da cui revocare
core-community-control-plane-read-whole = Non è stato possibile leggere il Control Plane per intero
core-community-invite-expired = Questo invito è scaduto
core-community-invite-link-been-revoked = Questo link d'invito è stato revocato
core-community-invite-bundle-not-found = Pacchetto d'invito non trovato sui relay
core-community-timed-out-here-until = Sei in timeout qui fino a { $time }
core-community-not-authorized-kick-member = Non hai l'autorizzazione per espellere questo membro
core-community-only-time-out-members = Puoi mettere in timeout solo i membri sotto di te, con Metti in timeout i membri
core-community-nickname-hold-line-breaks = Un soprannome non può contenere a capo o caratteri di controllo
core-community-nickname-most-characters = Un soprannome può avere al massimo { $max } caratteri
core-community-change-nickname-here = Non puoi cambiare il tuo soprannome qui
core-community-only-change-nicknames-members = Puoi cambiare solo i soprannomi dei membri sotto di te, con Gestisci soprannomi
core-community-do-not-outrank-member = Non hai un grado superiore a questo membro
core-community-rescuing-stranded-members-requires = Soccorrere i membri rimasti isolati richiede l'autorità di rotazione (proprietario o BAN)
core-community-rescue-requires-split-community = Il soccorso richiede una community divisa (nessuna chiave di controllo posseduta)
core-community-dissolved-accepts-no-new = Questa community è sciolta: non accetta nuove azioni di moderazione
core-community-hide-message-channel = Non puoi nascondere quel messaggio in questo canale
core-community-only-owner-dissolve-community = Solo il proprietario può sciogliere una community
core-community-been-dissolved-cannot-founded = Questa community è stata sciolta; non può essere rifondata
core-community-founding-requires-ban-permission = La rifondazione richiede il permesso BAN e un grado superiore a ogni membro rimosso
core-community-control-plane-too-deep = Il control plane della community è troppo profondo per essere letto per intero in questo momento; la rifondazione è stata fermata perché nessun membro resti indietro.
core-community-do-member = Non puoi farlo a questo membro
core-community-move-them-voice-channel = Spostalo in un canale vocale
core-community-banned-from-community = Sei bannato da questa community
core-community-fragment-would-not-open = Un frammento non si è aperto e potrebbe essere la copia più recente: mi rifiuto di scrivere
core-community-no-relay-we-write = Nessun relay su cui scriviamo ha risposto alla lettura
core-community-hold-fragments-refusing-rewrite = Abbiamo { $count } frammenti su { $total }: mi rifiuto di riscrivere un insieme che non abbiamo letto per intero
core-community-tombstone-published-but-relays = La lapide è stata pubblicata ma non è sui relay
core-community-admin-rights-synced-device = I tuoi diritti di admin non sono ancora sincronizzati su questo dispositivo: riapri la community e riprova
core-community-founded-mid-action-epoch = La community è stata rifondata durante l'azione (epoca { $old } -> { $new }); riprova
core-community-hold-community-staff-write = Non hai la chiave di scrittura dello staff di questa community, quindi non puoi ancora promuovere a staff
core-community-held-staff-write-key = La chiave di scrittura dello staff di questa community è danneggiata; risincronizza prima di promuovere
core-community-only-community-owner-grant = Solo il proprietario della community può concedere @admin
core-community-only-community-owner-revoke = Solo il proprietario della community può revocare @admin
core-community-managing-roles-needs-manage = La gestione dei ruoli richiede il permesso Gestisci ruoli
core-community-role-current-state-could = Non è stato possibile recuperare lo stato attuale di questo ruolo; riprova quando i relay forniscono il control plane
core-community-holds-most-roles = Una community può avere al massimo { $max } ruoli
core-community-there-no-room-beneath = Non c'è spazio sotto il tuo ruolo per uno nuovo; riordina prima i ruoli
core-community-give-role-permissions-hold = Non puoi dare a un ruolo permessi che non hai
core-community-only-edit-roles-beneath = Puoi modificare solo i ruoli sotto il tuo
core-community-role-channel-changed-once = Il canale di un ruolo non può essere cambiato dopo la creazione
core-community-move-permissions-hold = Non puoi spostare "{ $role }": ha permessi che non hai
core-community-still-uses-legacy-roster = Questa community usa ancora l'elenco precedente
core-community-roles-read-try-again = Non è stato possibile leggere i ruoli della community; riprova
core-community-no-room-left-bottom = Non c'è più spazio in fondo; riordina prima i ruoli
core-community-only-move-roles-beneath = Puoi spostare solo ruoli sotto il tuo, in una posizione sotto il tuo
core-community-no-room-between-those-roles-move = Non c'è spazio tra quei ruoli; sposta prima uno dei vicini
core-community-moving-there-would-take = Spostare "{ $role }" lì lo toglierebbe a membri a cui non puoi darlo
core-community-only-delete-roles-beneath = Puoi eliminare solo i ruoli sotto il tuo
core-community-give-everyone-permissions-hold = Non puoi dare a tutti permessi che non hai
core-community-only-channel-permissions-set = Solo i permessi dei canali possono essere impostati per canale
core-community-no-such-channel-category = Canale o categoria inesistente
core-community-owner-holds-every-permission = Il proprietario ha ogni permesso ovunque
core-community-only-set-permissions-hold = Puoi impostare solo permessi che hai, per ruoli e membri sotto di te
core-community-syncing-swaps-permissions-set = La sincronizzazione scambierebbe permessi che non puoi impostare; chiedi a qualcuno che può
core-community-change-who-see-private = Non puoi cambiare chi può vedere questo canale privato: tu stesso non hai accesso.
core-community-device-hold-channel-key = Questo dispositivo non ha la chiave di quel canale
core-community-active-signer-account = Il firmatario attivo non è questo account
core-community-roster-read-whole-no-key-delivered = Non è stato possibile leggere l'elenco completo; nessuna chiave è stata consegnata
core-community-only-owner-moves-community = Solo il proprietario può passare una community ai nuovi ruoli
core-community-already-uses-new-roles = Questa community usa già i nuovi ruoli
core-community-moves-new-roles-most = Una community passa ai nuovi ruoli con al massimo { $max } canali
core-community-too-many-roles-carry = Troppi ruoli da trasferire
core-community-the-control-plane-couldn-t-be = Non è stato possibile leggere il control plane per intero; non è stato cambiato nulla
core-community-member-holds-permissions-their = Questo membro ha permessi che tu non hai, quindi le sue decisioni non possono essere mantenute; chiedi a chi li ha
core-community-member-decided-more-than = Questo membro ha preso più decisioni di quante un record possa contenerne; non è stato cambiato nulla
core-community-member-earlier-record-being = Il record precedente di questo membro non viene fornito; non è stato cambiato nulla, riprova tra poco
core-community-only-owner-sets-owner = Solo il proprietario imposta i ruoli del proprietario
core-community-owner-holds-roles-only = Il proprietario ha ruoli solo con i nuovi ruoli
core-community-only-change-roles-members = Puoi cambiare solo i ruoli dei membri sotto di te
core-community-grant-beneath-own-role = Non puoi assegnare "{ $role }": non è sotto il tuo ruolo
core-community-remove-beneath-own-role = Non puoi rimuovere "{ $role }": non è sotto il tuo ruolo
core-community-member-holds-most-roles = Un membro può avere al massimo { $max } ruoli
core-community-give-opens-access-someone = Non puoi dare { $what }: darebbe accesso a { $channels } a cui tu non hai accesso. Deve farlo qualcuno che ce l'ha, oppure ottieni prima l'accesso.
core-community-member-current-grant-could = Non è stato possibile recuperare l'assegnazione attuale di questo membro; riprova quando i relay forniscono il control plane
core-community-editing-banlist-needs-ban = Modificare la lista dei ban richiede il permesso BAN
core-community-you-do-not-outrank-a-member = Non hai un grado superiore a un membro colpito da questo ban
core-community-private-channel-details-sealed = I dettagli di questo canale privato sono sigillati con una chiave che questo dispositivo non ha
core-community-history-read-full-try = Non è stato possibile leggere la cronologia di questa community per intero; riprova tra un momento

core-move-relay-address = { $address } non è un indirizzo di relay
core-move-community-needs-least-one = Una community ha bisogno di almeno un relay
core-move-community-lists-most-relays = Una community può elencare al massimo { $max } relay
core-move-answer = { $relay } non ha risposto
core-move-account-changed-during-move = L'account è cambiato durante lo spostamento
core-move-accept-which-concord-community = { $relay } non accetta { $what }, di cui una community Concord ha bisogno, quindi non è stato cambiato nulla. Ha risposto: { $error }
core-move-rate-limiting-check-relay = Stava limitando la frequenza del controllo, e un relay che scarta ciò che accetta sotto carico perderebbe i post di questa community quando è molto usato.
core-move-said-saved-test-but = { $relay } ha detto di aver salvato un { $what } di prova ma non lo restituisce, quindi non è stato cambiato nulla.{ $load }
core-move-only-reached-over-device = { $relay } è raggiungibile solo tramite { $kind }, e in questo momento questo dispositivo non usa { $kind }, quindi non è stato possibile controllarlo e non è stato cambiato nulla.
core-move-checking = Controllo di { $relay }
core-move-checking-relays = Controllo di { $count ->
    [one] { $count } relay
    [many] { $count } di relay
   *[other] { $count } relay
}
core-move-copying-message-history-far = Copia della cronologia dei messaggi ({ $count } finora)
core-move-refused-some-message-history = { $relay } ha rifiutato parte della cronologia dei messaggi ({ $error })
core-move-catching-up-anything-posted = Recupero di quanto pubblicato nel frattempo
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } cronologia di canale
    [many] { $count } di cronologie di canale
   *[other] { $count } cronologie di canale
} non è stata letta per intero dai vecchi relay, quindi alcuni vecchi post potrebbero mancare sui nuovi
core-move-reading-community-from-relays = Lettura della community dai suoi relay
core-move-none-relays-could-read = Nessuno dei suoi relay ha potuto essere letto
core-move-read-end = { $relay } non ha potuto essere letto fino in fondo
core-move-read-whole = Non è stato possibile leggerlo per intero
core-move-community-rules-read-full = Non è stato possibile leggere per intero le regole di questa community ({ $error }), quindi non è stato cambiato nulla.
core-move-parts-community-history-read = { $count ->
    [one] { $count } parte
    [many] { $count } di parti
   *[other] { $count } parti
} della cronologia della community non è stata letta per intero dai suoi vecchi relay
core-move-copying-community-structure = Copia della struttura della community
core-move-accept-all-community-events = { $relay } non ha accettato tutti gli eventi della community, quindi non è stato cambiato nulla. Ha risposto: { $error }
core-move-confirming-holds = Verifica che { $relay } lo contenga
core-move-accepted-community-events-but = { $relay } ha accettato gli eventi della community ma non li restituisce tutti, quindi non è stato cambiato nulla.
core-move-announcing-move = Annuncio dello spostamento
core-move-community-no-longer-held = Questa community non è più posseduta
core-move-community-relays-changed-while = I relay della community sono cambiati durante lo spostamento, quindi non è stato annunciato nulla; riprova
core-move-none-current-relays-took = Nessuno dei relay attuali ha preso l'annuncio, quindi i membri non potrebbero venire a sapere dello spostamento e non è stato cambiato nulla ({ $error })
core-move-take-announcement = { $relay } non ha preso l'annuncio ({ $error })
core-move-updating-community-list = Aggiornamento del tuo elenco di community

core-channel-join-calls-channel = Non puoi unirti alle chiamate in questo canale
core-channel-only-channel-writers-post = Solo chi può scrivere in questo canale può pubblicare qui

core-crypto-account-changed-before-write = L'account è cambiato prima di questa scrittura; la sua chiave non è più sbloccata
core-crypto-decryption-failed-wrong-key = Decifrazione non riuscita (chiave sbagliata o dati danneggiati)
core-crypto-account-key-derivation-from = La derivazione della chiave di questo account proviene da una versione più recente di Vector; aggiorna per sbloccarlo
core-crypto-account-key-derivation-record = Il record di derivazione della chiave di questo account è danneggiato
core-crypto-account-encryption-changed-while = La cifratura di questo account è cambiata durante lo sblocco; inserisci di nuovo il PIN
core-crypto-incorrect-password = Password errata
core-crypto-encryption-failed = Cifratura non riuscita: { $error }
core-crypto-file-too-large-encrypt = File troppo grande per essere cifrato come un unico allegato (oltre 64 GiB)
core-crypto-refusing-download-name-outside = Rifiuto un nome di download fuori dalla cartella dei download
core-crypto-file-changed-while-being = Il file è cambiato durante l'invio. Allegalo di nuovo per inviarlo.

core-delete-account-changed-before-deletion = L'account è cambiato prima che l'eliminazione venisse firmata

core-emoji-pack-not-found-any = Pacchetto non trovato su nessun relay
core-emoji-equip-most-packs-remove = Puoi usare al massimo { $max } pacchetti. Rimuovine uno per aggiungerne un altro.
core-emoji-pack-hold-most-emojis = Un pacchetto può contenere al massimo { $max } emoji.
core-emoji-cannot-delete-pack-own = Non puoi eliminare un pacchetto che non è tuo
core-emoji-account-swapped-during-reorder = Account cambiato durante il riordino: annullato

core-send-too-large-send-once = Troppo grande per essere inviato: { $size } una volta cifrato, i relay accettano al massimo 64 KB
core-send-read-file = Impossibile leggere il file: { $error }
core-send-upload-failed = Upload non riuscito:
core-send-upload-failed-error = Upload non riuscito: { $error }
core-send-no-relay-accepted-message = Nessun relay ha accettato il messaggio.
core-send-failed-send-dm-after = Invio del messaggio diretto non riuscito dopo { $max } tentativi (nessun relay ha accettato il gift-wrap)
core-send-invalid-npub = npub non valida: { $error }

core-i2p-service-port-i2p-sam = Il servizio sulla porta { $port } non è un bridge I2P SAM.
core-i2p-sam-port = SAM { $version } sulla porta { $port }
core-i2p-not-answering = Non risponde
core-i2p-building = Costruzione… { $seconds } s
core-i2p-off-i2p-only = Disattivato (Solo I2P)
core-i2p-no-outproxy-answering = Nessun outproxy risponde
core-i2p-through = Tramite { $name }
core-i2p-not-used-yet = Non ancora usato
core-i2p-reach-i2p-router-127 = Impossibile raggiungere il tuo router I2P su 127.0.0.1:{ $port }.
core-i2p-router-open-session = Il tuo router non è riuscito ad aprire una sessione: { $error }
core-i2p-lost-i2p-session-reconnecting = Sessione I2P persa. Riconnessione.
core-i2p-refused-port = Porta { $port } rifiutata ({ $code })
core-i2p-busy = Occupato ({ $code })
core-i2p-router-closed-session = Il router ha chiuso la sessione
core-i2p-router-closed-connection = Il router ha chiuso la connessione
core-i2p-no-router-answered-port = Nessun router ha risposto sulla porta { $port }
core-i2p-found-router-sam = Router trovato. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Nessun router ha risposto su questa porta.
core-i2p-port-sam-bridge = Questa porta non è un bridge SAM.
core-i2p-router-asks-sam-username = Il tuo router richiede un nome utente e una password SAM.
core-i2p-router-turned-down-sam = Il tuo router ha rifiutato il nome utente o la password SAM.
core-i2p-router-sam-too-old = Il SAM del tuo router è troppo vecchio. Vector richiede la versione 3.2 o successiva.
core-i2p-router-speaks-sam-vector = Il tuo router usa SAM { $version }. Vector richiede la versione 3.2 o successiva.
core-i2p-looking = Ricerca…
core-i2p-tunnels = Tunnel
core-i2p-ready = Pronto
core-i2p-waiting = In attesa…

core-image-svg-images-supported-use = Le immagini SVG non sono supportate; usa PNG, JPEG, GIF o WebP
core-image-not-image-vector-read = Non è un'immagine che Vector sa leggere (PNG, JPEG, GIF o WebP)
core-image-read-strip-metadata = Impossibile leggere questo { $format } per rimuoverne i metadati
core-image-x-too-many-pixels = Questa immagine è { $width }x{ $height }: troppi pixel per essere ricodificata
core-image-brought-under-kb = Questa immagine non può essere ridotta sotto { $size } KB
core-image-gif-declares-x-canvas = Questa GIF dichiara un'area di { $width }x{ $height }; massimo 4096x4096

core-inbox-i2p-only-their-inbox = Solo I2P è attivo, quindi i relay della sua casella sono disattivati.
core-inbox-their-inbox-relays-only = I relay della sua casella sono raggiungibili solo tramite { $network }.
core-inbox-none-their-inbox-relays = Nessuno dei relay della sua casella è raggiungibile su questa rete.
core-inbox-i2p-only-vector-find = Solo I2P è attivo, quindi Vector non riesce a trovare i relay della sua casella.
core-inbox-vector-find-their-inbox = Vector non riesce a trovare i relay della sua casella su questa rete.

core-app-dms-no-per-message = I messaggi diretti non hanno scadenza per singolo messaggio
core-app-only-own-author-withdraw = Solo l'autore può ritirare una reazione
core-app-empty-image-file = File immagine vuoto
core-app-no-blossom-servers-configured = Nessun server Blossom configurato
core-app-not-vector-invite-link = Non è un link d'invito di Vector
core-app-community-been-dissolved-invite = Questa community è stata sciolta: l'invito è stato rimosso
core-app-npub-hex-pubkey = { $bot } non è una npub né una chiave pubblica esadecimale
core-app-empty-file = File vuoto
core-app-community-been-dissolved = Questa community è stata sciolta
core-app-reacted-message-not-found = Messaggio a cui si è reagito non trovato
core-app-message-not-found-already = Messaggio non trovato (già eliminato?)
core-app-no-such-channel-community = Nessun canale di questo tipo in questa community
core-app-private-channel-no-key = Questo canale privato non ha ancora una chiave (in attesa della consegna del nuovo codice)
core-app-moderation-tools-require-concord = Gli strumenti di moderazione richiedono una community Concord v2
core-app-policies-require-concord-v2 = Le policy richiedono una community Concord v2
core-app-policy-exceeds-maximum-document = La policy supera la dimensione massima del documento
core-app-none-relays-answered = Nessuno dei tuoi relay ha risposto
core-app-founding-requires-concord-v2 = La rifondazione richiede una community Concord v2
core-app-kicking-requires-concord-v2 = L'espulsione richiede una community Concord v2
core-app-pins-only-available-concord = I messaggi fissati sono disponibili solo nelle community Concord v2
core-app-message-not-pinned = Quel messaggio non è fissato
core-app-pin-carries-no-attachment = Questo messaggio fissato non ha allegati
core-app-roles-need-concord-v2 = I ruoli richiedono una community Concord v2
core-app-new-roles-channel-access = Con i nuovi ruoli, l'accesso ai canali si imposta sul canale
core-app-needs-concord-v2-community = Serve una community Concord v2
core-app-rescuing-requires-concord-v2 = Il soccorso richiede una community Concord v2
core-app-community-image-url-refused = URL dell'immagine della community rifiutato: { $error }
core-app-community-image-too-large = Immagine della community troppo grande
core-app-community-image-failed-integrity = L'immagine della community non ha superato il controllo di integrità
core-app-relay-address = { $relay } non è un indirizzo di relay
core-app-voice-relay-https-address = { $relay }: un relay vocale è un indirizzo https://
core-app-most-voice-relays = Al massimo { $max } relay vocali
core-app-join-leave-messages-go = I messaggi di ingresso e uscita vanno in un canale di chat
core-app-new-members-start-public = I nuovi membri iniziano in un canale di testo pubblico o in un forum
core-app-send-uncompressed-share = { $error }; invialo non compresso per condividerlo così com'è
core-app-invalid-nsec = nsec non valida: { $error }

core-media-file-changed-while-being = Il file è cambiato mentre veniva spostato
core-media-keep-file = Impossibile conservare il file: { $error }

core-net-only-http-urls-allowed = Sono consentiti solo URL HTTP(S)
core-net-private-internal-ip-addresses = Gli indirizzi IP privati/interni non sono consentiti
core-net-local-hostnames-not-allowed = I nomi host locali non sono consentiti
core-net-vector-open-local-proxy = Vector non è riuscito ad aprire il proprio proxy locale.
core-net-network-changed = La rete è cambiata.

core-embed-not-post-article-video = Non è un riferimento a un post, articolo o video
core-embed-not-found-any-relay = Non trovato su nessun relay
core-embed-repost-say-what-reposted = Questa ripubblicazione non dice cosa ha ripubblicato
core-embed-reposted-post-wasn-found = Il post ripubblicato non è stato trovato
core-embed-unsupported-nostr-event-kind = Evento Nostr non supportato (kind { $kind })

core-notify-sent-message = Ha inviato un messaggio
core-notify-sent-you-a-message = Ti ha inviato un messaggio
core-notify-new-message = Nuovo messaggio
core-notify-received-message = Hai ricevuto un messaggio

core-pins-pin-up-chats-unpin = Puoi fissare fino a { $max } chat: rimuovine prima una dai fissati
core-pins-chat-not-pinned = Quella chat non è fissata

core-profile-relays-one-vector-read = Il tuo profilo sui relay non è in un formato che Vector sa leggere, quindi è stato lasciato com'è
core-profile-find-profile-relays = Impossibile trovare il tuo profilo sui tuoi relay
core-profile-read-profile-from-relays = Impossibile leggere il tuo profilo dai tuoi relay

core-rail-arranged-newer-version-vector = Questa barra è stata organizzata da una versione più recente di Vector
core-rail-holds-most-folders = Una barra può contenere al massimo { $max } cartelle
core-rail-no-such-folder = Cartella inesistente
core-rail-no-such-row = Riga inesistente
core-rail-no-such-community = Community inesistente

core-download-file-exceeds-maximum-download = Il file supera la dimensione massima di download
core-download-cancelled = Download annullato
core-download-failed-prepare-download = Preparazione del download non riuscita
core-download-failed-save-download = Salvataggio del download non riuscito

core-expiry-message-already-expired = Quel messaggio è già scaduto

core-signer-network-changed-try-again = La rete è cambiata. Riprova.
core-signer-connected-yet = Il tuo firmatario non è ancora connesso.
core-signer-invalid-bunker-url = URL bunker non valido: { $error }

core-start-pinned = Non può essere fissato
core-start-pins-were-arranged-newer = I tuoi elementi fissati sono stati organizzati da una versione più recente di Vector; aggiorna per modificarli
core-start-holds-up-pins = Start può contenere fino a { $max } elementi fissati

core-sync-archive-full-chats = L'archivio è pieno ({ $max } chat)
core-sync-still-syncing-settings-try = Sincronizzazione delle impostazioni ancora in corso, riprova tra un momento
core-sync-list-full-would-no = Questo elenco è pieno: non entrerebbe più in un solo evento

core-tor-exit-timed-out-reaching = Il nodo di uscita Tor è andato in timeout raggiungendo questo server.
core-tor-timed-out-building-path = Tor è andato in timeout costruendo un percorso. Riprova.
core-tor-server-refused-connection-from = Questo server ha rifiutato la connessione da Tor.
core-tor-no-tor-exit-allows = Nessun nodo di uscita Tor consente questa porta.
core-tor-exit-find-server = Il nodo di uscita Tor non ha trovato questo server.
core-tor-exit-reach-server = Il nodo di uscita Tor non ha potuto raggiungere questo server.
core-tor-server-closed-connection = Questo server ha chiuso la connessione.
core-tor-relays-busy-try-again = I relay Tor sono occupati. Riprova.
core-tor-onion-service-found = Questo servizio onion non è stato trovato.
core-tor-onion-service-online-right = Questo servizio onion non è online in questo momento.
core-tor-reach-onion-service = Impossibile raggiungere questo servizio onion.
core-tor-onion-service-answered-incorrectly = Questo servizio onion ha risposto in modo errato.
core-tor-onion-service-needs-key = Questo servizio onion richiede una chiave che Vector non ha.
core-tor-onion-address-valid = Quell'indirizzo onion non è valido.
core-tor-reach-server = Tor non ha potuto raggiungere questo server.
core-tor-needs-data-directories = Tor ha bisogno delle sue cartelle dati.
core-tor-timed-out-after = Tor è andato in timeout dopo { $seconds } s.
core-tor-closed-connection = Tor ha chiuso la connessione.
core-tor-program-port-tor = Il programma su questa porta non è Tor.
core-tor-refused-vector-connection = Tor ha rifiutato la connessione di Vector.
core-tor-answered-incorrectly = Tor ha risposto in modo errato.
core-tor-exit-policy-refused-connection = La policy di uscita di Tor ha rifiutato questa connessione.
core-tor-exit-reach-server-network = Il nodo di uscita Tor non ha potuto raggiungere la rete di questo server.
core-tor-onion-service-descriptor-invalid = Il descrittore di questo servizio onion non è valido.
core-tor-waiting-tor-port-open = In attesa di Tor sulla porta { $port }. Apri Tor Browser o avvia tor.
core-tor-waiting-tor-open-tor = In attesa di Tor. Apri Tor Browser o avvia tor.
core-tor-vector-built-without-tor = Vector è stato compilato senza la funzionalità `tor`.
core-tor-install-via-brew-install = Installa con `brew install obfs4proxy`.
core-tor-install-via-apt-install = Installa con `apt install obfs4proxy` (o il gestore di pacchetti della tua distro).
core-tor-download-obfs4proxy-exe-from = Scarica `obfs4proxy.exe` da torproject.org e aggiungilo al PATH.
core-tor-obfs4-supported-android-yet = Obfs4 non è ancora supportato su Android.
core-tor-install-obfs4proxy-platform-add = Installa `obfs4proxy` per la tua piattaforma e aggiungilo al PATH.
core-tor-obfs4-bridges-configured-but = Bridge Obfs4 configurati ma `obfs4proxy` (o `lyrebird`) non è stato trovato. { $hint }
core-tor-not-running = Tor non è in esecuzione

core-transfer-code-look-right-number = Quel codice non sembra corretto. È un numero e tre parole, come 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" non è una delle parole del codice. Controlla l'ortografia.
core-transfer-account-no-key-device = Questo account non ha nessuna chiave su questo dispositivo da trasferire
core-transfer-newer-transfer-replaced-one = Un trasferimento più recente ha sostituito questo
core-transfer-no-transfer-running = Nessun trasferimento in corso
core-transfer-codes-match-check-code = I codici non corrispondevano. Controlla il codice e riprova.
core-transfer-another-device-tried-use = Un altro dispositivo ha provato a usare questo codice, quindi il trasferimento si è fermato. Ricomincia con un nuovo codice.
core-transfer-both-devices-signed-new = Entrambi i dispositivi hanno effettuato l'accesso. Sul nuovo dispositivo, scegli Accedi con un altro dispositivo nella schermata di accesso.
core-transfer-neither-device-signed-signed = Nessuno dei due dispositivi ha effettuato l'accesso. Sul dispositivo su cui hai già effettuato l'accesso, apri Impostazioni e scegli Accedi su un altro dispositivo.
core-transfer-other-device-running-different = L'altro dispositivo usa una versione diversa di Vector. Aggiorna entrambi e riprova.
core-transfer-declined-other-device = Il trasferimento è stato rifiutato sull'altro dispositivo.
core-transfer-account-arrive-intact-nothing = L'account non è arrivato integro, quindi non è stato salvato nulla. Riprova.
core-transfer-number-entered-wrong-too = Il numero è stato inserito in modo errato troppe volte. Ricomincia.
core-transfer-something-went-wrong-between = Qualcosa è andato storto tra i dispositivi. Riprova.
core-transfer-both-devices-same-side = Entrambi i dispositivi sono dallo stesso lato del trasferimento. Uno deve aver effettuato l'accesso e l'altro deve essere nuovo.
core-transfer-the-number-was-entered-wrong-too = Il numero è stato inserito in modo errato troppe volte sull'altro dispositivo. Ricomincia.
core-transfer-other-device-stopped-waiting = L'altro dispositivo ha smesso di aspettare. Ricomincia.
core-transfer-cancelled-other-device = Il trasferimento è stato annullato sull'altro dispositivo.
core-transfer-lost-connection-relays-check = Connessione ai relay persa. Controlla la connessione e che l'orologio del dispositivo sia corretto.
core-transfer-nothing-happened-while-transfer = Per un po' non è successo nulla, quindi il trasferimento si è fermato. Ricomincia quando sei pronto.
core-transfer-code-expired-start-again = Il codice è scaduto. Ricomincia per ottenerne uno nuovo.
core-transfer-reach-relays-check-connection = Impossibile raggiungere i relay. Controlla la connessione e riprova.

core-network-valid-server-address = Non è un indirizzo di server valido.
core-network-enter-b32-i2p-address = Inserisci un indirizzo .b32.i2p.
core-network-enter-onion-address = Inserisci un indirizzo .onion.
core-network-addresses-supported-yet = Gli indirizzi { $kind } non sono ancora supportati.
core-network-already-running = Una rete è già in esecuzione.
core-network-add-up-8-outproxies = Puoi aggiungere fino a 8 outproxy.
core-network-enter-name-up-32 = Inserisci un nome di massimo 32 caratteri.
core-network-enter-b32-i2p-i2p = Inserisci un indirizzo .b32.i2p o .i2p.
core-network-outproxy-already-list = Questo outproxy è già nell'elenco.
core-network-keep-one-outproxy-turn = Tieni attivo un outproxy, oppure attiva Solo I2P.
core-network-save-applies-until-vector = Impossibile salvarlo. Vale fino al riavvio di Vector.
core-network-i2p-address = Indirizzo I2P
core-network-vector-still-connecting = Vector si sta ancora connettendo.
core-network-still-connecting = { $network } si sta ancora connettendo.
core-network-cant-reach-tor = Impossibile raggiungere Tor su 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Questo nome I2P non è nella rubrica del tuo router. Usa il suo indirizzo .b32.i2p.
core-network-i2p-address-online-right = Questo indirizzo I2P non è online in questo momento.
core-network-outproxy-reach-server = L'outproxy { $name } non ha potuto raggiungere questo server.
core-network-no-outproxy-here-allows = Nessun outproxy qui consente la porta { $port }.
core-network-timed-out = Timeout scaduto.
core-network-use-wss-ws-i2p = Usa wss://, oppure ws:// per un indirizzo .i2p o .onion.
core-network-relay-url-must-include = L'URL del relay deve includere un host
core-network-server-only-reachable-over = Questo server è raggiungibile solo tramite { $network }.
core-network-vector-reach-addresses-yet = Vector non può ancora raggiungere gli indirizzi { $network }.
core-network-i2p-only-server-off = Solo I2P è attivo, quindi questo server è disattivato.
core-network-i2p-reach-bare-ip = I2P non può raggiungere un indirizzo IP semplice.
core-network-local-addresses-reachable-over = Gli indirizzi locali non sono raggiungibili tramite I2P.
core-network-blocked = Bloccato: { $detail }
core-network-inside = Dentro { $network }
core-network-through = Tramite il suo { $address }
core-network-through-tor = Tramite Tor
core-network-through-outproxy = Tramite l'outproxy { $name }
core-network-through-an-outproxy = Tramite un outproxy
core-network-build-include = Questa versione non include { $network }.
core-network-look-up-i2p-only = Impossibile cercarlo in modalità Solo I2P.
core-network-relay-list = Questo relay non elenca un { $noun }.
core-network-relay-lists = Questo relay elenca un { $noun }.
core-network-checked-serves = Verificato. Serve { $host }.
core-network-address-serve-vector-use = Questo indirizzo non serve { $host }. Vector non lo userà.
core-network-connect-check-address = Connettiti a { $network } per verificare questo indirizzo.
core-network-server-no-yet = Questo server non ha ancora un { $address }.
core-network-cancelled = Annullato.

core-wallpaper-image-too-large-mb = L'immagine è troppo grande ({ $size } MB). Gli sfondi possono pesare al massimo { $max } MB.
core-wallpaper-wallpapers-must-image-files = Gli sfondi devono essere file immagine.
core-wallpaper-svg-too-complex-use = Quell'SVG è troppo complesso per essere usato come sfondo.
core-wallpaper-no-wallpaper-preview-publish = Nessuna anteprima dello sfondo da pubblicare. Scegli prima un'immagine.
core-wallpaper-upload-failed = Upload dello sfondo non riuscito: { $error }
core-wallpaper-send-wallpaper-check-relays = Impossibile inviare lo sfondo. Controlla che i relay che condividi con il tuo contatto siano raggiungibili, poi riprova. ({ $error })
core-wallpaper-download-failed = Download dello sfondo non riuscito: { $error }
core-wallpaper-remove-wallpaper-check-relays = Impossibile rimuovere lo sfondo. Controlla che i relay che condividi con il tuo contatto siano raggiungibili, poi riprova. ({ $error })

core-permission-read-clipboard = Leggere gli appunti
core-permission-write-clipboard = Scrivere negli appunti
core-permission-autoplay-media = Riproduzione automatica
core-permission-screen-capture = Cattura dello schermo
core-permission-midi-devices = Dispositivi MIDI
core-permission-keep-screen = Tenere lo schermo acceso
core-permission-speaker-selection = Scelta dell'altoparlante
core-permission-light-sensor = Sensore di luce
core-permission-access-microphone-voice-chat = Accedere al microfono per chat vocali o registrazioni
core-permission-access-camera-video-calls = Accedere alla fotocamera per videochiamate o foto
core-permission-access-device-location = Accedere alla posizione del dispositivo
core-permission-read-text-from-clipboard = Leggere il testo dai tuoi appunti
core-permission-copy-text-clipboard = Copiare testo negli appunti
core-permission-enter-fullscreen-mode = Passare a schermo intero
core-permission-automatically-play-audio-video = Riprodurre automaticamente audio e video
core-permission-capture-screen-window = Catturare lo schermo o una finestra
core-permission-connect-midi-instruments-controllers = Collegarsi a strumenti e controller MIDI
core-permission-play-video-floating-window = Riprodurre video in una finestra mobile
core-permission-prevent-screen-from-sleeping = Impedire allo schermo di spegnersi
core-permission-choose-which-speaker-use = Scegliere quale altoparlante usare per l'audio
core-permission-detect-device-acceleration-movement = Rilevare accelerazione e movimento del dispositivo
core-permission-detect-device-rotation-orientation = Rilevare rotazione e orientamento del dispositivo
core-permission-access-compass-magnetic-field = Accedere ai dati di bussola e campo magnetico
core-permission-detect-ambient-light-levels = Rilevare la luce ambientale
core-permission-connect-bluetooth-devices = Collegarsi a dispositivi Bluetooth
core-permission-camera = Fotocamera
core-permission-location = Posizione
core-permission-fullscreen = Schermo intero
core-permission-accelerometer = Accelerometro
core-permission-gyroscope = Giroscopio
core-permission-magnetometer = Magnetometro
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Una scheda mantiene il proprio ID app
core-miniapp-only-publisher-edit-listing = Solo chi l'ha pubblicata può modificare questa scheda
core-miniapp-realtime-unavailable = Tempo reale non disponibile: { $error }
core-miniapp-not-community-channel = Non è un canale di community
core-miniapp-invalid-mini-app = Mini App non valida: { $error }
core-miniapp-invalid-manifest-too-large = Manifest non valido: troppo grande
core-miniapp-invalid-manifest = Manifest non valido: { $error }
core-search-prepare-failed = Preparazione della ricerca non riuscita: { $error }
core-search-query-failed = Esecuzione della ricerca non riuscita: { $error }
