### el: machine-drafted, awaiting review by native speakers.

moderation-title = Εποπτεία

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

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }έ

moderation-raid = { $count ->
    [one] Raid: { $count } λογαριασμός επισημάνθηκε.
   *[other] Raid: { $count } λογαριασμοί επισημάνθηκαν.
}

moderation-raid-cohort = { $count } δημοσίευσαν “{ $sample }”.

moderation-raid-burst = { $count } μπήκαν με διαφορά { $span } μεταξύ τους.

moderation-raid-unticked = Ξεκινούν χωρίς επιλογή, άρα είναι αυτοί που αφαιρούνται.

moderation-publishing = Δημοσίευση. Αφήστε το ανοιχτό μέχρι να ολοκληρωθεί.

moderation-stat-members = Μέλη

moderation-stat-trusted = Αξιόπιστα

moderation-stat-staff = Προσωπικό

moderation-stat-flagged = Επισημασμένα

moderation-filter-all = Όλοι

moderation-filter-removing = Αφαιρούνται

moderation-filter-staying = Παραμένουν

moderation-kept-note = Όλοι διατηρούνται από προεπιλογή. Αποεπιλέξτε κάποιον για να αποκοπεί στην επόμενη εναλλαγή.

moderation-no-match = Κανένα μέλος δεν ταιριάζει.

moderation-protected = Προστατευμένο

moderation-badge-owner = Ιδιοκτήτης

moderation-badge-you = Εσείς

moderation-badge-staff = Προσωπικό

moderation-badge-regular = Τακτικό

moderation-badge-check = Έλεγχος

moderation-meta-here = εδώ <b>{ $age }</b>

moderation-meta-age-unknown = άγνωστη ηλικία

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> μην.
   *[other] <b>{ $count }</b> μην.
}

moderation-meta-distinct = <b>{ $count }</b> διαφορετικά

moderation-meta-via = μέσω { $label }

moderation-staying = <b>{ $count }</b> παραμένουν

moderation-removing = <b>{ $count }</b> αφαιρούνται

moderation-banlist = λίστα αποκλεισμών { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Ανάκληση { $count } πρόσκλησης
   *[other] Ανάκληση { $count } προσκλήσεων
}

moderation-no-invites = Κανένας σύνδεσμος πρόσκλησης

moderation-remove-rotate = Αφαίρεση { $count } και εναλλαγή

moderation-rotate = Εναλλαγή κλειδιών

moderation-ban-rotate-count = Αποκλεισμός { $count } και εναλλαγή

moderation-ban-rotate = Αποκλεισμός και εναλλαγή

moderation-banlist-full = { $room ->
    [one] Η λίστα αποκλεισμών χωράει { $max }· μόνο { $room } θέση είναι ελεύθερη. Κάντε εναλλαγή: δεν έχει όριο.
   *[other] Η λίστα αποκλεισμών χωράει { $max }· μόνο { $room } θέσεις είναι ελεύθερες. Κάντε εναλλαγή: δεν έχει όριο.
}

moderation-revoke-title = Ανάκληση όλων των συνδέσμων πρόσκλησης

moderation-revoke-text = { $count ->
    [one] Απόσυρση του δημόσιου συνδέσμου πρόσκλησης; Όποιος τον έχει δεν θα μπορεί πλέον να συμμετέχει. Τα υπάρχοντα μέλη δεν επηρεάζονται.
   *[other] Απόσυρση και των { $count } δημόσιων συνδέσμων πρόσκλησης; Όποιος έχει έναν δεν θα μπορεί πλέον να συμμετέχει. Τα υπάρχοντα μέλη δεν επηρεάζονται.
}

moderation-remove-title = Αφαίρεση μελών και εναλλαγή

