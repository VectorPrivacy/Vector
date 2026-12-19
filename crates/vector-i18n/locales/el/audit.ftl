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

audit-community-create = Ο/Η { $actor } δημιούργησε την κοινότητα

audit-community-update = Ο/Η { $actor } ενημέρωσε την κοινότητα

audit-roles-activate = Ο/Η { $actor } άλλαξε την κοινότητα στους νέους ρόλους της

audit-everyone-update = Ο/Η { $actor } άλλαξε τι μπορεί να κάνει το { $role }

audit-role-create = Ο/Η { $actor } δημιούργησε τον ρόλο { $role }

audit-role-update = Ο/Η { $actor } ενημέρωσε τον ρόλο { $role }

audit-role-delete = Ο/Η { $actor } διέγραψε τον ρόλο { $role }

audit-member-role-give = Ο/Η { $actor } έδωσε στον/στην { $member } τον ρόλο { $role }

audit-member-role-take = Ο/Η { $actor } αφαίρεσε τον ρόλο { $role } από τον/την { $member }

audit-member-roles-update = Ο/Η { $actor } άλλαξε τους ρόλους του/της { $member }

audit-member-ban = Ο/Η { $actor } απέκλεισε τον/την { $member }

audit-member-unban = Ο/Η { $actor } ήρε τον αποκλεισμό του/της { $member }

audit-banlist-update = Ο/Η { $actor } ενημέρωσε τη λίστα αποκλεισμών

audit-member-kick = Ο/Η { $actor } απέβαλε τον/την { $member }

audit-member-timeout = Ο/Η { $actor } απέκλεισε προσωρινά τον/την { $member }

audit-member-timeout-until = Ο/Η { $actor } απέκλεισε προσωρινά τον/την { $member } έως { $until }

audit-member-timeout-remove = Ο/Η { $actor } ήρε τον προσωρινό αποκλεισμό του/της { $member }

audit-nick-set-own = Ο/Η { $actor } όρισε το ψευδώνυμό του/της σε { $nick }

audit-nick-set = Ο/Η { $actor } όρισε το ψευδώνυμο του/της { $member } σε { $nick }

audit-nick-remove-own = Ο/Η { $actor } αφαίρεσε το ψευδώνυμό του/της

audit-nick-remove = Ο/Η { $actor } αφαίρεσε το ψευδώνυμο του/της { $member }

audit-channel-create = Ο/Η { $actor } δημιούργησε το κανάλι { $channel }

audit-channel-create-private = Ο/Η { $actor } δημιούργησε το ιδιωτικό κανάλι { $channel }

audit-channel-create-voice = Ο/Η { $actor } δημιούργησε το κανάλι φωνής { $channel }

audit-channel-create-private-voice = Ο/Η { $actor } δημιούργησε το ιδιωτικό κανάλι φωνής { $channel }

audit-channel-update = Ο/Η { $actor } ενημέρωσε το { $channel }

audit-channel-delete = Ο/Η { $actor } διέγραψε το κανάλι { $channel }

audit-category-create = Ο/Η { $actor } δημιούργησε την κατηγορία { $category }

audit-category-update = Ο/Η { $actor } ενημέρωσε την κατηγορία { $category }

audit-category-delete = Ο/Η { $actor } διέγραψε την κατηγορία { $category }

audit-overwrite-create = Ο/Η { $actor } όρισε δικαιώματα για το { $target } στο { $channel }

audit-overwrite-update = Ο/Η { $actor } άλλαξε δικαιώματα για το { $target } στο { $channel }

audit-overwrite-delete = Ο/Η { $actor } εκκαθάρισε τα δικαιώματα για το { $target } στο { $channel }

audit-channel-sync = Ο/Η { $actor } συγχρόνισε το { $channel } με το { $category }

audit-channel-unsync = Ο/Η { $actor } διέκοψε τον συγχρονισμό του { $channel } με την κατηγορία του

audit-message-pin = Ο/Η { $actor } καρφίτσωσε ένα μήνυμα του/της { $author } στο { $channel }

audit-message-unpin = Ο/Η { $actor } ξεκαρφίτσωσε ένα μήνυμα του/της { $author } στο { $channel }

audit-pins-update = Ο/Η { $actor } άλλαξε τα καρφιτσωμένα στο { $channel }

audit-message-delete = Ο/Η { $actor } διέγραψε ένα μήνυμα του/της { $author } στο { $channel }

