### el: machine-drafted, awaiting review by native speakers.

day-today = Σήμερα

day-yesterday = Χθες

typing-dm = Πληκτρολογεί...

typing-group = { $count ->
    [1] { $first } πληκτρολογεί...
    [2] { $first } και { $second } πληκτρολογούν...
    [3] { $first }, { $second } και { $third } πληκτρολογούν...
   *[other] Πολλοί πληκτρολογούν...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> πληκτρολογεί
    [2] <b>{ $first }</b> και <b>{ $second }</b> πληκτρολογούν
    [3] <b>{ $first }</b>, <b>{ $second }</b> και <b>{ $third }</b> πληκτρολογούν
    [one] { $count } άτομο πληκτρολογεί
   *[other] { $count } άτομα πληκτρολογούν
}
doing-recording = <b>{ $name }</b> ηχογραφεί φωνητικό μήνυμα
doing-recording-short = <b>{ $name }</b> ηχογραφεί
doing-sending-file = <b>{ $name }</b> στέλνει αρχείο
doing-sending-image = <b>{ $name }</b> στέλνει εικόνα
doing-sending-video = <b>{ $name }</b> στέλνει βίντεο
doing-sending-audio = <b>{ $name }</b> στέλνει αρχείο ήχου
doing-sending-voice = <b>{ $name }</b> στέλνει φωνητικό μήνυμα
doing-and-others = { $said }, { $count ->
    [one] πληκτρολογεί ακόμη { $count }
   *[other] πληκτρολογούν ακόμη { $count }
}
doing-as-yapping = <b>{ $name }</b> πολυλογεί
doing-as-scribing = <b>{ $name }</b> καλλιγραφεί
doing-as-pondering = <b>{ $name }</b> φιλοσοφεί
doing-as-waffling = <b>{ $name }</b> πλατειάζει
doing-as-spilling-tea = <b>{ $name }</b> κουτσομπολεύει
doing-as-ranting = <b>{ $name }</b> τα χώνει
doing-as-cooking = <b>{ $name }</b> μαγειρεύει κάτι
doing-as-scheming = <b>{ $name }</b> σκαρώνει κάτι
doing-as-strongly-debating = <b>{ $name }</b> διαφωνεί έντονα
doing-as-daydreaming = <b>{ $name }</b> ονειροπολεί
doing-as-overthinking = <b>{ $name }</b> παρασκέφτεται
doing-as-typing-with-paws = <b>{ $name }</b> γράφει με πατούσες
doing-words-typing = πληκτρολογεί
doing-words-yapping = πολυλογεί
doing-words-scribing = καλλιγραφεί
doing-words-pondering = φιλοσοφεί
doing-words-waffling = πλατειάζει
doing-words-spilling-tea = κουτσομπολεύει
doing-words-ranting = τα χώνει
doing-words-cooking = μαγειρεύει κάτι
doing-words-scheming = σκαρώνει κάτι
doing-words-strongly-debating = διαφωνεί έντονα
doing-words-daydreaming = ονειροπολεί
doing-words-overthinking = παρασκέφτεται
doing-words-typing-with-paws = γράφει με πατούσες
doing-own-hint = σχεδιάζει εκδίκηση
doing-preview-recording = Ηχογραφεί φωνητικό μήνυμα...
doing-preview-file = Στέλνει αρχείο...
doing-preview-image = Στέλνει εικόνα...
doing-preview-video = Στέλνει βίντεο...
doing-preview-audio = Στέλνει αρχείο ήχου...
doing-preview-voice = Στέλνει φωνητικό μήνυμα...

hidden-blocked = Μήνυμα από χρήστη που μπλόκαρες

hidden-unauthorized = Αποστολέας χωρίς άδεια

hidden-no-send = Στάλθηκε εκεί όπου δεν έχει άδεια αποστολής

hidden-timed-out = Στάλθηκε κατά τη διάρκεια τάιμ άουτ

hidden-blocked-run = { $count ->
    [one] { $count } μπλοκαρισμένο μήνυμα
   *[other] { $count } μπλοκαρισμένα μηνύματα
}

hidden-hide = { $what } · Απόκρυψη

system-left = <b>{ $name }</b> αποχώρησε

