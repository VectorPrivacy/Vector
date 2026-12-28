### it: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Upload bloccato: { $server } non ha accettato nulla per { $seconds } s ({ $sent } di { $total } byte inviati)
core-upload-stalled-received-all-bytes = Upload bloccato: { $server } ha ricevuto tutti i { $total } byte ma non ha risposto entro { $seconds } s
core-upload-request-failed = Richiesta di upload non riuscita: { $error }
core-upload-no-upload-attempts-were = Nessun tentativo di upload effettuato
core-upload-accepted-upload-but-blob = { $server } ha accettato l'upload, ma poi il file non si può scaricare
core-upload-no-media-server-configured = Nessun server multimediale configurato.
core-upload-accept-files = { $host } non accetta file di tipo { $kind }.
core-upload-refused-files-before = { $host } ha già rifiutato file da { $size }.
core-upload-today-upload-allowance-used = Hai esaurito il limite di upload di oggi su { $host } ({ $used } di { $limit }). Si rinnova a mezzanotte (UTC).
core-upload-today-s-upload-allowance-on-is = Hai esaurito il limite di upload di oggi su { $host }. Si rinnova a mezzanotte (UTC).
core-upload-storage-full-delete-some = Il tuo spazio su { $host } è pieno ({ $used } di { $limit }). Elimina alcuni file lì, oppure usa un altro server.
core-upload-storage-full = Il tuo spazio su { $host } è pieno.
core-upload-allows-files-up-account = { $host } consente file fino a { $limit } per il tuo account.
core-upload-accept-file-large = { $host } non accetta un file così grande.
core-upload-accept-kind-file = { $host } non accetta questo tipo di file.
core-upload-only-takes-uploads-from = { $host } accetta upload solo da account Vector che già conosce. { $detail }
core-upload-rate-limiting-try-again = Troppe richieste a { $host }; riprova tra { $seconds } s.
core-upload-is-rate-limiting-you-try-again = Troppe richieste a { $host }; riprova tra poco.
core-upload-out-space = { $host } non ha più spazio.
core-upload-blocked-file = { $host } ha bloccato questo file.
core-upload-vector-checking-time-relays = Vector sta verificando l'ora con i tuoi relay; riprova tra un momento.
core-upload-turn-decentralised-clock-settings = Attiva Orologio decentralizzato in Impostazioni, oppure imposta l'orologio di questo dispositivo in modo che si aggiorni automaticamente.
core-upload-rejected-upload-signature-timestamp = { $host } ha rifiutato l'upload per via dell'ora: l'orologio di questo dispositivo potrebbe essere sbagliato.
core-upload-rejected-upload-authorization = { $host } non ha autorizzato l'upload ({ $detail }).
core-upload-hit-internal-error = { $host } ha avuto un errore interno.
core-upload-refused-vector-upload-signature = { $host } ha rifiutato la firma di upload di Vector ({ $detail }).
core-upload-having-trouble-http = { $host } ha dei problemi (HTTP { $status }).
core-upload-request-failed-short = Richiesta di upload non riuscita
core-upload-cancelled = Caricamento annullato
core-upload-stalled = Upload bloccato
core-upload-stopped-accepting-file-mid = { $host } ha smesso di accettare il file a metà.
core-upload-could-not-reached = { $host } non è raggiungibile.
core-upload-altered-file-instead-storing = { $host } ha modificato il file invece di salvarlo così com'era.
core-upload-no-media-server-is-configured-add = Nessun server multimediale configurato. Aggiungine uno in Impostazioni → Rete.
core-upload-no-media-server-accepted = Nessun server multimediale ha accettato il file:
core-upload-i2p-only-media-servers = Solo I2P è attivo, quindi i tuoi server multimediali sono disattivati.
core-upload-take-uploads-from-account = { $host } non accetta upload da questo account.
core-upload-allows-files-up = { $host } consente file fino a { $bytes }.
core-upload-invalid-server-url = URL del server non valido: { $error }
core-upload-clock-slow = Secondo { $host }, l'orologio di questo dispositivo è indietro di circa { $span }. { $hint }
core-upload-clock-fast = Secondo { $host }, l'orologio di questo dispositivo è avanti di circa { $span }. { $hint }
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
core-media-server-url-must-include-host = Nell'URL manca il nome del server
core-media-server-invalid-url = URL non valido: { $error }

core-reaction-message-reached-reaction-limit = Questo messaggio ha raggiunto il limite di reazioni
core-reaction-used-all-new-reactions = Hai usato tutte le tue nuove reazioni su questo messaggio

core-call-calls-not-available = Le chiamate non sono disponibili
core-call-voice-available-platform-yet = La voce non è ancora disponibile su questa piattaforma
core-call-not-available-platform = Non disponibile su questa piattaforma
core-call-not-valid-npub = Questa npub non è valida
core-call-leave-voice-channel-first = Esci prima dal canale vocale
core-call-already-call = Sei già in una chiamata
core-call-no-incoming-call-accept = Nessuna chiamata in arrivo
core-call-no-call = Nessuna chiamata
core-call-they-cannot-receive-video = Non può ricevere video
core-call-their-vector-cannot-play = Il Vector dell'altra persona non può riprodurre il tuo video. Con una versione più recente funziona.
core-call-screen-recording-off-vector = La registrazione schermo è disattivata per Vector nelle Impostazioni di Sistema

