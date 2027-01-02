### fr-CA: machine-drafted, awaiting review by native speakers.

### La console de modération : ses membres, l’alerte de raid, et les actions de retrait et de bannissement.

## Header and tabs

# Shown over the community's name, in capitals
moderation-title = Modération
# Stands in for a community with no name
moderation-unnamed = Communauté
# $epoch is the community's key generation, a number.
moderation-epoch = Version des clés { $epoch }
moderation-close = Fermer
moderation-tab-members = Membres
moderation-tab-policies = Politiques
moderation-search = Rechercher des membres…

## Lengths of time, written short: 5s, 3m, 2h, 4d, 1.5y

moderation-ago-unknown = inconnu
# $count is a number of seconds.
moderation-ago-seconds = { $count } s
# $count is a number of minutes.
moderation-ago-minutes = { $count } min
# $count is a number of hours.
moderation-ago-hours = { $count } h
# $count is a number of days.
moderation-ago-days = { $count } j
# $count is a number of years, with one decimal place.
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } a

## The raid warning

# $count is how many accounts look like raiders.
moderation-raid = { $count ->
    [one] Raid : { $count } compte signalé.
    [many] Raid : { $count } comptes signalés.
   *[other] Raid : { $count } comptes signalés.
}
# $count is how many accounts posted the same thing, $sample the start of what they posted.
moderation-raid-cohort = { $count } ont écrit « { $sample } ».
# $count is how many joined, $span how close together, such as 3m.
moderation-raid-burst = { $count } sont arrivés en l’espace de { $span }.
moderation-raid-unticked = Ils apparaissent décochés : ce sont les comptes qui seront retirés.
moderation-publishing = Publication en cours. Laissez ceci ouvert jusqu’à la fin.

## Counts across the top, shown in capitals

moderation-stat-members = Membres
moderation-stat-trusted = De confiance
moderation-stat-staff = Équipe
moderation-stat-flagged = Signalés

## The member list

moderation-filter-all = Tout le monde
moderation-filter-removing = Retirés
moderation-filter-staying = Conservés
moderation-kept-note = Par défaut, tout le monde reste. Décochez quelqu’un pour qu’il perde l’accès au prochain renouvellement des clés.
moderation-no-match = Aucun membre ne correspond.
# A member's protection, when the reason isn't given
moderation-protected = Protégé
# Badges beside a member, shown in capitals
moderation-badge-owner = Propriétaire
moderation-badge-you = Vous
moderation-badge-staff = Équipe
moderation-badge-regular = Habitué
moderation-badge-check = À vérifier
# How long a member has been here. $age is short, such as 3d. The <b> part is emphasised.
moderation-meta-here = ici depuis <b>{ $age }</b>
moderation-meta-age-unknown = ancienneté inconnue
# How many messages a member has sent. The <b> part is emphasised.
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> msg
    [many] <b>{ $count }</b> msg
   *[other] <b>{ $count }</b> msg
}
# How many of a member's messages differ from each other. The <b> part is emphasised.
moderation-meta-distinct = <b>{ $count }</b> distincts
# $label is the name of the invite link they joined through.
moderation-meta-via = via { $label }

## The footer

# $count is how many members stay. The <b> part is emphasised.
moderation-staying = <b>{ $count }</b> conservés
# $count is how many members are being removed. The <b> part is emphasised.
moderation-removing = <b>{ $count }</b> retirés
# How full the banlist is. $count is how many are banned, $max the most it holds.
moderation-banlist = liste des bannis { $count }/{ $max }
# $count is how many live invite links there are.
moderation-revoke = { $count ->
    [one] Révoquer { $count } invitation
    [many] Révoquer { $count } invitations
   *[other] Révoquer { $count } invitations
}
moderation-no-invites = Aucun lien d’invitation
# $count is how many members are being removed.
moderation-remove-rotate = Retirer { $count } et renouveler les clés
moderation-rotate = Renouveler les clés
# $count is how many members are being banned.
moderation-ban-rotate-count = Bannir { $count } et renouveler les clés
moderation-ban-rotate = Bannir et renouveler les clés
# $max is the most the banlist holds, $room how many places are left.
moderation-banlist-full = { $room ->
    [one] La liste des bannis contient { $max } places au maximum et il n’en reste que { $room }. Renouvelez plutôt les clés : il n’y a pas de limite.
   *[other] La liste des bannis contient { $max } places au maximum et il n’en reste que { $room }. Renouvelez plutôt les clés : il n’y a pas de limite.
}

