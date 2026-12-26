### el: machine-drafted, awaiting review by native speakers.

moderation-title = Συντονισμός

moderation-unnamed = Κοινότητα

moderation-epoch = Εποχή { $epoch }

moderation-close = Κλείσιμο

moderation-tab-members = Μέλη

moderation-tab-policies = Πολιτικές

moderation-search = Αναζήτηση μελών...

moderation-ago-unknown = άγνωστο

moderation-ago-seconds = { $count }δ

moderation-ago-minutes = { $count }λ

moderation-ago-hours = { $count }ω

moderation-ago-days = { $count }ημ

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }χρ

moderation-raid = { $count ->
    [one] Raid: επισημάνθηκε { $count } λογαριασμός.
   *[other] Raid: επισημάνθηκαν { $count } λογαριασμοί.
}

moderation-raid-cohort = { $count } έγραψαν «{ $sample }».

moderation-raid-burst = { $count } μπήκαν μέσα σε { $span }.

moderation-raid-unticked = Δεν είναι επιλεγμένοι, άρα είναι αυτοί που θα αφαιρεθούν.

moderation-publishing = Γίνεται δημοσίευση. Άφησέ το ανοιχτό μέχρι να τελειώσει.

moderation-stat-members = Μέλη

moderation-stat-trusted = Έμπιστα

moderation-stat-staff = Ομάδα

moderation-stat-flagged = Ύποπτα

moderation-filter-all = Όλα

moderation-filter-removing = Προς αφαίρεση

moderation-filter-staying = Μένουν

moderation-kept-note = Αρχικά μένουν όλοι. Αποεπίλεξε όποιον θέλεις να χάσει την πρόσβαση στην επόμενη ανανέωση.

moderation-no-match = Δεν βρέθηκε κανένα μέλος.

moderation-protected = Προστατεύεται

moderation-badge-owner = Ιδιοκτήτης

moderation-badge-you = Εσύ

moderation-badge-staff = Ομάδα

moderation-badge-regular = Τακτικό

moderation-badge-check = Προσοχή

moderation-meta-here = εδώ <b>{ $age }</b>

moderation-meta-age-unknown = άγνωστο από πότε

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> μην.
   *[other] <b>{ $count }</b> μην.
}

moderation-meta-distinct = <b>{ $count }</b> διαφορετικά

moderation-meta-via = μέσω { $label }

moderation-staying = <b>{ $count }</b> μένουν

moderation-removing = <b>{ $count }</b> προς αφαίρεση

moderation-banlist = αποκλεισμοί { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Ανάκληση { $count } πρόσκλησης
   *[other] Ανάκληση { $count } προσκλήσεων
}

moderation-no-invites = Δεν υπάρχουν σύνδεσμοι πρόσκλησης

moderation-remove-rotate = Αφαίρεση { $count } και ανανέωση

moderation-rotate = Ανανέωση κλειδιών

moderation-ban-rotate-count = Αποκλεισμός { $count } και ανανέωση

moderation-ban-rotate = Αποκλεισμός και ανανέωση

moderation-banlist-full = { $room ->
    [one] Η λίστα αποκλεισμών χωράει { $max } και έχει μόνο { $room } ελεύθερη θέση. Προτίμησε την «Ανανέωση κλειδιών», που δεν έχει όριο.
   *[other] Η λίστα αποκλεισμών χωράει { $max } και έχει μόνο { $room } ελεύθερες θέσεις. Προτίμησε την «Ανανέωση κλειδιών», που δεν έχει όριο.
}

moderation-revoke-title = Ανάκληση όλων των συνδέσμων πρόσκλησης

moderation-revoke-text = { $count ->
    [one] Να ανακληθεί ο δημόσιος σύνδεσμος πρόσκλησης; Όποιος τον έχει δεν θα μπορεί πλέον να μπει. Τα σημερινά μέλη δεν επηρεάζονται.
   *[other] Να ανακληθούν και οι { $count } δημόσιοι σύνδεσμοι πρόσκλησης; Όποιος έχει κάποιον δεν θα μπορεί πλέον να μπει. Τα σημερινά μέλη δεν επηρεάζονται.
}

moderation-remove-title = Αφαίρεση μελών και ανανέωση

