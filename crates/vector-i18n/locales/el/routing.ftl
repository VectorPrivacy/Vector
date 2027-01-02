### el: machine-drafted, awaiting review by native speakers.

routing-standard = Τυπική

routing-in-use = Σε χρήση

routing-choose = Διάλεξε πώς συνδέεται το Vector.

routing-missing = Αυτή η έκδοση δεν υποστηρίζει { $network }

routing-direct-note = Συνδέεται απευθείας σε relay και διακομιστές.

routing-connected = Συνδέθηκε.

routing-bootstrapping-at = Εκκίνηση { $percent }%…

routing-bootstrapping = Εκκίνηση…

routing-failed = Δεν ξεκίνησε.

routing-starting = Εκκίνηση…

routing-connected-inside = Συνδέθηκε, μόνο μέσα στο I2P.

routing-finding-router = Αναζήτηση του δρομολογητή σου…

routing-building-tunnels = Δημιουργία σηράγγων…

routing-not-in-use = Δεν χρησιμοποιείται.

routing-held-call = Τερμάτισε την κλήση για να αλλάξεις δίκτυο.

routing-held-tor = Περίμενε να ολοκληρωθεί η σύνδεση του Tor.

routing-retrying-in = Νέα προσπάθεια σε { $seconds } δ.

routing-retry-now = Νέα προσπάθεια τώρα

routing-retry = Νέα προσπάθεια

routing-choose-title = Επιλογή δικτύου

routing-tor-title = Σύνδεση μέσω Tor

routing-direct-title = Απευθείας σύνδεση

routing-route-through = Σύνδεση μέσω { $network }

routing-spoken-connected = Το { $network } συνδέθηκε.

routing-spoken-failed = Το { $network } δεν ξεκίνησε.

routing-spoken-connecting = Το { $network } συνδέεται.

routing-visit-tor = Άνοιγμα του torproject.org

routing-use = Χρήση { $network }

routing-tor-external = Χρήση του Tor που ήδη τρέχει

routing-save = Αποθήκευση

routing-find = Εύρεση

routing-port = Θύρα

routing-found-tor-browser = Βρέθηκε Tor Browser στη θύρα { $port }.

routing-found-tor = Βρέθηκε Tor στη θύρα { $port }.

routing-no-tor = Δεν βρέθηκε Tor. Άνοιξε το Tor Browser ή ξεκίνα το tor.

routing-bridges = Χρήση γεφυρών

routing-multi-circuit = Πολλαπλά κυκλώματα

routing-bridges-none = Δεν έχεις ορίσει γέφυρες.

routing-bridges-count = { $count ->
    [one] Έχεις ορίσει { $count } γέφυρα
   *[other] Έχεις ορίσει { $count } γέφυρες
}

routing-obfs4-missing = Οι γέφυρες obfs4 χρειάζονται το obfs4proxy. Μέχρι να το εγκαταστήσεις, η αποθήκευση θα αποτυγχάνει.

routing-bridges-hint = Μία γέφυρα ανά γραμμή. Προτείνεται το obfs4 (περνάει το DPI). Για ιδιωτικές γέφυρες δουλεύει και το απλό IP:θύρα με fingerprint.

routing-bridges-get = Βρες γέφυρες στο bridges.torproject.org.

routing-apply-reconnect = Εφαρμογή και επανασύνδεση

routing-circuit-new-tip = Δημιουργία νέου κυκλώματος

routing-circuit-new = Νέο

routing-circuits = Κυκλώματα

routing-circuit-active = Ενεργό κύκλωμα

routing-circuits-external = Τα κυκλώματα τα φτιάχνει εκείνο το Tor. Με το «Νέο», κάθε διακομιστής παίρνει καινούργιο.

routing-circuits-active = { $count ->
    [one] ενεργό κύκλωμα
   *[other] ενεργά κυκλώματα
}

