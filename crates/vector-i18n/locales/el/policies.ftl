### el: machine-drafted, awaiting review by native speakers.

policies-relaxed = Χαλαρή
    .desc = Δύο εντοπισμοί σε ένα μήνυμα πριν αντιδράσει, με χαμηλότερη βεβαιότητα.

policies-balanced = Ισορροπημένη
    .desc = Αρκεί ένας εντοπισμός, με τη δική του βεβαιότητα του προτύπου.

policies-strict = Αυστηρή
    .desc = Αρκεί ένας εντοπισμός, με υψηλότερη βεβαιότητα.

policies-sensitivity = Ευαισθησία

policies-sensitivity-intro = Η ευαισθησία ορίζει πόσο εύκολα ενεργοποιείται ένας κανόνας και πόσο βέβαιο είναι το αποτέλεσμα.

policies-sensitivity-relaxed = Χαλαρή: δύο εντοπισμοί σε ένα μήνυμα, με χαμηλότερη βεβαιότητα.

policies-sensitivity-balanced = Ισορροπημένη: ένας εντοπισμός, με τη βεβαιότητα του προτύπου.

policies-sensitivity-strict = Αυστηρή: ένας εντοπισμός, με υψηλότερη βεβαιότητα.

policies-not-ready = Αυτή η πολιτική δεν είναι έτοιμη ακόμη.

policies-no-rules = Προσθέστε τουλάχιστον έναν κανόνα πριν την προεπισκόπηση.

policies-no-domains = Ένας από τους κανόνες σας δεν έχει τομείς.

policies-no-words = Ένας από τους κανόνες σας δεν έχει λέξεις.

policies-invalid = Αυτή η πολιτική δεν είναι έγκυρη.

policies-save-failed = Δεν ήταν δυνατή η αποθήκευση της πολιτικής

policies-builtin = Προεπιλογές του Vector

policies-builtin-running = Παρακολούθηση για κύματα raid · ενεργό

policies-builtin-replaced = Αντικαταστάθηκε από τη δική σας έκδοση παρακάτω.

policies-inspect = Δείτε τους κανόνες

policies-active = { $count ->
    [one] { $count } κανόνας · ενεργός
   *[other] { $count } κανόνες · ενεργοί
}

policies-paused = { $count ->
    [one] { $count } κανόνας · σε παύση
   *[other] { $count } κανόνες · σε παύση
}

policies-not-running = Δεν εκτελείται: { $reason }

policies-not-running-invalid = Δεν εκτελείται: μη έγκυρο

policies-templates = Ξεκινήστε από πρότυπο

policies-catches = Εντοπίζει: { $example }

policies-after-another = μόνο αφού ενεργοποιηθεί άλλος κανόνας

policies-no-channels = Αυτή η κοινότητα δεν έχει κανάλια.

policies-loading-channels = Φόρτωση καναλιών…

policies-words-placeholder = μία λέξη ανά γραμμή

policies-spoiler-placeholder = Φίλτρο spoiler

policies-preview-failed = Δεν είναι έτοιμο: { $reason }

policies-preview-head = Τις τελευταίες 7 ημέρες θα είχε επισημάνει { $count ->
    [one] <b>{ $count }</b> μέλος
   *[other] <b>{ $count }</b> μέλη
} και θα είχε παραθέσει { $cited ->
    [one] <b>{ $cited }</b> μήνυμα
   *[other] <b>{ $cited }</b> μηνύματα
}.

policies-preview-nothing = { $count ->
    [one] Ελέγχθηκε με { $count } μήνυμα και τίποτα δεν ενεργοποίησε αυτόν τον κανόνα. Συνήθως είναι καλά νέα, αλλά σημαίνει επίσης ότι η προεπισκόπηση δεν μπορεί να πει αν ο κανόνας λειτουργεί. Δοκιμάστε μια λέξη που ξέρετε ότι έχει χρησιμοποιήσει κάποιος.
   *[other] Ελέγχθηκε με { $count } μηνύματα και τίποτα δεν ενεργοποίησε αυτόν τον κανόνα. Συνήθως είναι καλά νέα, αλλά σημαίνει επίσης ότι η προεπισκόπηση δεν μπορεί να πει αν ο κανόνας λειτουργεί. Δοκιμάστε μια λέξη που ξέρετε ότι έχει χρησιμοποιήσει κάποιος.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } μην.)
   *[other] { $name } ({ $count } μην.)
}

policies-shielded = { $count ->
    [one] { $count } αξιόπιστο μέλος ταίριαξε επίσης με αυτόν τον κανόνα και γλίτωσε μόνο λόγω της θέσης του: { $names }. Αν ο κανόνας προορίζεται για raiders, πιάνει συνηθισμένη κουβέντα.
   *[other] { $count } αξιόπιστα μέλη ταίριαξαν επίσης με αυτόν τον κανόνα και γλίτωσαν μόνο λόγω της θέσης τους: { $names }. Αν ο κανόνας προορίζεται για raiders, πιάνει συνηθισμένη κουβέντα.
}

policies-unchecked = Δεν ελέγχθηκαν εδώ: { $rules }

policies-suspected = { $score } · ύποπτο

policies-provable = { $score } · αποδείξιμο

policies-checking = Έλεγχος πραγματικού ιστορικού…

policies-preview = Προεπισκόπηση στο πραγματικό ιστορικό

policies-enable = Ενεργοποίηση αυτής της πολιτικής

policies-preview-first = Προεπισκόπηση πριν την ενεργοποίηση