moderation-remove-text = { $count ->
    [one] Θα αφαιρεθεί { $count } μέλος και θα φτιαχτούν νέα κλειδιά για όσους μένουν ({ $kept }). Θα φύγει από τη λίστα μελών και θα χάσει την πρόσβαση, χωρίς να αποκλειστεί.
   *[other] Θα αφαιρεθούν { $count } μέλη και θα φτιαχτούν νέα κλειδιά για όσους μένουν ({ $kept }). Θα φύγουν από τη λίστα μελών και θα χάσουν την πρόσβαση, χωρίς να αποκλειστούν.
}

moderation-remove-slow = Δημοσιεύεται μία αφαίρεση για κάθε μέλος, οπότε για { $count } θα πάρει λίγη ώρα.

moderation-rotate-title = Ανανέωση κλειδιών

moderation-rotate-text = Φτιάχνει νέα κλειδιά για όλους όσοι είναι τώρα στην κοινότητα. Χρησιμοποίησέ το αν διέρρευσε κάποιος σύνδεσμος πρόσκλησης αλλά όλα τα μέλη είναι γνήσια.

moderation-links-live = { $count ->
    [one] 1 σύνδεσμος πρόσκλησης είναι ακόμη ενεργός. Όποιος τον έχει μπορεί να ξαναμπεί αμέσως μετά. Ανακάλεσέ τον πρώτα.
   *[other] { $count } σύνδεσμοι πρόσκλησης είναι ακόμη ενεργοί. Όποιος έχει κάποιον μπορεί να ξαναμπεί αμέσως μετά. Ανακάλεσέ τους πρώτα.
}

moderation-ban-title = Αποκλεισμός και ανανέωση

moderation-ban-text = { $count ->
    [one] Θα αποκλειστεί { $count } μέλος και θα ανανεωθούν τα κλειδιά χωρίς αυτό. Μπαίνει στη λίστα αποκλεισμών, χάνει κάθε ρόλο και δεν μπορεί να ξαναμπεί μέχρι να αρθεί ο αποκλεισμός.
   *[other] Θα αποκλειστούν { $count } μέλη και θα ανανεωθούν τα κλειδιά χωρίς αυτά. Μπαίνουν στη λίστα αποκλεισμών, χάνουν κάθε ρόλο και δεν μπορούν να ξαναμπούν μέχρι να αρθεί ο αποκλεισμός.
}

moderation-revoking = Ανάκληση συνδέσμων πρόσκλησης…

moderation-revoked = { $count ->
    [one] Ανακλήθηκε { $count } σύνδεσμος πρόσκλησης
   *[other] Ανακλήθηκαν { $count } σύνδεσμοι πρόσκλησης
}

moderation-revoked-some = Ανακλήθηκαν { $count }, απέτυχαν { $failed }

moderation-revoke-failed = Η ανάκληση απέτυχε

moderation-banning = Αποκλεισμός { $count }…

moderation-removing-progress = Αφαίρεση { $done }/{ $total }

moderation-removing-percent = { $percent }%. Άφησέ το ανοιχτό μέχρι να τελειώσει.

moderation-rotating = Ανανέωση κλειδιών…

moderation-banned = Αποκλείστηκαν { $count } και ανανεώθηκαν τα κλειδιά.

moderation-removed = Αφαιρέθηκαν { $count } και ανανεώθηκαν τα κλειδιά.

moderation-removed-refused = Αφαιρέθηκαν { $count } και ανανεώθηκαν τα κλειδιά. Δεν αφαιρέθηκαν: { $refused }.

moderation-rotated = Τα κλειδιά ανανεώθηκαν.

moderation-ban-failed = Ο αποκλεισμός απέτυχε

moderation-ban-unrotated = Ο αποκλεισμός έγινε, αλλά τα κλειδιά ΔΕΝ ανανεώθηκαν

moderation-ban-unrotated-text = { $count ->
    [one] { $count } λογαριασμός αποκλείστηκε και δεν μπορεί να γράψει. Έχει όμως ακόμη το σημερινό κλειδί και μπορεί να ΔΙΑΒΑΖΕΙ μέχρι να ανανεωθούν τα κλειδιά. Για να ολοκληρωθεί, πάτησε «Ανανέωση κλειδιών».
   *[other] { $count } λογαριασμοί αποκλείστηκαν και δεν μπορούν να γράψουν. Έχουν όμως ακόμη το σημερινό κλειδί και μπορούν να ΔΙΑΒΑΖΟΥΝ μέχρι να ανανεωθούν τα κλειδιά. Για να ολοκληρωθεί, πάτησε «Ανανέωση κλειδιών».
}

moderation-remove-failed = Η αφαίρεση δεν ολοκληρώθηκε

moderation-no-data = Δεν υπάρχουν δεδομένα συντονισμού.