core-voice-not-call = Non sei in questa chiamata
core-voice-unavailable = Voce non disponibile: { $error }
core-voice-end-call-first = Termina prima la chiamata in corso
core-voice-channel = Non è un canale vocale
core-voice-channel-key-hasn-arrived = La chiave di questo canale non è ancora arrivata
core-voice-connect-channel = Non puoi connetterti a questo canale
core-voice-share-video-channel = Non puoi condividere video in questo canale
core-voice-not-in-that-call = Non sei in quella chiamata
core-voice-moderator-muted-call = Un moderatore ti ha disattivato il microfono in questa chiamata
core-voice-moderator-deafened-call = Un moderatore ti ha disattivato l'audio in questa chiamata
core-voice-video-ready-call-yet = Il video non è ancora pronto in questa chiamata
core-voice-they-share-video-here = Non può condividere video qui
core-voice-no-such-channel = Canale inesistente

core-preset-one-message = { $count ->
    [one] { $count } corrispondenza
   *[other] { $count } corrispondenze
} in un messaggio
core-preset-window = { $count ->
    [one] { $count } corrispondenza
   *[other] { $count } corrispondenze
} nell'intervallo
core-preset-trips = Scatta a { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } parola nell'elenco. Vale solo come parola intera, a meno che non la metti tra *.
   *[other] { $count } parole nell'elenco. Valgono solo come parole intere, a meno che non le metti tra *.
}
core-preset-link-domains = Domini dei link
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } dominio bloccato
   *[other] { $count } domini bloccati
}, sottodomini inclusi.
core-preset-same-message-repeated = Stesso messaggio ripetuto
core-preset-one-account-posting-same = Un account che pubblica la stessa cosa più volte nell'arco di { $minutes ->
    [one] { $minutes } minuto
    [many] { $minutes } di minuti
   *[other] { $minutes } minuti
}. Maiuscole, punteggiatura e cifre vengono ignorate, quindi cambiarle non serve.
core-preset-one-account-posting-the-same-thing = Un account che pubblica la stessa cosa più volte. Maiuscole, punteggiatura e cifre vengono ignorate, quindi cambiarle non serve.
core-preset-posting-too-fast = Pubblica troppo in fretta
core-preset-one-account-messages-counted = I messaggi di un account in qualsiasi intervallo di { $seconds ->
    [one] { $seconds } secondo
   *[other] { $seconds } secondi
}, qualunque cosa dicano.
core-preset-mass-tagging = Tag di massa
core-preset-how-many-distinct-people = Quante persone DIVERSE vengono taggate in un messaggio. Taggare più volte la stessa vale una volta sola.
core-preset-many-accounts-one-line = Molti account, lo stesso messaggio
core-preset-more-separate-accounts-posting = { $count } o più account diversi pubblicano lo stesso messaggio nello stesso momento. È così che si presenta un raid.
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
core-preset-one-per-line-use = Una per riga. Usa *parola* per trovarla anche dentro parole più lunghe.
core-preset-someone-posts-link-domain = Qualcuno pubblica un link a un dominio del tuo elenco.
core-preset-domains-block = Domini da bloccare
core-preset-one-per-line-matches = Uno per riga. Vale anche per i sottodomini.
core-preset-one-account-posting-same-thing-over-over = Un account che pubblica la stessa cosa più volte nell'arco di mezz'ora. Maiuscole, punteggiatura e cifre vengono ignorate, quindi cambiarle non serve.
core-preset-one-message-naming-crowd = Un messaggio che tagga una folla. Conta le persone diverse, quindi taggarne una venti volte vale uno: fastidioso, ma non è un raid.
core-preset-one-account-posting-faster = Un account che scrive più in fretta di quanto una persona riesca a digitare, qualunque cosa dica. Becca chi fa spam cambiando il testo quel tanto che basta per sembrare sempre diverso.
core-preset-over-how-many-seconds = In quanti secondi
core-preset-span-counts-within-10 = L'intervallo in cui conta. Con 10 becca una raffica; con 60 un flusso prolungato.
core-preset-separate-accounts-posting-same = Account diversi pubblicano lo stesso messaggio nello stesso momento. È così che si presenta un raid.
core-preset-vector-defaults = Regole di Vector
core-preset-raid-detection-running-here = Rilevamento dei raid, già attivo qui. Aprilo per vedere tutte le regole o salvane una tua versione.
core-preset-swarm-fresh-accounts-posting = Uno sciame di account nuovi che pubblica lo stesso messaggio
core-preset-built-anti-raid-policy = Una policy anti-raid integrata: rileva i raid sul nascere e ti avvisa con un elenco di sospetti, così puoi intervenire subito.
core-preset-what-these-rules-do = Cosa fanno queste regole
core-preset-every-rule-runs-here = Tutte le regole attive qui, in ordine.
core-preset-how-much-takes-trip = Quanto ci vuole perché una regola scatti e quanto è affidabile il risultato.
core-preset-scam-links = Link truffa
core-preset-blocks-link-shorteners-redirectors = Blocca i link accorciati e i redirect dietro cui si nascondono le truffe.
core-preset-claim-airdrop-bit-ly = Ritira il tuo airdrop su bit.ly/…
core-preset-only-catches-shorteners-bundled = Intercetta solo gli accorciatori dell'elenco incluso, più i domini che aggiungi.
core-preset-also-block-these-domains = Blocca anche questi domini
core-preset-one-per-line-bundled = Uno per riga. L'elenco di accorciatori incluso è sempre compreso.
core-preset-never-flag-these-domains = Non segnalare mai questi domini
core-preset-own-links-docs-anything = I tuoi link, la documentazione, qualsiasi sito di cui ti fidi.
core-preset-no-spam = Niente spam
core-preset-same-message-over-over = Lo stesso messaggio ripetuto più volte, da un account o da molti.
core-preset-same-pitch-twelve-times = Lo stesso annuncio, dodici volte
core-preset-counts-shapes-not-words = Guarda la forma, non le parole: cambiare maiuscole, punteggiatura o cifre non aiuta chi fa spam.
core-preset-word-filter = Filtro parole
core-preset-any-list-words-choose = Qualsiasi elenco di parole a tua scelta, con eccezioni per canale.
core-preset-spoilers-slurs-scam-phrase = Spoiler, insulti o la classica frase da truffa
core-preset-whole-words-default-filtering = Solo parole intere per impostazione predefinita: filtrare “arte” non tocca “parte”.
core-preset-allowed-these-channels = Consentite in questi canali
core-preset-filter-ignores-these-channels = Il filtro ignora completamente questi canali.
core-preset-mass-tagging-name = Tag di massa
core-preset-one-message-names-crowd = Un messaggio che tagga una folla, non una persona.
core-preset-post-tagging-twelve-people = Un post che tagga dodici persone insieme
core-preset-counts-distinct-people-per = Conta le persone diverse per messaggio: taggarne una venti volte vale uno.
core-preset-announcement-channels-where-tagging = Canali di annunci in cui taggare tutti è proprio lo scopo.
core-preset-rate-limit = Limite di messaggi
core-preset-too-many-messages-too = Troppi messaggi troppo in fretta da un account, qualunque cosa dicano.
core-preset-twelve-messages-ten-seconds = Dodici messaggi in dieci secondi
core-preset-counts-messages-not-content = Conta i messaggi, non il contenuto: chi scrive veloce in un canale vivace potrebbe farla scattare, quindi guarda l'anteprima prima di attivarla.
core-preset-start-from-scratch = Parti da zero
core-preset-empty-policy-name-add = Una policy vuota. Dalle un nome, aggiungi le regole che vuoi e guarda l'anteprima prima di attivarla.
core-preset-whatever-community-actually-needs = Quello che serve davvero a questa community
core-preset-policy-no-rules-catches = Una policy senza regole non intercetta nulla, e l'anteprima te lo dirà.
core-preset-policy-name = Nome della policy
core-preset-what-will-see-list = Quello che vedrai nell'elenco.
core-preset-add-many-like-any = Aggiungine quante vuoi. Basta che ne scatti una.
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
    [one] { $count } corrispondenza
   *[other] { $count } corrispondenze
}
core-preset-then = { $first } e poi { $next }

