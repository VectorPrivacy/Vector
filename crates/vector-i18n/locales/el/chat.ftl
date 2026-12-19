### el: machine-drafted, awaiting review by native speakers.

day-today = Σήμερα

day-yesterday = Χθες

typing-dm = Πληκτρολογεί...

typing-group = { $count ->
    [1] Ο/Η { $first } πληκτρολογεί...
    [2] Οι { $first } και { $second } πληκτρολογούν...
    [3] Οι { $first }, { $second } και { $third } πληκτρολογούν...
   *[other] Αρκετά άτομα πληκτρολογούν...
}

typing-strip = { $count ->
    [1] Ο/Η <b>{ $first }</b> πληκτρολογεί
    [2] Οι <b>{ $first }</b> και <b>{ $second }</b> πληκτρολογούν
    [3] Οι <b>{ $first }</b>, <b>{ $second }</b> και <b>{ $third }</b> πληκτρολογούν
   *[other] Αρκετά άτομα πληκτρολογούν
}

hidden-blocked = Αποκλεισμένο μήνυμα

hidden-unauthorized = Μη εξουσιοδοτημένος αποστολέας

hidden-no-send = Δημοσιεύτηκε όπου δεν μπορεί να στείλει

hidden-timed-out = Στάλθηκε κατά τον προσωρινό αποκλεισμό

hidden-blocked-run = { $count ->
    [one] { $count } αποκλεισμένο μήνυμα
   *[other] { $count } αποκλεισμένα μηνύματα
}

hidden-hide = { $what } · Απόκρυψη

system-left = Ο/Η <b>{ $name }</b> αποχώρησε

system-joined = Ο/Η <b>{ $name }</b> μπήκε

system-joined-via = Ο/Η <b>{ $name }</b> μπήκε μέσω { $link }

system-removed = Ο/Η <b>{ $name }</b> αφαιρέθηκε

system-wallpaper-changed = { $count ->
    [one] Ο/Η <b>{ $name }</b> άλλαξε την ταπετσαρία
   *[other] Ο/Η <b>{ $name }</b> άλλαξε την ταπετσαρία { $count } φορές
}

system-wallpaper-removed = { $count ->
    [one] Ο/Η <b>{ $name }</b> αφαίρεσε την ταπετσαρία
   *[other] Ο/Η <b>{ $name }</b> αφαίρεσε την ταπετσαρία { $count } φορές
}

system-pins-modified = { $count ->
    [one] Ο/Η <b>{ $name }</b> τροποποίησε τα καρφιτσωμένα
   *[other] Ο/Η <b>{ $name }</b> τροποποίησε τα καρφιτσωμένα { $count } φορές
}

system-timer-set = Ο χρήστης <b>{ $name }</b> όρισε τον χρονοδιακόπτη αυτοκαταστροφής σε { $duration }

system-timer-off = Ο χρήστης <b>{ $name }</b> απενεργοποίησε τον χρονοδιακόπτη αυτοκαταστροφής

system-via-tip = Σύνδεσμος πρόσκλησης του/της { $name }

compose-lock-blocked = Άρση αποκλεισμού για αποστολή μηνυμάτων

compose-lock-dissolved = Αυτή η κοινότητα έχει διαλυθεί.

compose-lock-no-permission = Δεν μπορείτε να στείλετε μηνύματα σε αυτό το κανάλι

compose-lock-key-pending = Το κλειδί σας για δημοσίευση εδώ είναι καθ' οδόν

compose-lock-timed-out = Είστε προσωρινά αποκλεισμένοι έως { $until }

chat-end-blocked = Αποκλεισμένος: δεν θα λαμβάνετε νέα μηνύματα από αυτόν

chat-end-dissolved = Αυτή η κοινότητα διαλύθηκε από τον ιδιοκτήτη.

chat-end-dissolved-named = Η κοινότητα { $name } διαλύθηκε από τον ιδιοκτήτη.

wallpaper-remove-title = Αφαίρεση ταπετσαρίας;

wallpaper-remove-text = Αυτό θα αφαιρέσει την ταπετσαρία και θα επαναφέρει το προεπιλεγμένο θέμα. Η αλλαγή συγχρονίζεται με την επαφή σας και τις άλλες συσκευές σας.

wallpaper-uploading = Μεταφόρτωση…

wallpaper-uploading-percent = Μεταφόρτωση… { $percent }%

block-user-title = Αποκλεισμός χρήστη

block-user-text = Θέλετε σίγουρα να αποκλείσετε αυτόν τον χρήστη; Δεν θα λαμβάνετε πλέον προσωπικά μηνύματα από αυτόν.

chat-notify-failed = Ρυθμίσεις ειδοποιήσεων

chat-mute-failed = Σίγαση

unread-jump-syncing = Συγχρονισμός…

unread-jump-syncing-percent = Συγχρονισμός… { $percent }%

unread-jump-unreachable = Δεν ήταν δυνατή η πρόσβαση στο πρώτο μη αναγνωσμένο μήνυμα.

emoji-unavailable-title = Το emoji δεν είναι διαθέσιμο

emoji-unavailable-text = Δεν ήταν δυνατή η φόρτωση αυτού του emoji (ο διακομιστής μπορεί να είναι εκτός σύνδεσης ή το αρχείο να αφαιρέθηκε).

emoji-unavailable-why = Δεν ήταν δυνατή η φόρτωση αυτού του emoji ({ $why }).