system-joined = <b>{ $name }</b> μπήκε

system-joined-via = <b>{ $name }</b> μπήκε μέσω: { $link }

system-removed = Αφαιρέθηκε από την κοινότητα: <b>{ $name }</b>

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> άλλαξε την ταπετσαρία
   *[other] <b>{ $name }</b> άλλαξε την ταπετσαρία { $count } φορές
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> αφαίρεσε την ταπετσαρία
   *[other] <b>{ $name }</b> αφαίρεσε την ταπετσαρία { $count } φορές
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> άλλαξε τα καρφιτσωμένα
   *[other] <b>{ $name }</b> άλλαξε τα καρφιτσωμένα { $count } φορές
}
system-hide-title = { $count ->
    [one] Απόκρυψη αυτού του μηνύματος συστήματος;
   *[other] Απόκρυψη αυτών των { $count } μηνυμάτων συστήματος;
}
system-hide-text = { $count ->
    [one] Το μήνυμα συστήματος θα κρυφτεί οριστικά για όλους στην κοινότητα. Αυτό δεν αναιρείται.
   *[other] Τα μηνύματα συστήματος θα κρυφτούν οριστικά για όλους στην κοινότητα. Αυτό δεν αναιρείται.
}

system-timer-set = <b>{ $name }</b> όρισε τον χρονοδιακόπτη αυτοκαταστροφής σε { $duration }

system-timer-off = <b>{ $name }</b> απενεργοποίησε τον χρονοδιακόπτη αυτοκαταστροφής

system-via-tip = Σύνδεσμος πρόσκλησης ({ $name })

compose-lock-blocked = Ξεμπλόκαρε τον χρήστη για να στείλεις μηνύματα

compose-lock-dissolved = Αυτή η κοινότητα έχει διαγραφεί.

compose-lock-no-permission = Δεν μπορείς να στείλεις μηνύματα σε αυτό το κανάλι

compose-lock-key-pending = Το κλειδί για να γράφεις εδώ είναι καθ' οδόν

compose-lock-timed-out = Έχεις τάιμ άουτ έως { $until }

chat-end-blocked = Έχεις μπλοκάρει αυτόν τον χρήστη: δεν θα λαμβάνεις νέα μηνύματά του

chat-end-dissolved = Αυτή η κοινότητα διαγράφηκε από τον ιδιοκτήτη.

chat-end-dissolved-named = Η κοινότητα { $name } διαγράφηκε από τον ιδιοκτήτη.

wallpaper-remove-title = Αφαίρεση ταπετσαρίας;

wallpaper-remove-text = Η ταπετσαρία θα αφαιρεθεί και θα επιστρέψει το προεπιλεγμένο θέμα. Η αλλαγή θα φανεί και στην επαφή σου και στις άλλες συσκευές σου.

wallpaper-uploading = Ανέβασμα…

wallpaper-uploading-percent = Ανέβασμα… { $percent }%

block-user-title = Μπλοκάρισμα χρήστη

block-user-text = Σίγουρα θέλεις να μπλοκάρεις αυτόν τον χρήστη; Δεν θα λαμβάνεις πλέον προσωπικά μηνύματα από αυτόν.

chat-notify-failed = Ρυθμίσεις ειδοποιήσεων

chat-mute-failed = Σίγαση

unread-jump-syncing = Συγχρονισμός…

unread-jump-syncing-percent = Συγχρονισμός… { $percent }%

unread-jump-unreachable = Το πρώτο αδιάβαστο μήνυμα δεν βρέθηκε.

emoji-unavailable-title = Το emoji δεν είναι διαθέσιμο

emoji-unavailable-text = Αυτό το emoji δεν φορτώθηκε (ίσως ο διακομιστής είναι εκτός σύνδεσης ή το αρχείο διαγράφηκε).

emoji-unavailable-why = Αυτό το emoji δεν φορτώθηκε ({ $why }).

block-user-done = Ο χρήστης μπλοκαρίστηκε

unblock-user-done = Ο χρήστης ξεμπλοκαρίστηκε

unblock-user-title = Ξεμπλοκάρισμα χρήστη

unblock-user-text = Σίγουρα θέλεις να ξεμπλοκάρεις τον χρήστη { $name };

