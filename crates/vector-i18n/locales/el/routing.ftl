### el: machine-drafted, awaiting review by native speakers.

routing-standard = Standard

routing-in-use = Σε χρήση

routing-choose = Επιλέξτε πώς συνδέεται το Vector.

routing-missing = Αυτή η έκδοση δεν περιλαμβάνει το { $network }.

routing-direct-note = Συνδέεται απευθείας σε relays και διακομιστές.

routing-connected = Συνδεδεμένο.

routing-bootstrapping-at = Εκκίνηση { $percent }%…

routing-bootstrapping = Εκκίνηση…

routing-failed = Αποτυχία εκκίνησης.

routing-starting = Εκκίνηση…

routing-connected-inside = Συνδεδεμένο μόνο μέσα στο I2P.

routing-finding-router = Αναζήτηση του δρομολογητή σας…

routing-building-tunnels = Δημιουργία τούνελ…

routing-not-in-use = Δεν χρησιμοποιείται.

routing-held-call = Τερματίστε την κλήση για να αλλάξετε δίκτυο.

routing-held-tor = Περιμένετε να ολοκληρωθεί η σύνδεση του Tor.

routing-retrying-in = Νέα προσπάθεια σε { $seconds }δ.

routing-retry-now = Επανάληψη τώρα

routing-retry = Επανάληψη

routing-choose-title = Επιλογή δικτύου

routing-tor-title = Δρομολόγηση κίνησης μέσω Tor

routing-direct-title = Άμεση σύνδεση

routing-route-through = Δρομολόγηση κίνησης μέσω { $network }

routing-spoken-connected = Το { $network } συνδέθηκε.

routing-spoken-failed = Το { $network } απέτυχε να ξεκινήσει.

routing-spoken-connecting = Το { $network } συνδέεται.

routing-visit-tor = Επισκεφθείτε το torproject.org

routing-use = Χρήση { $network }

routing-tor-external = Χρήση Tor που ήδη τρέχει

routing-save = Αποθήκευση

routing-find = Εύρεση

routing-port = Θύρα

routing-found-tor-browser = Βρέθηκε Tor Browser στη θύρα { $port }.

routing-found-tor = Βρέθηκε Tor στη θύρα { $port }.

routing-no-tor = Δεν βρέθηκε Tor. Ανοίξτε το Tor Browser ή ξεκινήστε το tor.

routing-bridges = Χρήση γεφυρών

routing-multi-circuit = Πολλαπλά κυκλώματα

routing-bridges-none = Δεν έχουν ρυθμιστεί γέφυρες.

routing-bridges-count = { $count ->
    [one] { $count } γέφυρα ρυθμισμένη
   *[other] { $count } γέφυρες ρυθμισμένες
}

routing-obfs4-missing = Οι γέφυρες obfs4 χρειάζονται εγκατεστημένο το obfs4proxy. Η αποθήκευση θα αποτυγχάνει μέχρι να είναι διαθέσιμο.

routing-bridges-hint = Μία γέφυρα ανά γραμμή. Συνιστάται το obfs4 (παρακάμπτει το DPI). Το απλό IP:θύρα και δακτυλικό αποτύπωμα λειτουργεί επίσης για ιδιωτικές γέφυρες.

routing-bridges-get = Λάβετε γέφυρες στο bridges.torproject.org.

routing-apply-reconnect = Εφαρμογή και επανασύνδεση

routing-circuit-new-tip = Δημιουργία νέου κυκλώματος

routing-circuit-new = Νέο

routing-circuits = Κυκλώματα

routing-circuit-active = Ενεργό κύκλωμα

routing-circuits-external = Αυτό το Tor χτίζει τα κυκλώματα. Το Νέο δίνει σε κάθε διακομιστή ένα φρέσκο.

routing-circuits-active = { $count ->
    [one] ενεργό κύκλωμα
   *[other] ενεργά κυκλώματα
}

routing-circuits-across = { $hosts ->
    [one] σε { $hosts } διακομιστή. Το κύκλωμα του καθενός βρίσκεται στις πληροφορίες του.
   *[other] σε { $hosts } relays και διακομιστές. Το κύκλωμα του καθενός βρίσκεται στις πληροφορίες του.
}

routing-circuit-building = Δημιουργία κυκλώματος…

routing-circuit-failed = Αποτυχία: { $error }

routing-circuit-none = Κανένα ενεργό κύκλωμα.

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

routing-address-account = τα relays σας

routing-address-shared = άλλοι διακομιστές

routing-new-address = Νέα διεύθυνση

routing-renew = Ανανέωση

routing-i2p-only = Μόνο I2P

routing-stranded = Κανένα από τα relays σας δεν βρίσκεται στο I2P.

routing-open-network = Ανοιχτό δίκτυο

routing-only-note = Μόνο διακομιστές I2P και διευθύνσεις I2P που προσθέσατε.

routing-outproxies = Outproxies

routing-reset = Επαναφορά

routing-move-up = Μετακίνηση πάνω

routing-move-down = Μετακίνηση κάτω

routing-stale = Τελευταία γνωστή. Το I2P δεν είναι συνδεδεμένο.