core-policy-posted-same-message-other = Ha pubblicato lo stesso messaggio di { $count ->
    [one] un altro membro
   *[other] altri { $count } membri
}: “{ $quoted }”
core-policy-joined-burst = Fa parte di un'ondata di { $count } ingressi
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
core-policy-long-standing-member = Membro storico
core-policy-sent-messages = Ha inviato { $count ->
    [one] { $count } messaggio
    [many] { $count } di messaggi
   *[other] { $count } messaggi
} in { $seconds } s

core-raid-community-owner = Proprietario della community
core-raid-holds-role = Ha un ruolo
core-raid-posted-same-message-other = Ha pubblicato lo stesso messaggio di { $count ->
    [one] un altro membro
   *[other] altri { $count } membri
}
core-raid-joined-last-24h = Nella community da meno di 24 ore
core-raid-never-posted = Non ha mai scritto
core-raid-only-message = Solo { $count ->
    [one] { $count } messaggio
    [many] { $count } di messaggi
   *[other] { $count } messaggi
}
core-raid-repeats-one-message = Ripete un solo messaggio
core-raid-long-standing-active-member = Membro storico e attivo
core-raid-varied-conversation-history = Cronologia di conversazioni varia

core-community-svg-supported-community-icons = Gli SVG non sono supportati per icone o banner delle community
core-community-relay-stopped-answering = Il relay ha smesso di rispondere
core-community-still-connecting-wait-moment = { $network } si sta ancora connettendo. Aspetta un momento e riprova.
core-community-none-community-relays-reachable = Nessuno dei relay di questa community è raggiungibile su { $network }.
core-community-no-relay-accepted-event = Nessun relay ha accettato l'evento
core-community-no-relay-accepted-the-event-within = Nessun relay ha accettato l'evento entro { $seconds } s
core-community-only-community-staff-hold = Solo lo staff ha la chiave di scrittura di questa community; chiedi a un admin di assegnarti di nuovo il ruolo
core-community-already-invite-link-labeled = Hai già un link d'invito con l'etichetta “{ $label }”. Scegli un'etichetta diversa.
core-community-needs-permission = { $action } richiede il permesso { $permission }
core-community-category-needs-name = La categoria deve avere un nome
core-community-holds-most-categories = Una community può avere al massimo { $max } categorie
core-community-no-room-another-category = Non c'è posto per altre categorie
core-community-no-room-between-those = Non c'è spazio tra quelle categorie
core-community-no-room-between-those-channels = Non c'è spazio tra quei canali
core-community-category-sets-own-permissions = Questa categoria ha permessi propri, quindi per metterci un canale serve Gestisci ruoli
core-community-duplicate-private-channel-read = Non puoi duplicare un canale privato che non puoi leggere
core-community-channel-permissions-set-above = Questo canale ha permessi impostati al di sopra dei tuoi ruoli, quindi solo chi sta sopra di te può duplicarlo
core-community-channel-made-but-not = Il canale è stato creato, ma non tutto è stato copiato al suo interno: { $error }
core-community-no-room-order-these = Non c'è spazio per ordinarli
core-community-making-channel-private-needs = Per rendere privato un canale, la community deve usare i nuovi ruoli
core-community-only-edit-private-channel = Puoi modificare solo un canale privato che puoi leggere
core-community-turn-view-channel-back = Riattiva «Visualizza canale» per tutti prima di rendere pubblico questo canale
core-community-channel-public-every-member = Il canale è pubblico: ogni membro lo legge già
core-community-channel-is-public-every-member-already = Il canale è pubblico: ogni membro lo legge già
core-community-not-authorized-manage-channel = Non hai il permesso di gestire l'accesso a questo canale
core-community-channel-no-permission-less = Questo canale non ha un ruolo che dia solo accesso
core-community-channel-public-there-no = Il canale è pubblico: non c'è nessun accesso da togliere
core-community-owner-supreme-cannot-removed = Il proprietario non può essere rimosso
core-community-channel-access-role-not = Il ruolo d'accesso di questo canale non è ancora arrivato; riprova quando i relay lo inviano
core-community-we-hold-no-key = Non abbiamo la chiave di questo canale, quindi non possiamo rinnovarla
core-community-roster-read-whole-no = Non è stato possibile leggere l'elenco completo dei membri, quindi non è ancora stata rinnovata la chiave di nessun canale
core-community-the-roster-couldn-t-be-read = Non è stato possibile leggere l'elenco completo dei membri, quindi non è ancora stata rinnovata la chiave di nessun canale; riprovo alla prossima sincronizzazione
core-community-too-many-invite-links = Ci sono troppi link d'invito da sincronizzare: revocane qualcuno o aspetta che scadano
core-community-private-channel-key-not = La chiave di questo canale privato non è ancora arrivata
core-community-copy-invite-list-read = Non è stato possibile leggere una copia del tuo elenco di inviti, quindi non viene sovrascritta: { $error }
core-community-channel-pins-sealed-under = I messaggi fissati di questo canale sono crittografati con una chiave che non hai; se ne fissi uno, gli altri si cancellano
core-community-channel-already-holds-pins = Questo canale ha già { $max } messaggi fissati; prima rimuovine uno
core-dm-already-holds-pins = Questa chat ha già { $max } messaggi fissati. Prima rimuovine uno.
core-community-message-not-found-device = Messaggio non trovato nella cronologia di questo dispositivo
core-community-message-wrap-no-longer = I relay di questa community non conservano più l'originale di questo messaggio
core-community-message-from-key-epoch = Quel messaggio usa una vecchia chiave che questo dispositivo non ha più
core-community-message-seal-form-cannot = I messaggi di questo tipo non si possono fissare
core-community-message-proof-did-not = Non è stato possibile verificare l'autenticità di questo messaggio
core-community-message-from-root-epoch = Quel messaggio usa una vecchia chiave della community che questo dispositivo non ha più
core-community-no-invite-list-found = Nessun invito da revocare
core-community-control-plane-read-whole = Non è stato possibile leggere tutta la configurazione della community
core-community-invite-expired = Questo invito è scaduto
core-community-invite-link-been-revoked = Questo link d'invito è stato revocato
core-community-invite-bundle-not-found = Invito non trovato sui relay
core-community-timed-out-here-until = Sei in timeout qui fino a: { $time }
core-community-not-authorized-kick-member = Non hai il permesso di espellere questo membro
core-community-only-time-out-members = Puoi mettere in timeout solo i membri sotto di te, con il permesso Metti in timeout i membri
core-community-nickname-hold-line-breaks = Un soprannome non può contenere a capo o caratteri di controllo
core-community-nickname-most-characters = Un soprannome può avere al massimo { $max } caratteri
core-community-change-nickname-here = Non puoi cambiare il tuo soprannome qui
core-community-only-change-nicknames-members = Puoi cambiare solo i soprannomi dei membri sotto di te, con il permesso Gestisci soprannomi
core-community-do-not-outrank-member = Non sei al di sopra di questo membro
core-community-rescuing-stranded-members-requires = Per recuperare i membri rimasti indietro bisogna poter rinnovare le chiavi (proprietario o permesso Banna membri)
core-community-rescue-requires-split-community = Questa community non ha bisogno di recupero (manca la chiave di controllo)
core-community-dissolved-accepts-no-new = Questa community è stata sciolta e non accetta più azioni di moderazione
core-community-hide-message-channel = Non puoi nascondere quel messaggio in questo canale
core-community-hide-system-channel = Non puoi nascondere i messaggi di sistema in questo canale
core-community-only-owner-dissolve-community = Solo il proprietario può sciogliere una community
core-community-been-dissolved-cannot-founded = Questa community è stata sciolta; le chiavi non si possono più rinnovare
core-community-founding-requires-ban-permission = Per rinnovare le chiavi della community serve il permesso Banna membri e devi essere al di sopra di tutti i membri rimossi
core-community-control-plane-too-deep = In questo momento non si riesce a leggere tutta la configurazione della community; il rinnovo delle chiavi è stato interrotto per non lasciare fuori nessuno.
core-community-do-member = Non puoi farlo a questo membro
core-community-move-them-voice-channel = Sposta in un canale vocale
core-community-banned-from-community = Sei bannato da questa community
core-community-fragment-would-not-open = Un frammento non si è aperto e potrebbe essere la copia più recente: non verrà scritto nulla
core-community-no-relay-we-write = Nessuno dei relay su cui scriviamo ha risposto
core-community-hold-fragments-refusing-rewrite = Abbiamo solo { $count } frammenti su { $total }; non verrà riscritto nulla finché non ci sono tutti
core-community-tombstone-published-but-relays = L'avviso di scioglimento è stato pubblicato, ma non risulta sui relay
core-community-admin-rights-synced-device = I tuoi diritti di admin non sono ancora sincronizzati su questo dispositivo: riapri la community e riprova
core-community-founded-mid-action-epoch = Le chiavi della community sono state rinnovate durante l'azione (epoca { $old } -> { $new }); riprova
core-community-hold-community-staff-write = Non hai la chiave di scrittura dello staff di questa community, quindi non puoi ancora nominare nessuno nello staff
core-community-held-staff-write-key = La chiave di scrittura dello staff di questa community è danneggiata; risincronizza prima di nominare qualcuno
core-community-only-community-owner-grant = Solo il proprietario della community può dare @admin
core-community-only-community-owner-revoke = Solo il proprietario della community può togliere @admin
core-community-managing-roles-needs-manage = Per gestire i ruoli serve il permesso Gestisci ruoli
core-community-role-current-state-could = Non è stato possibile recuperare lo stato attuale di questo ruolo; riprova quando i relay rispondono
core-community-holds-most-roles = Una community può avere al massimo { $max } ruoli
core-community-there-no-room-beneath = Non c'è spazio sotto il tuo ruolo per uno nuovo; riordina prima i ruoli
core-community-give-role-permissions-hold = Non puoi dare a un ruolo permessi che non hai
core-community-only-edit-roles-beneath = Puoi modificare solo i ruoli sotto il tuo
core-community-role-channel-changed-once = Il canale di un ruolo non si può cambiare dopo la creazione
core-community-move-permissions-hold = Non puoi spostare “{ $role }”: ha permessi che non hai
core-community-still-uses-legacy-roster = Questa community usa ancora il vecchio sistema di ruoli
core-community-roles-read-try-again = Non è stato possibile leggere i ruoli della community; riprova
core-community-no-room-left-bottom = Non c'è più spazio in fondo; riordina prima i ruoli
core-community-only-move-roles-beneath = Puoi spostare solo ruoli sotto il tuo, in una posizione sotto il tuo
core-community-no-room-between-those-roles-move = Non c'è spazio tra quei ruoli; sposta prima uno dei vicini
core-community-moving-there-would-take = Se sposti “{ $role }” lì, lo perderebbero membri a cui non puoi darlo
core-community-only-delete-roles-beneath = Puoi eliminare solo i ruoli sotto il tuo
core-community-give-everyone-permissions-hold = Non puoi dare a tutti permessi che non hai
core-community-only-channel-permissions-set = Solo i permessi dei canali possono essere impostati per canale
core-community-no-such-channel-category = Canale o categoria inesistente
core-community-owner-holds-every-permission = Il proprietario ha ogni permesso ovunque
core-community-only-set-permissions-hold = Puoi impostare solo permessi che hai, per ruoli e membri sotto di te
core-community-syncing-swaps-permissions-set = La sincronizzazione cambierebbe permessi che non puoi impostare; chiedi a qualcuno che può
core-community-change-who-see-private = Non puoi cambiare chi vede questo canale privato, perché non hai accesso nemmeno tu.
core-community-device-hold-channel-key = Questo dispositivo non ha la chiave di quel canale
core-community-active-signer-account = L'app di firma attiva appartiene a un altro account
core-community-roster-read-whole-no-key-delivered = Non è stato possibile leggere l'elenco completo dei membri; nessuna chiave è stata consegnata
core-community-only-owner-moves-community = Solo il proprietario può passare la community ai nuovi ruoli
core-community-already-uses-new-roles = Questa community usa già i nuovi ruoli
core-community-moves-new-roles-most = Per passare ai nuovi ruoli la community può avere al massimo { $max } canali
core-community-too-many-roles-carry = Troppi ruoli da trasferire
core-community-the-control-plane-couldn-t-be = Non è stato possibile leggere tutta la configurazione della community; non è stato cambiato nulla
core-community-member-holds-permissions-their = Questo membro ha permessi che tu non hai, quindi le sue decisioni non possono essere mantenute; chiedi a chi li ha
core-community-member-decided-more-than = Questo membro ha preso più decisioni di quante un record possa contenerne; non è stato cambiato nulla
core-community-member-earlier-record-being = I relay non restituiscono il record precedente di questo membro; non è stato cambiato nulla, riprova tra poco
core-community-only-owner-sets-owner = Solo il proprietario imposta i ruoli del proprietario
core-community-owner-holds-roles-only = Il proprietario può avere ruoli solo se la community usa i nuovi ruoli
core-community-only-change-roles-members = Puoi cambiare solo i ruoli dei membri sotto di te
core-community-grant-beneath-own-role = Non puoi assegnare “{ $role }”: non è sotto il tuo ruolo
core-community-remove-beneath-own-role = Non puoi rimuovere “{ $role }”: non è sotto il tuo ruolo
core-community-member-holds-most-roles = Un membro può avere al massimo { $max } ruoli
core-community-give-opens-access-someone = Non puoi dare { $what }: darebbe accesso a { $channels }, che tu non hai. Fallo fare a chi ha l'accesso, oppure ottienilo prima tu.
core-community-member-current-grant-could = Non è stato possibile recuperare i ruoli attuali di questo membro; riprova quando i relay rispondono
core-community-editing-banlist-needs-ban = Per modificare l'elenco dei ban serve il permesso Banna membri
core-community-you-do-not-outrank-a-member = Non sei al di sopra di uno dei membri che vuoi bannare
core-community-private-channel-details-sealed = I dettagli di questo canale privato sono crittografati con una chiave che questo dispositivo non ha
core-community-history-read-full-try = Non è stato possibile leggere la cronologia di questa community per intero; riprova tra un momento