block-user-done = Ο χρήστης αποκλείστηκε

unblock-user-done = Ο αποκλεισμός του χρήστη άρθηκε

unblock-user-title = Άρση αποκλεισμού χρήστη

unblock-user-text = Θέλετε σίγουρα να άρετε τον αποκλεισμό του/της { $name };

request-accept-failed = Η αποδοχή απέτυχε

wallpaper-remove-failed = Η ταπετσαρία δεν αφαιρέθηκε

wallpaper-processing = Επεξεργασία εικόνας...

wallpaper-bad-image = Δεν ήταν δυνατή η χρήση αυτής της εικόνας

wallpaper-edit-mode = Η λειτουργία επεξεργασίας είναι ενεργή.

wallpaper-static-title = Μόνο στατικές ταπετσαρίες

wallpaper-static-text = Οι ταπετσαρίες του Vector δεν κινούνται. Χρησιμοποιήσαμε το πρώτο καρέ της εικόνας σας.

wallpaper-hidden-title = Ταπετσαρία φόντου

wallpaper-hidden-text = Η ταπετσαρία σας έχει οριστεί. Για να τη βλέπετε, ενεργοποιήστε την επιλογή <b>Ρυθμίσεις → Οθόνη → Ταπετσαρία φόντου</b>.

wallpaper-not-sent = Η ταπετσαρία δεν στάλθηκε

chat-notes = Σημειώσεις

chat-notes-subtitle = Κρυπτογραφημένες σημειώσεις προς εμένα

chat-call = Κλήση

chat-options = Επιλογές συνομιλίας

chat-menu-self-destruct = Χρονοδιακόπτης αυτοκαταστροφής

chat-menu-auto-translate = Αυτόματη μετάφραση

chat-menu-edit-channel = Επεξεργασία καναλιού

chat-menu-wallpaper-change = Αλλαγή ταπετσαρίας

chat-menu-wallpaper-remove = Αφαίρεση ταπετσαρίας

self-destruct-permanent = Μόνιμα

self-destruct-channel = Χρονοδιακόπτης καναλιού ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } έτος
   *[other] { $count } έτη
}

self-destruct-weeks = { $count ->
    [one] { $count } εβδομάδα
   *[other] { $count } εβδομάδες
}

self-destruct-days = { $count ->
    [one] { $count } ημέρα
   *[other] { $count } ημέρες
}

self-destruct-hours = { $count ->
    [one] { $count } ώρα
   *[other] { $count } ώρες
}

self-destruct-minutes = { $count ->
    [one] { $count } λεπτό
   *[other] { $count } λεπτά
}

self-destruct-seconds = { $count ->
    [one] { $count } δευτερόλεπτο
   *[other] { $count } δευτερόλεπτα
}

chat-timeline = Μηνύματα

day-divider = <b>{ $day }</b>, { $time }

history-loading = Φόρτωση παλαιότερων μηνυμάτων…

history-failed = Δεν ήταν δυνατή η φόρτωση παλαιότερων μηνυμάτων

history-retry = Επανάληψη

chat-unread-divider = Νέα

chat-start-channel-title = Καλώς ήρθατε στο #{ $name }

chat-start-channel = Αυτή είναι η αρχή του καναλιού.

chat-start-channel-alone = Αυτή είναι η απόλυτη αρχή του καναλιού, πείτε γεια! 👋

chat-start-limited = Αυτή είναι η αρχή του ιστορικού σας.

chat-start-notes = Αυτή είναι η αρχή των σημειώσεών σας.

chat-start-dm = Αυτή είναι η αρχή της συνομιλίας σας.

unread-jump-lots = Πολύ μη αναγνωσμένο ιστορικό: να συνεχιστεί η φόρτωση;

unread-jump-count = { NUMBER($count) }+ νέα μηνύματα

request-title = Αίτημα μηνύματος

request-load-pictures = Αποδεχτείτε για φόρτωση πολυμέσων και προφίλ

request-load = Αποδεχτείτε για φόρτωση πολυμέσων

request-block = Αποκλεισμός

request-accept = Αποδοχή

emoji-why-cancelled = Ακυρώθηκε

emoji-why-not-found = Δεν βρέθηκε

emoji-why-invalid = Μη έγκυρη εικόνα

emoji-why-too-large = Η εικόνα είναι πολύ μεγάλη

emoji-why-no-cache = Δεν υπάρχει φάκελος προσωρινής μνήμης

emoji-why-bad-url = Μη έγκυρο URL emoji

emoji-why-integrity = Η εικόνα απέτυχε στον έλεγχο ακεραιότητας

wallpaper-blur = Θόλωμα

wallpaper-brightness = Φωτεινότητα

react-by-1 = αντίδραση από { $a }

react-by-2 = αντίδραση από { $a } και { $b }

react-by-3 = αντίδραση από { $a }, { $b } και { $c }

react-by-more = { $count ->
    [one] αντίδραση από { $a }, { $b }, { $c } και { $count } ακόμη
   *[other] αντίδραση από { $a }, { $b }, { $c } και { $count } ακόμη
}

react-details = Δεξί κλικ για λεπτομέρειες

jump-present = Μετάβαση στο τελευταίο

jump-new = { $count ->
    [one] { $count } νέο μήνυμα
   *[other] { $count } νέα μηνύματα
}

jump-new-many = 99+ νέα μηνύματα

share-choose-chat = Επιλέξτε συνομιλία για προώθηση