audit-invite-create = { $count ->
    [one] Ο/Η { $actor } δημιούργησε έναν σύνδεσμο πρόσκλησης
   *[other] Ο/Η { $actor } δημιούργησε { $count } συνδέσμους πρόσκλησης
}

audit-invite-delete = { $count ->
    [one] Ο/Η { $actor } ανακάλεσε έναν σύνδεσμο πρόσκλησης
   *[other] Ο/Η { $actor } ανακάλεσε { $count } συνδέσμους πρόσκλησης
}

audit-keys-lockdown = Ο/Η { $actor } κλείδωσε την κοινότητα και έκανε εναλλαγή των κλειδιών της

audit-keys-rotate = Ο/Η { $actor } έκανε εναλλαγή των κλειδιών της κοινότητας

audit-voice-mute = Ο/Η { $actor } έβαλε σε σίγαση τον/την { $member } στο { $channel }

audit-voice-unmute = Ο/Η { $actor } κατήργησε τη σίγαση του/της { $member } στο { $channel }

audit-voice-deafen = Ο/Η { $actor } έβαλε σε σίγαση ήχου τον/την { $member } στο { $channel }

audit-voice-undeafen = Ο/Η { $actor } κατήργησε τη σίγαση ήχου του/της { $member } στο { $channel }

audit-voice-move = Ο/Η { $actor } μετακίνησε τον/την { $member } στο { $channel }

audit-voice-disconnect = Ο/Η { $actor } αποσύνδεσε τον/την { $member } από το { $channel }

audit-unknown = Ο/Η { $actor } έκανε μια αλλαγή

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

audit-detail-system-off = Απενεργοποίησε τα μηνύματα συμμετοχής και αποχώρησης

audit-detail-system = Τα μηνύματα συμμετοχής και αποχώρησης πηγαίνουν στο { $channel }

audit-detail-system-default = Τα μηνύματα συμμετοχής και αποχώρησης πηγαίνουν στο προεπιλεγμένο κανάλι

audit-detail-relay-added = Πρόσθεσε το relay { $relay }

audit-detail-relay-removed = Αφαίρεσε το relay { $relay }

audit-detail-voice-relay-added = Πρόσθεσε το relay φωνής { $relay }

audit-detail-voice-relay-removed = Αφαίρεσε το relay φωνής { $relay }

audit-detail-recolour = Χρώμα: { $old } → { $new }

audit-detail-colour = Χρώμα: { $new }

audit-detail-permissions = Δικαιώματα: { $list }

audit-detail-granted = Παραχωρήθηκαν: { $list }

audit-detail-revoked = Ανακλήθηκαν: { $list }

audit-detail-allowed = Επιτρέπονται: { $list }

audit-detail-unallowed = Δεν επιτρέπονται πλέον: { $list }

audit-detail-denied = Απαγορεύονται: { $list }

audit-detail-undenied = Δεν απαγορεύονται πλέον: { $list }

audit-detail-position = Μετακινήθηκε στη λίστα

audit-detail-display = Εμφανίζεται ξεχωριστά στη λίστα μελών

audit-detail-display-off = Δεν εμφανίζεται πλέον ξεχωριστά στη λίστα μελών

audit-detail-mentionable = Μπορεί να αναφερθεί από οποιονδήποτε

audit-detail-mentionable-off = Δεν μπορεί πλέον να αναφερθεί από όλους

audit-detail-view = Τύπος: { $old } → { $new }

audit-detail-private = Έγινε ιδιωτικό

audit-detail-moved = Μετακινήθηκε στο { $category }

audit-detail-uncategorised = Βγήκε από την κατηγορία του

audit-detail-role-added = Προστέθηκε το { $role }

audit-detail-role-removed = Αφαιρέθηκε το { $role }

audit-detail-no-roles = Δεν έχει ρόλους

audit-detail-roles = Έχει: { $roles }

audit-detail-renick = Ψευδώνυμο: { $old } → { $new }

audit-detail-nick-removed = Ήταν { $old }

audit-detail-no-bans = Κανείς δεν είναι αποκλεισμένος

audit-detail-bans = Αποκλεισμένοι: { $members }

audit-detail-partial = Ό,τι προηγήθηκε συμπιέστηκε όταν έγινε εναλλαγή των κλειδιών της κοινότητας, οπότε δεν είναι γνωστό τι άλλαξε.

audit-just-now = Μόλις τώρα

audit-minutes-ago = { $count ->
    [one] Πριν από ένα λεπτό
   *[other] Πριν από { $count } λεπτά
}

audit-today-at = Σήμερα στις { $time }

audit-yesterday-at = Χθες στις { $time }
