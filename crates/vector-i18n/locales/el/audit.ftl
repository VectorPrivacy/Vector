### el: machine-drafted, awaiting review by native speakers.

audit-family-all = Όλες οι ενέργειες

audit-family-community = Κοινότητα

audit-family-roles = Ρόλοι

audit-family-members = Μέλη

audit-family-channels = Κανάλια

audit-family-messages = Μηνύματα

audit-family-voice = Φωνή

audit-someone = Κάποιος

audit-deleted-role = ένας διαγραμμένος ρόλος

audit-private-channel = ένα ιδιωτικό κανάλι

audit-unknown-category = μια κατηγορία

audit-permission-unknown = Δικαίωμα { $bit }

audit-community-create = { $actor } δημιούργησε την κοινότητα

audit-community-update = { $actor } ενημέρωσε την κοινότητα

audit-roles-activate = { $actor } πέρασε την κοινότητα στους νέους ρόλους

audit-everyone-update = { $actor } άλλαξε τι επιτρέπεται στον ρόλο { $role }

audit-role-create = { $actor } δημιούργησε τον ρόλο { $role }

audit-role-update = { $actor } ενημέρωσε τον ρόλο { $role }

audit-role-delete = { $actor } διέγραψε τον ρόλο { $role }

audit-member-role-give = { $actor } έδωσε στο μέλος { $member } τον ρόλο { $role }

audit-member-role-take = { $actor } αφαίρεσε τον ρόλο { $role } από το μέλος { $member }

audit-member-roles-update = { $actor } άλλαξε τους ρόλους του μέλους { $member }

audit-member-ban = { $actor } απέκλεισε το μέλος { $member }

audit-member-unban = { $actor } ήρε τον αποκλεισμό του μέλους { $member }

audit-banlist-update = { $actor } ενημέρωσε τη λίστα αποκλεισμών

audit-member-kick = { $actor } απέβαλε το μέλος { $member }

audit-member-timeout = { $actor } έδωσε τάιμ άουτ στο μέλος { $member }

audit-member-timeout-until = { $actor } έδωσε τάιμ άουτ στο μέλος { $member } έως { $until }

audit-member-timeout-remove = { $actor } ακύρωσε το τάιμ άουτ του μέλους { $member }

audit-nick-set-own = { $actor } άλλαξε ψευδώνυμο σε { $nick }

audit-nick-set = { $actor } άλλαξε το ψευδώνυμο του μέλους { $member } σε { $nick }

audit-nick-remove-own = { $actor } αφαίρεσε το ψευδώνυμό του

audit-nick-remove = { $actor } αφαίρεσε το ψευδώνυμο του μέλους { $member }

audit-channel-create = { $actor } δημιούργησε το κανάλι { $channel }

audit-channel-create-private = { $actor } δημιούργησε το ιδιωτικό κανάλι { $channel }

audit-channel-create-voice = { $actor } δημιούργησε το φωνητικό κανάλι { $channel }

audit-channel-create-private-voice = { $actor } δημιούργησε το ιδιωτικό φωνητικό κανάλι { $channel }

audit-channel-update = { $actor } ενημέρωσε το κανάλι { $channel }

audit-channel-delete = { $actor } διέγραψε το κανάλι { $channel }

audit-category-create = { $actor } δημιούργησε την κατηγορία { $category }

audit-category-update = { $actor } ενημέρωσε την κατηγορία { $category }

audit-category-delete = { $actor } διέγραψε την κατηγορία { $category }

audit-overwrite-create = { $actor } όρισε δικαιώματα για { $target } στο { $channel }

audit-overwrite-update = { $actor } άλλαξε τα δικαιώματα για { $target } στο { $channel }

audit-overwrite-delete = { $actor } καθάρισε τα δικαιώματα για { $target } στο { $channel }

audit-channel-sync = { $actor } συγχρόνισε το { $channel } με την κατηγορία { $category }

audit-channel-unsync = { $actor } σταμάτησε τον συγχρονισμό του { $channel } με την κατηγορία του

audit-message-pin = { $actor } καρφίτσωσε ένα μήνυμα στο { $channel } (από { $author })

audit-message-unpin = { $actor } ξεκαρφίτσωσε ένα μήνυμα στο { $channel } (από { $author })

audit-pins-update = { $actor } άλλαξε τα καρφιτσωμένα στο { $channel }

audit-message-delete = { $actor } διέγραψε ένα μήνυμα στο { $channel } (από { $author })

audit-invite-create = { $count ->
    [one] { $actor } δημιούργησε έναν σύνδεσμο πρόσκλησης
   *[other] { $actor } δημιούργησε { $count } συνδέσμους πρόσκλησης
}

audit-invite-delete = { $count ->
    [one] { $actor } ανακάλεσε έναν σύνδεσμο πρόσκλησης
   *[other] { $actor } ανακάλεσε { $count } συνδέσμους πρόσκλησης
}

audit-keys-lockdown = { $actor } κλείδωσε την κοινότητα και ανανέωσε τα κλειδιά της

