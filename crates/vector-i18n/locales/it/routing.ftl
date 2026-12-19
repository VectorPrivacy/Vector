### it: machine-drafted, awaiting review by native speakers.

routing-standard = Standard
routing-in-use = In uso
routing-choose = Scegli come si connette Vector.
routing-missing = Questa versione non include { $network }.
routing-direct-note = Si connette direttamente a relay e server.
routing-connected = Connesso.
routing-bootstrapping-at = Avvio { $percent }%…
routing-bootstrapping = Avvio…
routing-failed = Avvio non riuscito.
routing-starting = Avvio…
routing-connected-inside = Connesso solo all'interno di I2P.
routing-finding-router = Ricerca del tuo router…
routing-building-tunnels = Creazione dei tunnel…
routing-not-in-use = Non in uso.
routing-held-call = Termina la chiamata per cambiare rete.
routing-held-tor = Attendi che Tor finisca di connettersi.
routing-retrying-in = Nuovo tentativo tra { $seconds }s.
routing-retry-now = Riprova ora
routing-retry = Riprova
routing-choose-title = Scegli una rete
routing-tor-title = Instrada il traffico tramite Tor
routing-direct-title = Connessione diretta
routing-route-through = Instrada il traffico tramite { $network }
routing-spoken-connected = { $network } connesso.
routing-spoken-failed = Avvio di { $network } non riuscito.
routing-spoken-connecting = { $network } in connessione.
routing-visit-tor = Visita torproject.org
routing-use = Usa { $network }

routing-tor-external = Usa Tor già in esecuzione
routing-save = Salva
routing-find = Trova
routing-port = Porta
routing-found-tor-browser = Trovato Tor Browser sulla porta { $port }.
routing-found-tor = Trovato Tor sulla porta { $port }.
routing-no-tor = Nessun Tor trovato. Apri Tor Browser o avvia tor.
routing-bridges = Usa bridge
routing-multi-circuit = Multi-circuito
routing-bridges-none = Nessun bridge configurato.
routing-bridges-count = { $count ->
    [one] { $count } bridge configurato
    [many] { $count } di bridge configurati
   *[other] { $count } bridge configurati
}
routing-obfs4-missing = I bridge obfs4 richiedono obfs4proxy installato. Il salvataggio fallirà finché non sarà disponibile.
routing-bridges-hint = Un bridge per riga. Consigliato obfs4 (aggira la DPI). Funziona anche il formato semplice IP:porta fingerprint per i bridge privati.
routing-bridges-get = Ottieni bridge su bridges.torproject.org.
routing-apply-reconnect = Applica e riconnetti
routing-circuit-new-tip = Crea un nuovo circuito
routing-circuit-new = Nuovo
routing-circuits = Circuiti
routing-circuit-active = Circuito attivo
routing-circuits-external = Quel Tor crea i circuiti. Nuovo ne dà uno nuovo a ogni server.
routing-circuits-active = { $count ->
    [one] circuito attivo
    [many] di circuiti attivi
   *[other] circuiti attivi
}
routing-circuits-across = { $hosts ->
    [one] su { $hosts } host. Il circuito di ciascuno è nelle sue info.
    [many] su { $hosts } di relay e server. Il circuito di ciascuno è nelle sue info.
   *[other] su { $hosts } relay e server. Il circuito di ciascuno è nelle sue info.
}
routing-circuit-building = Creazione del circuito…
routing-circuit-failed = Non riuscito: { $error }
routing-circuit-none = Nessun circuito attivo.
routing-hop-guard = Guard
routing-hop-middle = Middle
routing-hop-exit = Exit
routing-hop-onion = Onion
routing-hop-rendezvous = Rendezvous
routing-hop-bridge = { $position } · Bridge

routing-connection = Connessione
routing-test = Prova
routing-router = Router
routing-signs-in-as = Accede come { $user }.
routing-remove = Rimuovi
routing-sam-password = Password SAM
routing-username = Nome utente
routing-password = Password
routing-add-sam-password = Aggiungi password SAM
routing-address = Indirizzo
routing-address-account = i tuoi relay
routing-address-shared = altri server
routing-new-address = Nuovo indirizzo
routing-renew = Rinnova
routing-i2p-only = Solo I2P
routing-stranded = Nessuno dei tuoi relay è su I2P.
routing-open-network = Rete aperta
routing-only-note = Solo server I2P e indirizzi I2P che hai aggiunto.
routing-outproxies = Outproxy
routing-reset = Ripristina
routing-move-up = Sposta su
routing-move-down = Sposta giù
routing-stale = Ultimo noto. I2P non è connesso.
routing-on = Attivo
routing-off = Disattivo
routing-name = Nome
routing-add-outproxy = Aggiungi outproxy
routing-outproxies-max = Puoi aggiungere fino a { $count } outproxy.
routing-foot = Funziona con i2pd o Java I2P con SAM attivato.
routing-health-untried = Non provato
routing-health-resting = In pausa { $minutes }min
routing-health-failing = In errore
routing-health-ok = OK
routing-health-ok-except = OK, tranne la porta { $ports }
routing-health-refuses = Rifiuta la porta { $ports }
routing-health-unreached = Non ancora raggiunto