routing-on = Ενεργό

routing-off = Ανενεργό

routing-name = Όνομα

routing-add-outproxy = Προσθήκη outproxy

routing-outproxies-max = Μπορείτε να προσθέσετε έως { $count } outproxies.

routing-foot = Λειτουργεί με i2pd ή Java I2P με ενεργό το SAM.

routing-health-untried = Δεν δοκιμάστηκε

routing-health-resting = Ανάπαυση { $minutes }λ

routing-health-failing = Αποτυγχάνει

routing-health-ok = OK

routing-health-ok-except = OK, όχι η θύρα { $ports }

routing-health-refuses = Αρνείται τη θύρα { $ports }

routing-health-unreached = Δεν έχει προσεγγιστεί ακόμη

routing-notice-router-unreachable = Ο δρομολογητής I2P δεν απαντά.

routing-notice-sam-refused = Αυτή η θύρα δεν είναι δρομολογητής I2P.

routing-notice-sam-too-old = Ο δρομολογητής I2P είναι πολύ παλιός για το Vector.

routing-notice-sam-auth-required = Ο δρομολογητής I2P ζητά κωδικό.

routing-notice-sam-auth-failed = Ο δρομολογητής I2P απέρριψε τον κωδικό.

routing-notice-session-failed = Ο δρομολογητής I2P δεν μπόρεσε να ανοίξει συνεδρία.

routing-notice-session-lost = Επανασύνδεση στο I2P.

routing-notice-tor-failed = Το Tor δεν μπόρεσε να συνδεθεί.

routing-notice-not-starting = Το { $network } δεν ξεκινά.

routing-notice-unnamed-not-starting = Το δίκτυο δεν ξεκινά.

routing-notice-stranded = Το Μόνο I2P είναι ενεργό και κανένα από τα relays σας δεν βρίσκεται στο I2P.

routing-notice-no-outproxy = Κανένας outproxy δεν είναι προσβάσιμος αυτή τη στιγμή.

routing-new-address-toast = Σε χρήση νέα διεύθυνση I2P.

routing-port-auto = Αυτόματα

routing-i2p-only-ask = Ενεργοποίηση Μόνο I2P;

routing-i2p-only-ask-text = Κανένα από τα relays σας δεν βρίσκεται στο I2P. Ενεργοποίηση του Μόνο I2P παρ' όλα αυτά;

routing-i2p-only-ask-confirm = Ενεργοποίηση

routing-outproxy-remove-ask = Αφαίρεση του { $name };

routing-outproxy-remove-text = Το Vector θα σταματήσει να χρησιμοποιεί αυτόν τον outproxy.

routing-outproxies-reset-ask = Χρήση των ενσωματωμένων outproxies;

routing-outproxies-reset-own = Οι δικοί σας outproxies αφαιρούνται.

routing-outproxies-reset-order = Επιστρέφει η ενσωματωμένη σειρά.

routing-address-copied = Η διεύθυνση αντιγράφηκε

routing-no-router = Κανένας δρομολογητής I2P δεν απάντησε στη θύρα { $port }.

routing-switch-i2p-ask = Αλλαγή σε I2P;

routing-switch-i2p-text = { $reason } Αλλαγή παρ' όλα αυτά;

routing-switch = Αλλαγή

routing-keep-realtime-ask = Διατήρηση της συνεδρίας Mini App σας;

routing-keep-realtime-text = Συνδέεται απευθείας, εκτός { $network }.

routing-keep-realtime-end = Τερματίστε την για να μένουν όλα στο { $network }.

routing-keep = Διατήρηση

routing-end = Τερματισμός

routing-bridges-add-apply = Προσθέστε γραμμές γεφυρών και μετά πατήστε Εφαρμογή.

routing-bridges-add-save = Προσθέστε γραμμές γεφυρών και μετά πατήστε Αποθήκευση.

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

routing-port-range = Εισαγάγετε θύρα από 1 έως 65535.

routing-pref-not-loaded = Η προτίμηση δικτύου δεν έχει φορτωθεί.

routing-change-before-login = Το δίκτυο μπορεί να αλλάξει εδώ μόνο πριν από τη σύνδεση.

routing-finish-signer = Ολοκληρώστε ή ακυρώστε πρώτα τη σύνδεση με τον υπογράφοντα.

routing-end-call = Τερματίστε την κλήση για να αλλάξετε δίκτυο.

routing-save-failed = Δεν ήταν δυνατή η αποθήκευση της επιλογής δικτύου. Ισχύει μέχρι να γίνει επανεκκίνηση του Vector.

routing-alias-needs-network = Χρησιμοποιήστε Tor ή I2P για να ελέγξετε αυτή τη διεύθυνση.

routing-alias-own-relays = Το Vector τα αναζητά μόνο για τα δικά σας relays.

routing-tor-before-login = Το Tor μπορεί να ενεργοποιηθεί εδώ μόνο πριν από τη σύνδεση.

routing-circuit-timeout = Λήξη χρόνου κατά τη δημιουργία/ανάγνωση κυκλώματος (20δ)