audit-keys-rotate = { $actor } ανανέωσε τα κλειδιά της κοινότητας

audit-voice-mute = { $actor } έβαλε σε σίγαση το μέλος { $member } στο { $channel }

audit-voice-unmute = { $actor } έβγαλε από τη σίγαση το μέλος { $member } στο { $channel }

audit-voice-deafen = { $actor } έκλεισε τον ήχο για το μέλος { $member } στο { $channel }

audit-voice-undeafen = { $actor } άνοιξε τον ήχο για το μέλος { $member } στο { $channel }

audit-voice-move = { $actor } μετακίνησε το μέλος { $member } στο { $channel }

audit-voice-disconnect = { $actor } αποσύνδεσε το μέλος { $member } από το { $channel }

audit-unknown = { $actor } έκανε μια αλλαγή

audit-view-chat = Κείμενο

audit-view-voice = Φωνή

audit-view-forum = Φόρουμ

audit-colour-none = κανένα

audit-detail-rename = Όνομα: { $old } → { $new }

audit-detail-name = Όνομα: { $new }

audit-detail-description = Άλλαξε την περιγραφή

audit-detail-description-removed = Αφαίρεσε την περιγραφή

audit-detail-topic = Θέμα: { $topic }

audit-detail-topic-removed = Αφαίρεσε το θέμα

audit-detail-icon-added = Πρόσθεσε το εικονίδιο

audit-detail-icon-removed = Αφαίρεσε το εικονίδιο

audit-detail-icon-changed = Άλλαξε το εικονίδιο

audit-detail-banner-added = Πρόσθεσε το banner

audit-detail-banner-removed = Αφαίρεσε το banner

audit-detail-banner-changed = Άλλαξε το banner

audit-detail-landing = Τα νέα μέλη ξεκινούν στο { $channel }

audit-detail-landing-default = Τα νέα μέλη ξεκινούν στο προεπιλεγμένο κανάλι

audit-detail-system-off = Απενεργοποίησε τα μηνύματα εισόδου και αποχώρησης

audit-detail-system = Τα μηνύματα εισόδου και αποχώρησης πηγαίνουν στο { $channel }

audit-detail-system-default = Τα μηνύματα εισόδου και αποχώρησης πηγαίνουν στο προεπιλεγμένο κανάλι

audit-detail-relay-added = Πρόσθεσε το relay { $relay }

audit-detail-relay-removed = Αφαίρεσε το relay { $relay }

audit-detail-voice-relay-added = Πρόσθεσε το relay φωνής { $relay }

audit-detail-voice-relay-removed = Αφαίρεσε το relay φωνής { $relay }

audit-detail-recolour = Χρώμα: { $old } → { $new }

audit-detail-colour = Χρώμα: { $new }

audit-detail-permissions = Δικαιώματα: { $list }

audit-detail-granted = Δόθηκαν: { $list }

audit-detail-revoked = Αφαιρέθηκαν: { $list }

audit-detail-allowed = Επιτρέπονται: { $list }

audit-detail-unallowed = Δεν επιτρέπονται πλέον: { $list }

audit-detail-denied = Απαγορεύονται: { $list }

audit-detail-undenied = Δεν απαγορεύονται πλέον: { $list }

audit-detail-position = Άλλαξε τη θέση του στη λίστα

audit-detail-display = Εμφανίζεται ξεχωριστά στη λίστα μελών

audit-detail-display-off = Δεν εμφανίζεται πλέον ξεχωριστά στη λίστα μελών

audit-detail-mentionable = Μπορεί να τον αναφέρει ο καθένας

audit-detail-mentionable-off = Δεν μπορεί πλέον να τον αναφέρει ο καθένας

audit-detail-view = Τύπος: { $old } → { $new }

audit-detail-private = Το έκανε ιδιωτικό

audit-detail-moved = Μετακινήθηκε στην κατηγορία { $category }

audit-detail-uncategorised = Βγήκε από την κατηγορία του

audit-detail-role-added = Προστέθηκε: { $role }

audit-detail-role-removed = Αφαιρέθηκε: { $role }

audit-detail-no-roles = Δεν έχει ρόλους

audit-detail-roles = Έχει: { $roles }

audit-detail-renick = Ψευδώνυμο: { $old } → { $new }

audit-detail-nick-removed = Πριν: { $old }

audit-detail-no-bans = Δεν υπάρχουν αποκλεισμένα μέλη

audit-detail-bans = Αποκλεισμένα μέλη: { $members }

audit-detail-partial = Όταν ανανεώθηκαν τα κλειδιά της κοινότητας, το παλιότερο ιστορικό συμπτύχθηκε, οπότε δεν ξέρουμε τι ακριβώς άλλαξε εδώ.

audit-just-now = Μόλις τώρα

audit-minutes-ago = { $count ->
    [one] Πριν από ένα λεπτό
   *[other] Πριν από { $count } λεπτά
}

audit-today-at = Σήμερα στις { $time }

audit-yesterday-at = Χθες στις { $time }