routing-notice-router-unreachable = Il router I2P non risponde.
routing-notice-sam-refused = Quella porta non è un router I2P.
routing-notice-sam-too-old = Router I2P troppo vecchio per Vector.
routing-notice-sam-auth-required = Il router I2P chiede una password.
routing-notice-sam-auth-failed = Il router I2P ha rifiutato la password.
routing-notice-session-failed = Il router I2P non ha potuto aprire una sessione.
routing-notice-session-lost = Riconnessione a I2P.
routing-notice-tor-failed = Tor non è riuscito a connettersi.
routing-notice-not-starting = { $network } non si avvia.
routing-notice-unnamed-not-starting = La rete non si avvia.
routing-notice-stranded = Solo I2P è attivo e nessuno dei tuoi relay è su I2P.
routing-notice-no-outproxy = Nessun outproxy raggiungibile al momento.

routing-new-address-toast = Nuovo indirizzo I2P in uso.
routing-port-auto = Auto
routing-i2p-only-ask = Attivare Solo I2P?
routing-i2p-only-ask-text = Nessuno dei tuoi relay è su I2P. Attivare comunque Solo I2P?
routing-i2p-only-ask-confirm = Attiva
routing-outproxy-remove-ask = Rimuovere { $name }?
routing-outproxy-remove-text = Vector smette di usare questo outproxy.
routing-outproxies-reset-ask = Usare gli outproxy integrati?
routing-outproxies-reset-own = I tuoi outproxy vengono rimossi.
routing-outproxies-reset-order = Torna l'ordine integrato.
routing-address-copied = Indirizzo copiato
routing-no-router = Nessun router I2P ha risposto sulla porta { $port }.
routing-switch-i2p-ask = Passare a I2P?
routing-switch-i2p-text = { $reason } Passare comunque?
routing-switch = Passa
routing-keep-realtime-ask = Mantenere la sessione della Mini App?
routing-keep-realtime-text = Si connette direttamente, fuori da { $network }.
routing-keep-realtime-end = Terminala per tenere tutto su { $network }.
routing-keep = Mantieni
routing-end = Termina
routing-bridges-add-apply = Aggiungi righe di bridge, poi Applica.
routing-bridges-add-save = Aggiungi righe di bridge, poi Salva.
routing-bridges-enabling = Attivazione dei bridge, riconnessione…
routing-bridges-disabling = Disattivazione dei bridge, riconnessione…
routing-bridges-applying = Applicazione e riconnessione…
routing-bridges-saving = Salvataggio…
routing-bridges-enabled = Bridge attivati. Tor si è riconnesso.
routing-bridges-disabled = Bridge disattivati. Tor si è riconnesso direttamente.
routing-bridges-on = Bridge attivi. Tor si connetterà tramite essi.
routing-bridges-off = Bridge disattivi. Tor si connetterà direttamente.
routing-bridges-saved = Bridge salvati. Tor li userà.
routing-bridges-applied = Bridge applicati. Tor si è riconnesso.
routing-port-range = Inserisci una porta da 1 a 65535.

routing-pref-not-loaded = La preferenza di rete non è caricata.
routing-change-before-login = La rete può essere cambiata qui solo prima di accedere.
routing-finish-signer = Completa o annulla prima la connessione del firmatario.
routing-end-call = Termina la chiamata per cambiare rete.
routing-save-failed = Impossibile salvare la scelta della rete. Vale fino al riavvio di Vector.
routing-alias-needs-network = Usa Tor o I2P per verificare questo indirizzo.
routing-alias-own-relays = Vector li cerca solo per i tuoi relay.
routing-tor-before-login = Tor può essere attivato qui solo prima di accedere.
routing-circuit-timeout = Timeout nella creazione/lettura del circuito (20s)
