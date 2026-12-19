### el: machine-drafted, awaiting review by native speakers.

server-notice-offline = Το Vector δεν μπόρεσε να φτάσει σε αυτόν τον διακομιστή πρόσφατα. Οι μεταφορτώσεις δρομολογούνται αλλού μέχρι να απαντήσει ξανά.

server-notice-maxed = Ένα όριο σε αυτόν τον διακομιστή έχει εξαντληθεί. Οι μεταφορτώσεις δρομολογούνται αλλού μέχρι να ελευθερωθεί.

server-notice-no-access = Αυτός ο διακομιστής δεν δέχεται μεταφορτώσεις από τον λογαριασμό σας.

server-notice-disabled = Απενεργοποιημένος — οι μεταφορτώσεις δεν δρομολογούνται εδώ.

server-remove = Αφαίρεση

server-add-failed = Δεν ήταν δυνατή η προσθήκη διακομιστή

server-disable = Απενεργοποίηση

server-enable = Ενεργοποίηση

server-latency = Λανθάνων χρόνος

server-upload = Μεταφόρτωση

server-best = Καλύτερο

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } μεταφόρτωση
   *[other] { $count } μεταφορτώσεις
}

server-speed-of-last = { $count ->
    [one] Ταχύτητα της τελευταίας μεταφόρτωσης
   *[other] Ταχύτητα των τελευταίων { $count } μεταφορτώσεων
}

server-meter-of = από { $size }

server-accepts-up-to = Δέχεται αρχεία έως { $size }.

server-no-access = Χωρίς πρόσβαση

server-member = Μέλος

server-your-plan = Το πλάνο σας

server-per-file = ανά αρχείο

server-storage = Αποθηκευτικός χώρος

server-files = { $count ->
    [one] { $count } αρχείο
   *[other] { $count } αρχεία
}

server-today = Σήμερα

server-resets = μηδενίζεται στις 00:00 UTC

server-caps-title = Τι έχουμε μάθει

server-caps-blurb = Αυτός ο διακομιστής δεν δηλώνει τι δέχεται, οπότε το Vector μαθαίνει καθώς στέλνετε: το μεγαλύτερο αρχείο που έχει δεχτεί για κάθε τύπο και τους τύπους που έχει απορρίψει. Οι μεταφορτώσεις δρομολογούνται αυτόματα στον καταλληλότερο διακομιστή.

server-caps-loading = Φόρτωση…

server-caps-error = Δεν ήταν δυνατή η φόρτωση των δεδομένων δυνατοτήτων.

server-caps-none = Δεν υπάρχουν ακόμη δεδομένα δυνατοτήτων. Το Vector μαθαίνει τους τύπους αρχείων και τα όρια μεγέθους κάθε διακομιστή καθώς στέλνετε αρχεία.

server-caps-accepts = Δέχεται

server-caps-limited = Με όριο μεγέθους

server-caps-rejects = Απορρίπτει

server-cap-encrypted = Κρυπτογραφημένα
    .tip = Δοκιμάστηκε με κρυπτογραφημένα δεδομένα συνομιλίας

server-cap-public = Δημόσια
    .tip = Δοκιμάστηκε με δημόσιες μεταφορτώσεις (εικόνα προφίλ, banner κ.λπ.)

server-cap-max = έως { $size }

server-cap-rejects-from = απορρίπτει ≥ { $size }

server-exists = Ο διακομιστής υπάρχει ήδη

server-not-found = Ο διακομιστής δεν βρέθηκε

server-is-default = Δεν μπορείτε να προσθέσετε προεπιλεγμένο διακομιστή ως προσαρμοσμένο