request-accept-failed = Η αποδοχή απέτυχε

wallpaper-remove-failed = Η ταπετσαρία δεν αφαιρέθηκε
self-destruct-share-failed = Ο χρονοδιακόπτης αυτοκαταστροφής δεν άλλαξε
self-destruct-unshared = Το τελευταίο μήνυμα από { $name } δεν θα εξαφανιστεί. Ίσως η εφαρμογή του άλλου μέλους δεν υποστηρίζει ακόμη τον χρονοδιακόπτη.

wallpaper-processing = Επεξεργασία εικόνας...

wallpaper-bad-image = Αυτή η εικόνα δεν μπορεί να χρησιμοποιηθεί

wallpaper-edit-mode = Η λειτουργία επεξεργασίας είναι ενεργή.

wallpaper-static-title = Μόνο στατικές ταπετσαρίες

wallpaper-static-text = Οι ταπετσαρίες στο Vector δεν κινούνται, οπότε κρατήσαμε το πρώτο καρέ της εικόνας σου.

wallpaper-hidden-title = Ταπετσαρία φόντου

wallpaper-hidden-text = Η ταπετσαρία σου ορίστηκε. Για να τη βλέπεις, ενεργοποίησε την επιλογή <b>Ρυθμίσεις → Εμφάνιση → Ταπετσαρία φόντου</b>.

wallpaper-not-sent = Η ταπετσαρία δεν στάλθηκε

chat-notes = Σημειώσεις

chat-notes-subtitle = Κρυπτογραφημένες σημειώσεις για σένα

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
    [one] { $count } χρόνος
   *[other] { $count } χρόνια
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

history-failed = Τα παλαιότερα μηνύματα δεν φορτώθηκαν

history-retry = Νέα προσπάθεια

chat-unread-divider = Νέα

chat-start-channel-title = Καλώς ήρθες στο #{ $name }

chat-start-channel = Εδώ ξεκινά το κανάλι.

chat-start-channel-alone = Εδώ ξεκινά το κανάλι. Πες ένα γεια! 👋

chat-start-limited = Εδώ ξεκινά το ιστορικό σου.

chat-start-notes = Εδώ ξεκινούν οι σημειώσεις σου.

chat-start-dm = Εδώ ξεκινά η συνομιλία σας.

unread-jump-lots = Υπάρχουν πολλά αδιάβαστα. Να συνεχιστεί η φόρτωση;

unread-jump-count = { NUMBER($count) }+ νέα μηνύματα

request-title = Αίτημα μηνύματος

request-load-pictures = Αποδέξου το αίτημα για να φορτωθούν τα πολυμέσα και το προφίλ

request-load = Αποδέξου το αίτημα για να φορτωθούν τα πολυμέσα

request-block = Μπλοκάρισμα

request-accept = Αποδοχή

emoji-why-cancelled = Ακυρώθηκε

emoji-why-not-found = Δεν βρέθηκε

emoji-why-invalid = Μη έγκυρη εικόνα

emoji-why-too-large = Η εικόνα είναι πολύ μεγάλη

emoji-why-no-cache = Λείπει ο φάκελος προσωρινής αποθήκευσης

emoji-why-bad-url = Μη έγκυρο URL emoji

emoji-why-integrity = Η εικόνα δεν πέρασε τον έλεγχο ακεραιότητας

wallpaper-blur = Θόλωμα

wallpaper-brightness = Φωτεινότητα

react-by-1 = Αντίδραση: { $a }

react-by-2 = Αντίδραση: { $a } και { $b }

react-by-3 = Αντίδραση: { $a }, { $b } και { $c }

react-by-more = { $count ->
    [one] Αντίδραση: { $a }, { $b }, { $c } και { $count } ακόμη
   *[other] Αντίδραση: { $a }, { $b }, { $c } και { $count } ακόμη
}

react-details = Δεξί κλικ για λεπτομέρειες

jump-present = Μετάβαση στα πρόσφατα

jump-new = { $count ->
    [one] { $count } νέο μήνυμα
   *[other] { $count } νέα μηνύματα
}

jump-new-many = 99+ νέα μηνύματα

share-choose-chat = Διάλεξε συνομιλία για προώθηση