moderation-remove-text = { $count ->
    [one] Αφαίρεση { $count } μέλους από την κοινότητα και δημιουργία νέας εποχής που μπορούν να ακολουθήσουν μόνο τα { $kept } υπόλοιπα. Αφαιρείται από τη λίστα μελών όλων και χάνει την πρόσβαση, χωρίς να αποκλειστεί.
   *[other] Αφαίρεση { $count } μελών από την κοινότητα και δημιουργία νέας εποχής που μπορούν να ακολουθήσουν μόνο τα { $kept } υπόλοιπα. Αφαιρούνται από τη λίστα μελών όλων και χάνουν την πρόσβαση, χωρίς να αποκλειστούν.
}

moderation-remove-slow = Δημοσιεύεται μία αφαίρεση ανά μέλος, οπότε για { $count } θα πάρει λίγη ώρα.

moderation-rotate-title = Εναλλαγή κλειδιών

moderation-rotate-text = Δημιουργία νέας εποχής για όλους όσοι είναι τώρα στην κοινότητα. Χρησιμοποιήστε το όταν διέρρευσε σύνδεσμος πρόσκλησης αλλά όλα τα μέλη είναι αληθινά.

moderation-links-live = { $count ->
    [one] 1 σύνδεσμος πρόσκλησης είναι ακόμη ενεργός. Όποιος τον έχει μπορεί να ξαναμπεί αμέσως μετά. Ανακαλέστε τον πρώτα.
   *[other] { $count } σύνδεσμοι πρόσκλησης είναι ακόμη ενεργοί. Όποιος έχει έναν μπορεί να ξαναμπεί αμέσως μετά. Ανακαλέστε τους πρώτα.
}

moderation-ban-title = Αποκλεισμός και εναλλαγή

moderation-ban-text = { $count ->
    [one] Αποκλεισμός { $count } μέλους και εναλλαγή των κλειδιών γύρω του. Προστίθεται στη λίστα αποκλεισμών, χάνει κάθε ρόλο και δεν μπορεί να ξαναμπεί μέχρι να αρθεί ο αποκλεισμός.
   *[other] Αποκλεισμός { $count } μελών και εναλλαγή των κλειδιών γύρω τους. Προστίθενται στη λίστα αποκλεισμών, χάνουν κάθε ρόλο και δεν μπορούν να ξαναμπούν μέχρι να αρθεί ο αποκλεισμός.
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

moderation-removing-percent = { $percent }% — αφήστε το ανοιχτό μέχρι να ολοκληρωθεί.

moderation-rotating = Εναλλαγή κλειδιών…

moderation-banned = Αποκλείστηκαν { $count } και έγινε εναλλαγή.

moderation-removed = Αφαιρέθηκαν { $count } και έγινε εναλλαγή.

moderation-removed-refused = Αφαιρέθηκαν { $count } και έγινε εναλλαγή. { $refused } αρνήθηκαν.

moderation-rotated = Έγινε εναλλαγή κλειδιών.

moderation-ban-failed = Ο αποκλεισμός απέτυχε

moderation-ban-unrotated = Αποκλείστηκε, αλλά ΔΕΝ έγινε εναλλαγή κλειδιών

moderation-ban-unrotated-text = { $count ->
    [one] Ο { $count } λογαριασμός αποκλείστηκε και δεν μπορεί να δημοσιεύει. Έχει ακόμη το τρέχον κλειδί και μπορεί να ΔΙΑΒΑΖΕΙ μέχρι να γίνει εναλλαγή. Χρησιμοποιήστε την Εναλλαγή κλειδιών για να ολοκληρωθεί.
   *[other] Οι { $count } λογαριασμοί αποκλείστηκαν και δεν μπορούν να δημοσιεύουν. Έχουν ακόμη το τρέχον κλειδί και μπορούν να ΔΙΑΒΑΖΟΥΝ μέχρι να γίνει εναλλαγή. Χρησιμοποιήστε την Εναλλαγή κλειδιών για να ολοκληρωθεί.
}

moderation-remove-failed = Δεν ήταν δυνατή η ολοκλήρωση της αφαίρεσης

moderation-no-data = Δεν υπάρχουν δεδομένα εποπτείας.