core-move-relay-address = { $address } non è un indirizzo di relay
core-move-community-needs-least-one = Una community ha bisogno di almeno un relay
core-move-community-lists-most-relays = Una community può avere al massimo { $max } relay
core-move-answer = { $relay } non ha risposto
core-move-account-changed-during-move = L'account è cambiato durante lo spostamento
core-move-accept-which-concord-community = { $relay } non accetta { $what }, indispensabile per una community Concord, quindi non è stato cambiato nulla. Ha risposto: { $error }
core-move-rate-limiting-check-relay = Stava limitando le richieste del controllo, e un relay che perde ciò che accetta quando è sotto carico perderebbe messaggi di questa community nei momenti di maggiore attività.
core-move-said-saved-test-but = { $relay } ha detto di aver salvato una prova ({ $what }) ma non la restituisce, quindi non è stato cambiato nulla.{ $load }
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
core-move-channel-histories-read-whole = Non è stato possibile leggere per intero { $count ->
    [one] { $count } cronologia di canale
   *[other] { $count } cronologie di canale
} dai vecchi relay, quindi sui nuovi potrebbe mancare qualche vecchio messaggio
core-move-reading-community-from-relays = Lettura della community dai suoi relay
core-move-none-relays-could-read = Non è stato possibile leggere nessuno dei suoi relay
core-move-read-end = Non è stato possibile leggere { $relay } fino in fondo
core-move-read-whole = Non è stato possibile leggerlo per intero
core-move-community-rules-read-full = Non è stato possibile leggere per intero le regole di questa community ({ $error }), quindi non è stato cambiato nulla.
core-move-parts-community-history-read = Non è stato possibile leggere per intero { $count ->
    [one] { $count } parte
   *[other] { $count } parti
} della cronologia della community dai vecchi relay
core-move-copying-community-structure = Copia della struttura della community
core-move-accept-all-community-events = { $relay } non ha accettato tutti gli eventi della community, quindi non è stato cambiato nulla. Ha risposto: { $error }
core-move-confirming-holds = Verifica che { $relay } abbia tutto
core-move-accepted-community-events-but = { $relay } ha accettato gli eventi della community ma non li restituisce tutti, quindi non è stato cambiato nulla.
core-move-announcing-move = Annuncio dello spostamento
core-move-community-no-longer-held = Questa community non è più su questo dispositivo
core-move-community-relays-changed-while = I relay della community sono cambiati durante lo spostamento, quindi non è stato annunciato nulla; riprova
core-move-none-current-relays-took = Nessuno dei relay attuali ha accettato l'annuncio, quindi i membri non saprebbero dello spostamento; non è stato cambiato nulla ({ $error })
core-move-take-announcement = { $relay } non ha accettato l'annuncio ({ $error })
core-move-updating-community-list = Aggiornamento del tuo elenco di community