## Confirming an action

moderation-revoke-title = Révoquer tous les liens d’invitation
# $count is how many public invite links there are.
moderation-revoke-text = { $count ->
    [one] Révoquer le lien d’invitation public? Les personnes qui l’ont ne pourront plus s’en servir. Rien ne change pour les membres actuels.
   *[other] Révoquer les { $count } liens d’invitation publics? Les personnes qui en ont un ne pourront plus s’en servir. Rien ne change pour les membres actuels.
}
moderation-remove-title = Retirer des membres et renouveler les clés
# $count is how many members are removed, $kept how many remain.
moderation-remove-text = { $count ->
    [one] { $count } membre est retiré de la communauté et les clés sont renouvelées : seules les { $kept } personnes restantes pourront continuer à lire. Il disparaît de la liste des membres et perd l’accès, sans être banni.
   *[other] { $count } membres sont retirés de la communauté et les clés sont renouvelées : seules les { $kept } personnes restantes pourront continuer à lire. Ils disparaissent de la liste des membres et perdent l’accès, sans être bannis.
}
# $count is how many members are removed.
moderation-remove-slow = Il faut publier un retrait par membre : avec { $count }, cela prendra un moment.
moderation-rotate-title = Renouveler les clés
moderation-rotate-text = Renouvelle les clés pour tous les membres actuels. À utiliser si un lien d’invitation a fuité mais que tous les membres sont de confiance.
# $count is how many invite links still work.
moderation-links-live = { $count ->
    [one] Il reste 1 lien d’invitation actif. Les personnes qui l’ont pourront revenir juste après. Révoquez-le d’abord.
   *[other] Il reste { $count } liens d’invitation actifs. Les personnes qui en ont un pourront revenir juste après. Révoquez-les d’abord.
}
moderation-ban-title = Bannir et renouveler les clés
# $count is how many members are banned.
moderation-ban-text = { $count ->
    [one] { $count } membre est banni et les clés sont renouvelées sans lui. Il est ajouté à la liste des bannis, perd tous ses rôles et ne pourra pas revenir tant que son bannissement n’est pas levé.
   *[other] { $count } membres sont bannis et les clés sont renouvelées sans eux. Ils sont ajoutés à la liste des bannis, perdent tous leurs rôles et ne pourront pas revenir tant que leur bannissement n’est pas levé.
}

## Progress and results

moderation-revoking = Révocation des liens d’invitation…
# $count is how many links were revoked.
moderation-revoked = { $count ->
    [one] { $count } lien d’invitation révoqué
    [many] { $count } liens d’invitation révoqués
   *[other] { $count } liens d’invitation révoqués
}
# $count is how many were revoked, $failed how many couldn't be.
moderation-revoked-some = { $count } révoqués, { $failed } en échec
moderation-revoke-failed = Impossible de révoquer
# $count is how many members are being banned.
moderation-banning = Bannissement de { $count }…
# $done is how many have been removed so far, $total how many in all.
moderation-removing-progress = Retrait { $done }/{ $total }
# $percent is how far it has got.
moderation-removing-percent = { $percent } % — laissez ceci ouvert jusqu’à la fin.
moderation-rotating = Renouvellement des clés…
# $count is how many members were banned.
moderation-banned = { $count } bannis et clés renouvelées.
# $count is how many members were removed.
moderation-removed = { $count } retirés et clés renouvelées.
# $count is how many members were removed, $refused how many refused it.
moderation-removed-refused = { $count } retirés et clés renouvelées. { $refused } n’ont pas pu être retirés.
moderation-rotated = Clés renouvelées.
moderation-ban-failed = Impossible de bannir
moderation-ban-unrotated = Bannissement appliqué, mais les clés n’ont PAS été renouvelées
# $count is how many were banned.
moderation-ban-unrotated-text = { $count ->
    [one] Le compte ({ $count }) est banni et ne peut pas écrire, mais il a encore la clé actuelle et peut LIRE tant que les clés ne sont pas renouvelées. Utilisez « Renouveler les clés » pour terminer.
   *[other] Les { $count } comptes sont bannis et ne peuvent pas écrire, mais ils ont encore la clé actuelle et peuvent LIRE tant que les clés ne sont pas renouvelées. Utilisez « Renouveler les clés » pour terminer.
}
moderation-remove-failed = Impossible de terminer le retrait
moderation-no-data = Aucune donnée de modération.