routing-circuits-across = { $hosts ->
    [one] σε { $hosts } διακομιστή. Το κύκλωμα του καθενός φαίνεται στις πληροφορίες του.
   *[other] σε { $hosts } relay και διακομιστές. Το κύκλωμα του καθενός φαίνεται στις πληροφορίες του.
}

routing-circuit-building = Δημιουργία κυκλώματος…

routing-circuit-failed = Απέτυχε: { $error }

routing-circuit-none = Δεν υπάρχει ενεργό κύκλωμα.

routing-hop-guard = Guard

routing-hop-middle = Middle

routing-hop-exit = Exit

routing-hop-onion = Onion

routing-hop-rendezvous = Rendezvous

routing-hop-bridge = { $position } · Γέφυρα

routing-connection = Σύνδεση

routing-test = Δοκιμή

routing-router = Δρομολογητής

routing-signs-in-as = Συνδέεται ως { $user }.

routing-remove = Αφαίρεση

routing-sam-password = Κωδικός SAM

routing-username = Όνομα χρήστη

routing-password = Κωδικός

routing-add-sam-password = Προσθήκη κωδικού SAM

routing-address = Διεύθυνση

routing-address-account = τα relay σου

routing-address-shared = άλλοι διακομιστές

routing-new-address = Νέα διεύθυνση

routing-renew = Ανανέωση

routing-i2p-only = Μόνο I2P

routing-stranded = Κανένα relay σου δεν είναι στο I2P.

routing-open-network = Ανοιχτό δίκτυο

routing-only-note = Μόνο διακομιστές I2P και όσες διευθύνσεις I2P έχεις προσθέσει.

routing-outproxies = Outproxy

routing-reset = Επαναφορά

routing-move-up = Μετακίνηση πάνω

routing-move-down = Μετακίνηση κάτω

routing-stale = Τελευταία γνωστή. Το I2P δεν είναι συνδεδεμένο.

routing-on = Ενεργό

routing-off = Ανενεργό

routing-name = Όνομα

routing-add-outproxy = Προσθήκη outproxy

routing-outproxies-max = Μπορείς να προσθέσεις έως { $count } outproxy.

routing-foot = Δουλεύει με i2pd ή Java I2P, με ενεργό το SAM.

routing-health-untried = Δεν δοκιμάστηκε

routing-health-resting = Σε παύση για { $minutes } λ.

routing-health-failing = Αποτυγχάνει

routing-health-ok = OK

routing-health-ok-except = OK, όχι η θύρα { $ports }

routing-health-refuses = Δεν δέχεται τη θύρα { $ports }

routing-health-unreached = Δεν έγινε ακόμη επαφή

routing-notice-router-unreachable = Ο δρομολογητής I2P δεν απαντά.

routing-notice-sam-refused = Σε αυτή τη θύρα δεν υπάρχει δρομολογητής I2P.

routing-notice-sam-too-old = Ο δρομολογητής I2P είναι πολύ παλιός για το Vector.

routing-notice-sam-auth-required = Ο δρομολογητής I2P ζητά κωδικό.

routing-notice-sam-auth-failed = Ο δρομολογητής I2P δεν δέχτηκε τον κωδικό.

routing-notice-session-failed = Ο δρομολογητής I2P δεν άνοιξε συνεδρία.

routing-notice-session-lost = Επανασύνδεση στο I2P.

routing-notice-tor-failed = Το Tor δεν συνδέθηκε.

routing-notice-not-starting = Το { $network } δεν ξεκινά.

routing-notice-unnamed-not-starting = Το δίκτυο δεν ξεκινά.

routing-notice-stranded = Το «Μόνο I2P» είναι ενεργό και κανένα relay σου δεν είναι στο I2P.

routing-notice-no-outproxy = Κανένα outproxy δεν απαντά αυτή τη στιγμή.

routing-new-address-toast = Χρησιμοποιείται νέα διεύθυνση I2P.

routing-port-auto = Αυτόματα

