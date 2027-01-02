### el: machine-drafted, awaiting review by native speakers.

server-notice-offline = Το Vector δεν κατάφερε πρόσφατα να συνδεθεί με αυτόν τον διακομιστή. Τα αρχεία ανεβαίνουν αλλού μέχρι να απαντήσει ξανά.

server-notice-maxed = Έφτασες ένα όριο σε αυτόν τον διακομιστή. Τα αρχεία ανεβαίνουν αλλού μέχρι να ελευθερωθεί χώρος.

server-notice-no-access = Αυτός ο διακομιστής δεν δέχεται αρχεία από τον λογαριασμό σου.

server-notice-disabled = Ανενεργός: δεν ανεβαίνουν αρχεία εδώ.

server-remove = Αφαίρεση

server-add-failed = Ο διακομιστής δεν προστέθηκε

server-disable = Απενεργοποίηση

server-enable = Ενεργοποίηση

server-latency = Καθυστέρηση

server-upload = Ανέβασμα

server-best = Η καλύτερη

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } ανέβασμα
   *[other] { $count } ανεβάσματα
}

server-speed-of-last = { $count ->
    [one] Ταχύτητα στο τελευταίο σου ανέβασμα
   *[other] Ταχύτητα στα τελευταία { $count } ανεβάσματά σου
}

server-meter-of = από { $size }

server-accepts-up-to = Δέχεται αρχεία έως { $size }.

server-no-access = Χωρίς πρόσβαση

server-member = Μέλος

server-your-plan = Το πακέτο σου

server-per-file = ανά αρχείο

server-storage = Αποθηκευτικός χώρος

server-files = { $count ->
    [one] { $count } αρχείο
   *[other] { $count } αρχεία
}

server-today = Σήμερα

server-resets = μηδενίζεται στις 00:00 UTC

server-caps-title = Τι έχει μάθει το Vector

server-caps-blurb = Αυτός ο διακομιστής δεν λέει τι δέχεται, οπότε το Vector το μαθαίνει καθώς στέλνεις: το μεγαλύτερο αρχείο που έχει δεχτεί από κάθε τύπο και τους τύπους που έχει απορρίψει. Κάθε αρχείο ανεβαίνει αυτόματα στον καταλληλότερο διακομιστή.

server-caps-loading = Φόρτωση…

server-caps-error = Οι πληροφορίες του διακομιστή δεν φορτώθηκαν.

server-caps-none = Δεν υπάρχουν ακόμη πληροφορίες. Το Vector μαθαίνει ποιους τύπους και τι μέγεθος αρχείων δέχεται κάθε διακομιστής καθώς στέλνεις αρχεία.

server-caps-accepts = Δέχεται

server-caps-limited = Με όριο μεγέθους

server-caps-rejects = Απορρίπτει

server-cap-encrypted = Κρυπτογραφημένα
    .tip = Με βάση κρυπτογραφημένα αρχεία από συνομιλίες

server-cap-public = Δημόσια
    .tip = Με βάση δημόσια ανεβάσματα (εικόνα προφίλ, banner κ.λπ.)

server-cap-max = έως { $size }

server-cap-rejects-from = απορρίπτει ≥ { $size }

server-exists = Ο διακομιστής υπάρχει ήδη

server-not-found = Ο διακομιστής δεν βρέθηκε

server-is-default = Αυτός ο διακομιστής υπάρχει ήδη στους προεπιλεγμένους
