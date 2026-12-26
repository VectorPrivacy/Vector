### el: machine-drafted, awaiting review by native speakers.

command-text-arg = Το μήνυμα που θα χρωματιστεί ({ $colour })

command-message-arg = Τι θα γραφτεί πριν από αυτό

command-rainbow = Στείλε το μήνυμά σου στα χρώματα του ουράνιου τόξου ({ $colours })

command-gradient = Κάνε το μήνυμά σου να αλλάζει σταδιακά χρώμα ({ $colour })

command-gradient-from = Το αρχικό χρώμα ({ $colour }): όνομα ή #hex

command-gradient-to = Το τελικό χρώμα ({ $colour }): όνομα ή #hex

command-colour = Στείλε το μήνυμά σου σε ένα χρώμα ({ $colour })

command-colour-arg = Το χρώμα ({ $colour }): όνομα ή #hex

command-time = Μια ώρα που ο καθένας βλέπει στη δική του ζώνη

command-time-arg = Για παράδειγμα «friday 8pm» ή «in 2 hours»

command-face = Πρόσθεσε { $face } στο μήνυμά σου

command-coinflip = Στρίψε ένα νόμισμα: κορώνα ή γράμματα

command-coinflip-heads = 🪙 Κορώνα ή γράμματα: **Κορώνα**

command-coinflip-tails = 🪙 Κορώνα ή γράμματα: **Γράμματα**
command-translate = Μετάφρασε το μήνυμά σου και διόρθωσέ το πριν το στείλεις
command-translate-language = Γλώσσα ή ο κωδικός της, π.χ. «ja» ή «Γερμανικά»
command-translate-text = Τι θα μεταφραστεί
command-translate-unknown = /translate: το Vector δεν μεταφράζει σε «{ $language }»

command-arg-too-long = Το «{ $name }» είναι πολύ μεγάλο (έως 1024 χαρακτήρες)

command-arg-whole-number = Το «{ $name }» πρέπει να είναι ακέραιος αριθμός

command-arg-number = Το «{ $name }» πρέπει να είναι αριθμός

command-arg-bool = Το «{ $name }» πρέπει να είναι true ή false

command-arg-user = Το «{ $name }» πρέπει να είναι χρήστης (npub)

command-arg-choice = Το «{ $name }» πρέπει να είναι ένα από: { $choices }

command-arg-colour = Το «{ $name }» πρέπει να είναι όνομα χρώματος ({ $colour }) ή #hex

command-arg-missing = Λείπει το υποχρεωτικό «{ $name }»

command-unclosed-quote = Δεν έκλεισαν τα εισαγωγικά στο /{ $command }

command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Φόρτωση { $count } bot…
   *[other] Φόρτωση { $count } bot…
}

command-finding-bots = Αναζήτηση bot…

command-recent = Πρόσφατα

command-checking-updates = Έλεγχος ενημερώσεων

command-using = Χρήση του <b>{ $command }</b> με <bot>{ $bot }</bot>