routing-i2p-only-ask = Ενεργοποίηση του «Μόνο I2P»;

routing-i2p-only-ask-text = Κανένα relay σου δεν είναι στο I2P. Να ενεργοποιηθεί το «Μόνο I2P» ούτως ή άλλως;

routing-i2p-only-ask-confirm = Ενεργοποίηση

routing-outproxy-remove-ask = Αφαίρεση: { $name };

routing-outproxy-remove-text = Το Vector θα σταματήσει να χρησιμοποιεί αυτό το outproxy.

routing-outproxies-reset-ask = Χρήση των έτοιμων outproxy;

routing-outproxies-reset-own = Τα δικά σου outproxy θα αφαιρεθούν.

routing-outproxies-reset-order = Θα επιστρέψει η αρχική σειρά.

routing-address-copied = Η διεύθυνση αντιγράφηκε

routing-no-router = Κανένας δρομολογητής I2P δεν απάντησε στη θύρα { $port }.

routing-switch-i2p-ask = Αλλαγή σε I2P;

routing-switch-i2p-text = { $reason } Αλλαγή ούτως ή άλλως;

routing-switch = Αλλαγή

routing-keep-realtime-ask = Να μείνει ανοιχτό το Mini App;

routing-keep-realtime-text = Συνδέεται απευθείας, έξω από το { $network }.

routing-keep-realtime-end = Κλείσ' το για να περνούν όλα από το { $network }.

routing-keep = Να μείνει

routing-end = Τερματισμός

routing-bridges-add-apply = Πρόσθεσε γέφυρες και μετά πάτησε «Εφαρμογή».

routing-bridges-add-save = Πρόσθεσε γέφυρες και μετά πάτησε «Αποθήκευση».

routing-bridges-enabling = Ενεργοποίηση γεφυρών, επανασύνδεση…

routing-bridges-disabling = Απενεργοποίηση γεφυρών, επανασύνδεση…

routing-bridges-applying = Εφαρμογή και επανασύνδεση…

routing-bridges-saving = Αποθήκευση…

routing-bridges-enabled = Οι γέφυρες ενεργοποιήθηκαν. Το Tor επανασυνδέθηκε.

routing-bridges-disabled = Οι γέφυρες απενεργοποιήθηκαν. Το Tor επανασυνδέθηκε απευθείας.

routing-bridges-on = Οι γέφυρες είναι ενεργές. Το Tor θα συνδεθεί μέσω αυτών.

routing-bridges-off = Οι γέφυρες είναι ανενεργές. Το Tor θα συνδεθεί απευθείας.

routing-bridges-saved = Οι γέφυρες αποθηκεύτηκαν. Το Tor θα τις χρησιμοποιήσει.

routing-bridges-applied = Οι γέφυρες εφαρμόστηκαν. Το Tor επανασυνδέθηκε.

routing-port-range = Γράψε μια θύρα από 1 έως 65535.

routing-pref-not-loaded = Η επιλογή δικτύου δεν έχει φορτωθεί ακόμη.

routing-change-before-login = Εδώ το δίκτυο αλλάζει μόνο πριν συνδεθείς.

routing-finish-signer = Ολοκλήρωσε ή ακύρωσε πρώτα τη σύνδεση με την εφαρμογή υπογραφής.

routing-end-call = Τερμάτισε την κλήση για να αλλάξεις δίκτυο.

routing-save-failed = Η επιλογή δικτύου δεν αποθηκεύτηκε. Θα ισχύει μέχρι να κλείσει το Vector.

routing-alias-needs-network = Χρησιμοποίησε Tor ή I2P για να ελέγξεις αυτή τη διεύθυνση.

routing-alias-own-relays = Το Vector τα αναζητά μόνο για τα δικά σου relay.

routing-tor-before-login = Εδώ το Tor αλλάζει μόνο πριν συνδεθείς.

routing-circuit-timeout = Το κύκλωμα άργησε πολύ (20 δ.)