core-channel-join-calls-channel = Non puoi unirti alle chiamate in questo canale
core-channel-only-channel-writers-post = Può pubblicare qui solo chi ha il permesso di scrivere in questo canale

core-crypto-account-changed-before-write = L'account è cambiato prima di questo salvataggio; la sua chiave non è più sbloccata
core-crypto-decryption-failed-wrong-key = Decrittografia non riuscita (chiave sbagliata o dati danneggiati)
core-crypto-account-key-derivation-from = La chiave di questo account è stata creata da una versione più recente di Vector; aggiorna per sbloccarlo
core-crypto-account-key-derivation-record = I dati di sblocco di questo account sono danneggiati
core-crypto-account-encryption-changed-while = La crittografia di questo account è cambiata durante lo sblocco; inserisci di nuovo il PIN
core-crypto-incorrect-password = Password errata
core-crypto-encryption-failed = Cifratura non riuscita: { $error }
core-crypto-file-too-large-encrypt = File troppo grande per essere cifrato come un unico allegato (oltre 64 GiB)
core-crypto-refusing-download-name-outside = Rifiutato un nome di file che puntava fuori dalla cartella dei download
core-crypto-file-changed-while-being = Il file è cambiato durante l'invio. Allegalo di nuovo per inviarlo.

core-delete-account-changed-before-deletion = L'account è cambiato prima che l'eliminazione venisse firmata

