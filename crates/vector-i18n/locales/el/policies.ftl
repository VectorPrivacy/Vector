### el: machine-drafted, awaiting review by native speakers.

policies-relaxed = Χαλαρή
    .desc = Χρειάζονται δύο εντοπισμοί στο ίδιο μήνυμα για να αντιδράσει, με χαμηλότερη βεβαιότητα.

policies-balanced = Ισορροπημένη
    .desc = Αρκεί ένας εντοπισμός, με τη βεβαιότητα που ορίζει το πρότυπο.

policies-strict = Αυστηρή
    .desc = Αρκεί ένας εντοπισμός, με υψηλότερη βεβαιότητα.

policies-sensitivity = Ευαισθησία

policies-sensitivity-intro = Η ευαισθησία ορίζει πόσο εύκολα ενεργοποιείται ένας κανόνας και πόσο σίγουρο είναι το αποτέλεσμα.

policies-sensitivity-relaxed = Χαλαρή: δύο εντοπισμοί στο ίδιο μήνυμα, με χαμηλότερη βεβαιότητα.

policies-sensitivity-balanced = Ισορροπημένη: ένας εντοπισμός, με τη βεβαιότητα του προτύπου.

policies-sensitivity-strict = Αυστηρή: ένας εντοπισμός, με υψηλότερη βεβαιότητα.

policies-not-ready = Αυτή η πολιτική δεν είναι έτοιμη ακόμη.

policies-no-rules = Πρόσθεσε τουλάχιστον έναν κανόνα πριν δεις την προεπισκόπηση.

policies-no-domains = Ένας από τους κανόνες σου δεν έχει domain.

policies-no-words = Ένας από τους κανόνες σου δεν έχει λέξεις.

policies-invalid = Αυτή η πολιτική δεν είναι έγκυρη.

policies-save-failed = Η πολιτική δεν αποθηκεύτηκε

policies-builtin = Προεπιλογές του Vector

policies-builtin-running = Παρακολουθεί για raid · ενεργό

policies-builtin-replaced = Στη θέση της ισχύει η δική σου εκδοχή, παρακάτω.

policies-inspect = Δες τους κανόνες

policies-active = { $count ->
    [one] { $count } κανόνας · ενεργός
   *[other] { $count } κανόνες · ενεργοί
}

policies-paused = { $count ->
    [one] { $count } κανόνας · σε παύση
   *[other] { $count } κανόνες · σε παύση
}

policies-not-running = Δεν τρέχει: { $reason }

policies-not-running-invalid = Δεν τρέχει: μη έγκυρο

policies-templates = Ξεκίνα από ένα πρότυπο

policies-catches = Πιάνει: { $example }

policies-after-another = μόνο αφού ενεργοποιηθεί και άλλος κανόνας

policies-no-channels = Αυτή η κοινότητα δεν έχει κανάλια.

policies-loading-channels = Φόρτωση καναλιών…

policies-words-placeholder = μία λέξη ανά γραμμή

policies-spoiler-placeholder = Φίλτρο spoiler

policies-preview-failed = Δεν είναι έτοιμο: { $reason }

policies-preview-head = Τις τελευταίες 7 ημέρες θα είχε επισημάνει { $count ->
    [one] <b>{ $count }</b> μέλος
   *[other] <b>{ $count }</b> μέλη
} με βάση { $cited ->
    [one] <b>{ $cited }</b> μήνυμα
   *[other] <b>{ $cited }</b> μηνύματα
}.

policies-preview-nothing = { $count ->
    [one] Ελέγχθηκε { $count } μήνυμα και τίποτα δεν ενεργοποίησε τον κανόνα. Συνήθως είναι καλό νέο, αλλά έτσι δεν ξέρεις αν ο κανόνας δουλεύει. Δοκίμασε μια λέξη που σίγουρα έχει γράψει κάποιος.
   *[other] Ελέγχθηκαν { $count } μηνύματα και τίποτα δεν ενεργοποίησε τον κανόνα. Συνήθως είναι καλό νέο, αλλά έτσι δεν ξέρεις αν ο κανόνας δουλεύει. Δοκίμασε μια λέξη που σίγουρα έχει γράψει κάποιος.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } μην.)
   *[other] { $name } ({ $count } μην.)
}

policies-shielded = { $count ->
    [one] Ο κανόνας έπιασε και { $count } έμπιστο μέλος, που γλίτωσε μόνο χάρη στη θέση του: { $names }. Αν ο κανόνας είναι για raid, πιάνει κανονικές συζητήσεις.
   *[other] Ο κανόνας έπιασε και { $count } έμπιστα μέλη, που γλίτωσαν μόνο χάρη στη θέση τους: { $names }. Αν ο κανόνας είναι για raid, πιάνει κανονικές συζητήσεις.
}

policies-unchecked = Δεν ελέγχθηκαν εδώ: { $rules }

policies-suspected = { $score } · ύποπτο

policies-provable = { $score } · αποδεδειγμένο

policies-checking = Έλεγχος στο πραγματικό ιστορικό…

policies-preview = Προεπισκόπηση στο πραγματικό ιστορικό

policies-enable = Ενεργοποίηση αυτής της πολιτικής

policies-preview-first = Δες πρώτα την προεπισκόπηση