core-emoji-pack-not-found-any = Pacchetto non trovato su nessun relay
core-emoji-equip-most-packs-remove = Puoi usare al massimo { $max } pacchetti. Rimuovine uno per aggiungerne un altro.
core-emoji-pack-hold-most-emojis = Un pacchetto può contenere al massimo { $max } emoji.
core-emoji-cannot-delete-pack-own = Non puoi eliminare un pacchetto che non è tuo
core-emoji-account-swapped-during-reorder = Account cambiato durante il riordino: annullato

core-send-too-large-send-once = Troppo grande per essere inviato: { $size } una volta cifrato, i relay accettano al massimo 64 KB
core-send-read-file = Impossibile leggere il file: { $error }
core-send-upload-failed = Caricamento non riuscito
core-send-upload-failed-error = Caricamento non riuscito: { $error }
core-send-no-relay-accepted-message = Nessun relay ha accettato il messaggio.
core-send-failed-send-dm-after = Invio del messaggio diretto non riuscito dopo { $max } tentativi (nessun relay l'ha accettato)
core-send-invalid-npub = npub non valida: { $error }

core-i2p-service-port-i2p-sam = Il servizio sulla porta { $port } non è un bridge I2P SAM.
core-i2p-sam-port = SAM { $version } sulla porta { $port }
core-i2p-not-answering = Non risponde
core-i2p-building = Costruzione… { $seconds } s
core-i2p-off-i2p-only = Disattivato (Solo I2P)
core-i2p-no-outproxy-answering = Nessun outproxy risponde
core-i2p-through = Tramite { $name }
core-i2p-not-used-yet = Non ancora usato
core-i2p-reach-i2p-router-127 = Router I2P non trovato su 127.0.0.1:{ $port }.
core-i2p-router-open-session = Il tuo router non è riuscito ad aprire una sessione: { $error }
core-i2p-lost-i2p-session-reconnecting = Sessione I2P persa. Riconnessione in corso.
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
core-image-gif-declares-x-canvas = Questa GIF è { $width }x{ $height }; il massimo è 4096x4096

core-inbox-i2p-only-their-inbox = Solo I2P è attivo, quindi i suoi relay di posta in arrivo sono disattivati.
core-inbox-their-inbox-relays-only = I suoi relay di posta in arrivo sono raggiungibili solo tramite { $network }.
core-inbox-none-their-inbox-relays = Nessuno dei suoi relay di posta in arrivo è raggiungibile su questa rete.
core-inbox-i2p-only-vector-find = Solo I2P è attivo, quindi Vector non riesce a trovare i suoi relay di posta in arrivo.
core-inbox-vector-find-their-inbox = Vector non riesce a trovare i suoi relay di posta in arrivo su questa rete.

core-app-dms-no-per-message = I messaggi diretti non possono avere una scadenza singola
core-app-only-own-author-withdraw = Una reazione può essere tolta solo da chi l'ha messa
core-app-empty-image-file = File immagine vuoto
core-app-no-blossom-servers-configured = Nessun server Blossom configurato
core-app-not-vector-invite-link = Non è un link d'invito di Vector
core-app-community-been-dissolved-invite = Questa community è stata sciolta e l'invito è stato rimosso
core-app-npub-hex-pubkey = { $bot } non è una npub né una chiave pubblica esadecimale
core-app-empty-file = File vuoto
core-app-community-been-dissolved = Questa community è stata sciolta
core-app-reacted-message-not-found = Il messaggio a cui hai reagito non è stato trovato
core-app-message-not-found-already = Messaggio non trovato (già eliminato?)
core-app-no-such-channel-community = Questo canale non esiste in questa community
core-app-private-channel-no-key = Questo canale privato non ha ancora una chiave (in attesa di quella nuova)
core-app-moderation-tools-require-concord = Gli strumenti di moderazione funzionano solo in una community Concord v2
core-app-policies-require-concord-v2 = Le policy funzionano solo in una community Concord v2
core-app-policy-exceeds-maximum-document = La policy è troppo grande
core-app-none-relays-answered = Nessuno dei tuoi relay ha risposto
core-app-founding-requires-concord-v2 = Per rinnovare le chiavi serve una community Concord v2
core-app-kicking-requires-concord-v2 = Per espellere serve una community Concord v2
core-app-pins-only-available-concord = I messaggi fissati sono disponibili solo nelle community Concord v2
core-app-message-not-pinned = Quel messaggio non è fissato
core-app-pin-carries-no-attachment = Questo messaggio fissato non ha allegati
core-app-roles-need-concord-v2 = I ruoli richiedono una community Concord v2
core-app-new-roles-channel-access = Con i nuovi ruoli, l'accesso ai canali si imposta sul canale
core-app-needs-concord-v2-community = Serve una community Concord v2
core-app-rescuing-requires-concord-v2 = Per recuperare i membri serve una community Concord v2
core-app-community-image-url-refused = URL dell'immagine della community rifiutato: { $error }
core-app-community-image-too-large = Immagine della community troppo grande
core-app-community-image-failed-integrity = L'immagine della community è danneggiata o è stata modificata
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

core-pins-pin-up-chats-unpin = Puoi fissare fino a { $max } chat: prima rimuovine una dai fissati
core-pins-chat-not-pinned = Quella chat non è fissata in alto

core-profile-relays-one-vector-read = Vector non riesce a leggere il profilo che hai sui relay, quindi lo ha lasciato com'era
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
core-signer-connected-yet = La tua app di firma non è ancora connessa.
core-signer-invalid-bunker-url = URL bunker non valido: { $error }

core-start-pinned = Non può essere fissato
core-start-pins-were-arranged-newer = I tuoi elementi fissati sono stati organizzati da una versione più recente di Vector; aggiorna per modificarli
core-start-holds-up-pins = Start può contenere fino a { $max } elementi fissati

core-sync-archive-full-chats = L'archivio è pieno ({ $max } chat)
core-sync-still-syncing-settings-try = Sincronizzazione delle impostazioni ancora in corso, riprova tra un momento
core-sync-list-full-would-no = Questo elenco è pieno

core-tor-exit-timed-out-reaching = Il nodo di uscita Tor ci ha messo troppo a raggiungere questo server.
core-tor-timed-out-building-path = Tor ci ha messo troppo a creare un circuito. Riprova.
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
core-tor-timed-out-after = Tor non ha risposto entro { $seconds } s.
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

core-transfer-code-look-right-number = Quel codice non sembra corretto. È formato da un numero e tre parole, come 7-orbit-lemon-stage.
core-transfer-one-code-words-check = “{ $word }” non è una delle parole del codice. Controlla l'ortografia.
core-transfer-account-no-key-device = Questo account non ha su questo dispositivo nessuna chiave da trasferire
core-transfer-newer-transfer-replaced-one = Un trasferimento più recente ha sostituito questo
core-transfer-no-transfer-running = Nessun trasferimento in corso
core-transfer-codes-match-check-code = I codici non corrispondevano. Controlla il codice e riprova.
core-transfer-another-device-tried-use = Un altro dispositivo ha provato a usare questo codice, quindi il trasferimento si è fermato. Ricomincia con un nuovo codice.
core-transfer-both-devices-signed-new = Entrambi i dispositivi hanno effettuato l'accesso. Sul nuovo dispositivo, scegli Accedi con un altro dispositivo nella schermata di accesso.
core-transfer-neither-device-signed-signed = Nessuno dei due dispositivi ha effettuato l'accesso. Su quello che usi già con il tuo account, apri Impostazioni e scegli Accedi su un altro dispositivo.
core-transfer-other-device-running-different = L'altro dispositivo usa una versione diversa di Vector. Aggiorna entrambi e riprova.
core-transfer-declined-other-device = Il trasferimento è stato rifiutato sull'altro dispositivo.
core-transfer-account-arrive-intact-nothing = L'account non è arrivato completo, quindi non è stato salvato nulla. Riprova.
core-transfer-number-entered-wrong-too = Il numero è stato inserito male troppe volte. Ricomincia.
core-transfer-something-went-wrong-between = Qualcosa è andato storto tra i dispositivi. Riprova.
core-transfer-both-devices-same-side = I due dispositivi stanno facendo la stessa cosa. Uno deve aver già effettuato l'accesso, l'altro deve essere quello nuovo.
core-transfer-the-number-was-entered-wrong-too = Il numero è stato inserito male troppe volte sull'altro dispositivo. Ricomincia.
core-transfer-other-device-stopped-waiting = L'altro dispositivo ha smesso di aspettare. Ricomincia.
core-transfer-cancelled-other-device = Il trasferimento è stato annullato sull'altro dispositivo.
core-transfer-lost-connection-relays-check = Connessione ai relay persa. Controlla la connessione e che l'orologio del dispositivo sia corretto.
core-transfer-nothing-happened-while-transfer = Per un po' non è successo nulla, quindi il trasferimento si è fermato. Ricomincia quando vuoi.
core-transfer-code-expired-start-again = Il codice è scaduto. Ricomincia per ottenerne uno nuovo.
core-transfer-reach-relays-check-connection = Impossibile raggiungere i relay. Controlla la connessione e riprova.

core-network-valid-server-address = Non è un indirizzo di server valido.
core-network-enter-b32-i2p-address = Inserisci un indirizzo .b32.i2p.
core-network-enter-onion-address = Inserisci un indirizzo .onion.
core-network-addresses-supported-yet = Gli indirizzi { $kind } non sono ancora supportati.
core-network-already-running = C'è già una rete attiva.
core-network-add-up-8-outproxies = Puoi aggiungere fino a 8 outproxy.
core-network-enter-name-up-32 = Inserisci un nome di massimo 32 caratteri.
core-network-enter-b32-i2p-i2p = Inserisci un indirizzo .b32.i2p o .i2p.
core-network-outproxy-already-list = Questo outproxy è già nell'elenco.
core-network-keep-one-outproxy-turn = Tieni attivo un outproxy, oppure attiva Solo I2P.
core-network-save-applies-until-vector = Impossibile salvarlo. Vale fino al riavvio di Vector.
core-network-vector-still-connecting = Vector si sta ancora connettendo.
core-network-still-connecting = { $network } si sta ancora connettendo.
core-network-cant-reach-tor = Impossibile raggiungere Tor su 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Questo nome I2P non è nella rubrica del tuo router. Usa il suo indirizzo .b32.i2p.
core-network-i2p-address-online-right = Questo indirizzo I2P non è online in questo momento.
core-network-outproxy-reach-server = L'outproxy { $name } non ha potuto raggiungere questo server.
core-network-no-outproxy-here-allows = Nessun outproxy qui consente la porta { $port }.
core-network-timed-out = Tempo scaduto.
core-network-use-wss-ws-i2p = Usa wss://, oppure ws:// per un indirizzo .i2p o .onion.
core-network-relay-url-must-include = Nell'URL del relay manca il nome del server
core-network-server-only-reachable-over = Questo server è raggiungibile solo tramite { $network }.
core-network-vector-reach-addresses-yet = Vector non può ancora raggiungere gli indirizzi { $network }.
core-network-i2p-only-server-off = Solo I2P è attivo, quindi questo server è disattivato.
core-network-i2p-reach-bare-ip = I2P non può raggiungere un indirizzo IP.
core-network-local-addresses-reachable-over = Gli indirizzi locali non sono raggiungibili tramite I2P.
core-network-blocked = Bloccato: { $detail }
core-network-inside = Dentro { $network }
core-network-through-onion-address = Tramite il suo indirizzo onion
core-network-through-i2p-address = Tramite il suo indirizzo I2P
core-network-through-tor = Tramite Tor
core-network-through-outproxy = Tramite l'outproxy { $name }
core-network-through-an-outproxy = Tramite un outproxy
core-network-build-include = Questa versione non include { $network }.
core-network-look-up-i2p-only = Impossibile cercarlo in modalità Solo I2P.
core-network-relay-no-onion-address = Questo relay non indica un indirizzo onion.
core-network-relay-no-i2p-address = Questo relay non indica un indirizzo I2P.
core-network-relay-onion-address = Questo relay indica un indirizzo onion.
core-network-relay-i2p-address = Questo relay indica un indirizzo I2P.
core-network-checked-serves = Verificato. Porta a { $host }.
core-network-address-serve-vector-use = Questo indirizzo non porta a { $host }. Vector non lo userà.
core-network-connect-check-address = Connettiti a { $network } per verificare questo indirizzo.
core-network-server-no-onion-address = Questo server non ha ancora un indirizzo onion.
core-network-server-no-i2p-address = Questo server non ha ancora un indirizzo I2P.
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
core-signer-not-answering = L'app di firma non risponde. Controlla che sia aperta e online.
core-signer-undecided = L'app di firma non ha ricevuto risposta in tempo. Approva lì la richiesta, poi riprova.
core-signer-relays-unreachable = Impossibile raggiungere i relay dell'app di firma. Controlla la connessione.
core-signer-declined = L'app di firma ha rifiutato.
core-signer-dismissed = L'app di firma è stata chiusa prima di rispondere.
core-signer-needs-foreground = L'app di firma richiede la tua approvazione. Apri Vector e riprova.
core-signer-missing = L'app di firma non è più installata. Reinstallala, poi riprova.
