### fr-CA: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Téléversement bloqué : { $server } n’a rien accepté pendant { $seconds } s ({ $sent } octets téléversés sur { $total })
core-upload-stalled-received-all-bytes = Téléversement bloqué : { $server } a reçu les { $total } octets mais n’a pas répondu en { $seconds } s
core-upload-request-failed = Le téléversement a échoué : { $error }
core-upload-no-upload-attempts-were = Aucune tentative de téléversement n’a été faite
core-upload-accepted-upload-but-blob = { $server } a accepté le téléversement, mais le fichier ne peut pas être téléchargé ensuite
core-upload-no-media-server-configured = Aucun serveur multimédia n’est configuré.
core-upload-accept-files = { $host } n’accepte pas les fichiers de type { $kind }.
core-upload-refused-files-before = { $host } a déjà refusé des fichiers de { $size }.
core-upload-today-upload-allowance-used = Vous avez atteint la limite de téléversement du jour sur { $host } ({ $used } sur { $limit }). Elle se renouvelle à minuit (UTC).
core-upload-today-s-upload-allowance-on-is = Vous avez atteint la limite de téléversement du jour sur { $host }. Elle se renouvelle à minuit (UTC).
core-upload-storage-full-delete-some = Votre stockage sur { $host } est plein ({ $used } sur { $limit }). Supprimez-y des fichiers ou utilisez un autre serveur.
core-upload-storage-full = Votre stockage sur { $host } est plein.
core-upload-allows-files-up-account = { $host } autorise des fichiers jusqu’à { $limit } pour votre compte.
core-upload-accept-file-large = { $host } n’acceptera pas un fichier aussi volumineux.
core-upload-accept-kind-file = { $host } n’accepte pas ce type de fichier.
core-upload-only-takes-uploads-from = { $host } n’accepte que les téléversements de comptes Vector qu’il connaît déjà. { $detail }
core-upload-rate-limiting-try-again = Trop de requêtes vers { $host }; réessayez dans { $seconds } s.
core-upload-is-rate-limiting-you-try-again = Trop de requêtes vers { $host }; réessayez dans un instant.
core-upload-out-space = { $host } n’a plus d’espace.
core-upload-blocked-file = { $host } a bloqué ce fichier.
core-upload-vector-checking-time-relays = Vector vérifie l’heure auprès de vos relais; réessayez dans un instant.
core-upload-turn-decentralised-clock-settings = Activez Horloge décentralisée dans les Paramètres, ou laissez l’horloge de cet appareil se régler automatiquement.
core-upload-rejected-upload-signature-timestamp = { $host } a refusé le téléversement à cause de l’heure : l’horloge de cet appareil est peut-être mal réglée.
core-upload-rejected-upload-authorization = { $host } n’a pas autorisé le téléversement ({ $detail }).
core-upload-hit-internal-error = { $host } a rencontré une erreur interne.
core-upload-refused-vector-upload-signature = { $host } a refusé la signature de téléversement de Vector ({ $detail }).
core-upload-having-trouble-http = { $host } rencontre des difficultés (HTTP { $status }).
core-upload-request-failed-short = Le téléversement a échoué
core-upload-cancelled = Téléversement annulé
core-upload-stalled = Téléversement bloqué
core-upload-stopped-accepting-file-mid = { $host } a cessé d’accepter le fichier en cours de route.
core-upload-could-not-reached = { $host } est injoignable.
core-upload-altered-file-instead-storing = { $host } a modifié le fichier au lieu de le garder tel quel.
core-upload-no-media-server-is-configured-add = Aucun serveur multimédia n’est configuré. Ajoutez-en un dans Paramètres → Réseau.
core-upload-no-media-server-accepted = Aucun serveur multimédia n’a accepté le fichier :
core-upload-i2p-only-media-servers = I2P uniquement est activé, vos serveurs multimédias sont donc désactivés.
core-upload-take-uploads-from-account = { $host } n’acceptera pas les téléversements de ce compte.
core-upload-allows-files-up = { $host } autorise des fichiers jusqu’à { $bytes }.
core-upload-invalid-server-url = URL de serveur invalide : { $error }
core-upload-clock-slow = D’après { $host }, l’horloge de cet appareil retarde d’environ { $span }. { $hint }
core-upload-clock-fast = D’après { $host }, l’horloge de cet appareil avance d’environ { $span }. { $hint }
core-span-seconds = { $count ->
    [one] { $count } seconde
    [many] { $count } de secondes
   *[other] { $count } secondes
}
core-span-minutes = { $count ->
    [one] { $count } minute
    [many] { $count } de minutes
   *[other] { $count } minutes
}
core-span-hours = { $count ->
    [one] { $count } heure
    [many] { $count } d’heures
   *[other] { $count } heures
}
core-span-days = { $count ->
    [one] { $count } jour
    [many] { $count } de jours
   *[other] { $count } jours
}

## Adding a media server.

core-media-server-url-cannot-empty = L’URL ne peut pas être vide
core-media-server-url-must-use-https = L’URL doit commencer par https:// ou http://
core-media-server-url-must-include-host = Il manque le nom du serveur dans l’URL
core-media-server-invalid-url = URL invalide : { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = Ce message a atteint sa limite de réactions
core-reaction-used-all-new-reactions = Vous avez utilisé toutes vos nouvelles réactions sur ce message

## One-to-one calls.

core-call-calls-not-available = Les appels ne sont pas disponibles
core-call-voice-available-platform-yet = La voix n’est pas encore disponible sur cette plateforme
core-call-not-available-platform = Non disponible sur cette plateforme
core-call-not-valid-npub = Cette npub n’est pas valide
core-call-leave-voice-channel-first = Quittez d’abord le salon vocal
core-call-already-call = Vous êtes déjà en appel
core-call-no-incoming-call-accept = Aucun appel entrant
core-call-no-call = Aucun appel
core-call-they-cannot-receive-video = Cette personne ne peut pas recevoir de vidéo
core-call-their-vector-cannot-play = Leur version de Vector ne peut pas lire votre vidéo. Une version plus récente le peut.
core-call-screen-recording-off-vector = L’enregistrement d’écran est désactivé pour Vector dans les Réglages système

## Voice channels in a community.

core-voice-not-call = Vous n’êtes pas dans cet appel
core-voice-unavailable = Voix indisponible : { $error }
core-voice-end-call-first = Terminez d’abord votre appel
core-voice-channel = Ce n’est pas un salon vocal
core-voice-channel-key-hasn-arrived = La clé de ce salon n’est pas encore arrivée
core-voice-connect-channel = Vous ne pouvez pas vous connecter à ce salon
core-voice-share-video-channel = Vous ne pouvez pas partager de vidéo dans ce salon
core-voice-not-in-that-call = Vous n’êtes pas dans cet appel
core-voice-moderator-muted-call = Un modérateur a coupé votre micro dans cet appel
core-voice-moderator-deafened-call = Un modérateur a coupé votre son dans cet appel
core-voice-video-ready-call-yet = La vidéo n’est pas encore prête dans cet appel
core-voice-they-share-video-here = Cette personne ne peut pas partager de vidéo ici
core-voice-no-such-channel = Salon introuvable

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = { $count ->
    [one] { $count } détection
    [many] { $count } de détections
   *[other] { $count } détections
} dans un message
core-preset-window = { $count ->
    [one] { $count } détection
    [many] { $count } de détections
   *[other] { $count } détections
} pendant l’intervalle
core-preset-trips = Se déclenche à { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } mot dans la liste. Il est détecté
   *[other] { $count } mots dans la liste. Ils sont détectés
} uniquement en mot entier, sauf entre *.
core-preset-link-domains = Domaines des liens
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domaine bloqué
    [many] { $count } de domaines bloqués
   *[other] { $count } domaines bloqués
}, sous-domaines compris.
core-preset-same-message-repeated = Même message répété
core-preset-one-account-posting-same = Un compte qui publie sans cesse la même chose en { $minutes ->
    [one] { $minutes } minute
    [many] { $minutes } de minutes
   *[other] { $minutes } minutes
}. Les majuscules, la ponctuation et les chiffres sont ignorés : les modifier n’y change rien.
core-preset-one-account-posting-the-same-thing = Un compte qui publie sans cesse la même chose. Les majuscules, la ponctuation et les chiffres sont ignorés : les modifier n’y change rien.
core-preset-posting-too-fast = Publication trop rapide
core-preset-one-account-messages-counted = Messages d’un compte comptés sur n’importe quelle période de { $seconds ->
    [one] { $seconds } seconde
    [many] { $seconds } de secondes
   *[other] { $seconds } secondes
}, quel que soit leur contenu.
core-preset-mass-tagging = Mentions en masse
core-preset-how-many-distinct-people = Combien de personnes DIFFÉRENTES un message mentionne. Mentionner plusieurs fois la même ne compte qu’une fois.
core-preset-many-accounts-one-line = Plusieurs comptes, un même message
core-preset-more-separate-accounts-posting = { $count } comptes différents ou plus publient le même message en même temps. C’est à ça que ressemble un raid.
core-preset-join-flood = Vague d’arrivées
core-preset-more-joins-within-minutes = { $count } arrivées ou plus en { $minutes ->
    [one] { $minutes } minute
    [many] { $minutes } de minutes
   *[other] { $minutes } minutes
}.
core-preset-new-account = Nouveau compte
core-preset-joined-less-than-hours = A rejoint il y a moins de { $hours ->
    [one] { $hours } heure
    [many] { $hours } d’heures
   *[other] { $hours } heures
}.
core-preset-barely-posted = Presque jamais publié
core-preset-posted-most = A publié au plus { $count ->
    [one] { $count } message
    [many] { $count } de messages
   *[other] { $count } messages
}.
core-preset-someone-posts-word-from = Quelqu’un publie un mot de votre liste.
core-preset-words-catch = Mots à détecter
core-preset-one-per-line-use = Un par ligne. Utilisez *mot* pour détecter à l’intérieur de mots plus longs.
core-preset-someone-posts-link-domain = Quelqu’un publie un lien vers un domaine de votre liste.
core-preset-domains-block = Domaines à bloquer
core-preset-one-per-line-matches = Un par ligne. Vaut aussi pour les sous-domaines.
core-preset-one-account-posting-same-thing-over-over = Un compte qui publie sans cesse la même chose en une demi-heure. Les majuscules, la ponctuation et les chiffres sont ignorés : les modifier n’y change rien.
core-preset-one-message-naming-crowd = Un message qui mentionne une foule. Seules les personnes différentes comptent : vingt mentions de la même n’en font qu’une. Agaçant, mais pas un raid.
core-preset-one-account-posting-faster = Un compte qui publie plus vite que quiconque ne peut taper, quoi qu’il dise. Repère les auteurs de pourriels qui changent juste assez leur texte pour paraître différents à chaque fois.
core-preset-over-how-many-seconds = Sur combien de secondes
core-preset-span-counts-within-10 = La durée prise en compte. 10 repère une rafale; 60, un flot continu.
core-preset-separate-accounts-posting-same = Des comptes différents publient le même message en même temps. C’est à ça que ressemble un raid.
core-preset-vector-defaults = Règles de Vector
core-preset-raid-detection-running-here = Détection des raids, déjà active ici. Ouvrez-la pour voir toutes les règles, ou enregistrez votre propre version.
core-preset-swarm-fresh-accounts-posting = Un essaim de nouveaux comptes qui publient le même message
core-preset-built-anti-raid-policy = Une politique anti-raid intégrée : elle repère les raids dès le début et vous alerte avec une liste de suspects, pour agir vite.
core-preset-what-these-rules-do = Ce que font ces règles
core-preset-every-rule-runs-here = Toutes les règles actives ici, dans l’ordre.
core-preset-how-much-takes-trip = Ce qu’il faut pour déclencher une règle, et la fiabilité du résultat.
core-preset-scam-links = Liens frauduleux
core-preset-blocks-link-shorteners-redirectors = Bloque les raccourcisseurs de liens et les redirections derrière lesquels se cachent les arnaques.
core-preset-claim-airdrop-bit-ly = Réclamez votre airdrop sur bit.ly/…
core-preset-only-catches-shorteners-bundled = Ne détecte que les raccourcisseurs de la liste fournie, plus les domaines que vous ajoutez.
core-preset-also-block-these-domains = Bloquer aussi ces domaines
core-preset-one-per-line-bundled = Un par ligne. La liste de raccourcisseurs fournie est toujours incluse.
core-preset-never-flag-these-domains = Ne jamais signaler ces domaines
core-preset-own-links-docs-anything = Vos propres liens, votre documentation, tous les sites auxquels vous faites confiance.
core-preset-no-spam = Pas de pourriel
core-preset-same-message-over-over = Le même message encore et encore, depuis un compte ou plusieurs.
core-preset-same-pitch-twelve-times = La même pub, douze fois
core-preset-counts-shapes-not-words = Regarde la forme, pas les mots : changer les majuscules, la ponctuation ou les chiffres ne suffit pas pour passer inaperçu.
core-preset-word-filter = Filtre de mots
core-preset-any-list-words-choose = N’importe quelle liste de mots de votre choix, avec des exceptions par salon.
core-preset-spoilers-slurs-scam-phrase = Divulgâcheurs, insultes ou phrase d’arnaque typique
core-preset-whole-words-default-filtering = Mots entiers par défaut : filtrer « art » n’affecte pas « partie ».
core-preset-allowed-these-channels = Autorisés dans ces salons
core-preset-filter-ignores-these-channels = Le filtre ignore totalement ces salons.
core-preset-mass-tagging-name = Mentions en masse
core-preset-one-message-names-crowd = Un message qui mentionne une foule, pas une personne.
core-preset-post-tagging-twelve-people = Un message qui mentionne douze personnes à la fois
core-preset-counts-distinct-people-per = Compte les personnes différentes par message : mentionner la même vingt fois ne compte qu’une fois.
core-preset-announcement-channels-where-tagging = Les salons d’annonces, où mentionner tout le monde est justement le but.
core-preset-rate-limit = Limite de messages
core-preset-too-many-messages-too = Trop de messages trop vite depuis un même compte, quel que soit leur contenu.
core-preset-twelve-messages-ten-seconds = Douze messages en dix secondes
core-preset-counts-messages-not-content = Compte les messages, pas leur contenu : quelqu’un qui tape vite dans un salon animé peut la déclencher, alors regardez l’aperçu avant d’activer.
core-preset-start-from-scratch = Partir de zéro
core-preset-empty-policy-name-add = Une politique vide. Donnez-lui un nom, ajoutez les règles que vous voulez et regardez l’aperçu avant de la lancer.
core-preset-whatever-community-actually-needs = Ce dont cette communauté a vraiment besoin
core-preset-policy-no-rules-catches = Une politique sans règle ne détecte rien, et l’aperçu vous le montrera.
core-preset-policy-name = Nom de la politique
core-preset-what-will-see-list = Ce que vous verrez dans la liste.
core-preset-add-many-like-any = Ajoutez-en autant que vous voulez. Il suffit qu’une seule se déclenche.
core-preset-these-channels-ignored-entirely = Ces salons sont totalement ignorés.
core-preset-new-policy = Nouvelle politique
core-preset-words = Mots
core-preset-patterns = Motifs
core-preset-rules = Règles
core-preset-expressions = { $count ->
    [one] { $count } expression
    [many] { $count } d’expressions
   *[other] { $count } expressions
} comparées à chaque message.
core-preset-hits = { $count ->
    [one] { $count } détection
    [many] { $count } de détections
   *[other] { $count } détections
}
core-preset-then = { $first }, puis { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = A publié le même message que { $count } { $count ->
    [one] autre membre
    [many] d’autres membres
   *[other] autres membres
}: « { $quoted } »
core-policy-joined-burst = Fait partie d’une vague de { $count } arrivées
core-policy-barely-posted = A à peine publié
core-policy-repeated-one-message-times = A répété un message { $count ->
    [one] une fois
    [many] { $count } de fois
   *[other] { $count } fois
}
core-policy-posted-flagged-link = A publié { $count ->
    [one] { $count } lien signalé
    [many] { $count } de liens signalés
   *[other] { $count } liens signalés
}
core-policy-posted-flagged-link-s = A publié { $count ->
    [one] { $count } lien signalé
    [many] { $count } de liens signalés
   *[other] { $count } liens signalés
} : { $domains }
core-policy-used-time = A utilisé { $name } { $count ->
    [one] (une fois)
    [many] ({ $count } de fois)
   *[other] ({ $count } fois)
}
core-policy-matched-rule = Correspond à la règle { $rule }
core-policy-long-standing-member = Membre de longue date
core-policy-sent-messages = A envoyé { $count ->
    [one] { $count } message
    [many] { $count } de messages
   *[other] { $count } messages
} en { $seconds } s

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = Propriétaire de la communauté
core-raid-holds-role = Possède un rôle
core-raid-posted-same-message-other = A publié le même message que { $count } { $count ->
    [one] autre membre
    [many] d’autres membres
   *[other] autres membres
}
core-raid-joined-last-24h = Membre depuis moins de 24 h
core-raid-never-posted = N’a jamais publié
core-raid-only-message = Seulement { $count ->
    [one] { $count } message
    [many] { $count } de messages
   *[other] { $count } messages
}
core-raid-repeats-one-message = Répète un seul message
core-raid-long-standing-active-member = Membre actif de longue date
core-raid-varied-conversation-history = Historique de conversation varié

## Communities: permissions, roles, channels, invites and moderation.

core-community-svg-supported-community-icons = Le SVG n’est pas pris en charge pour les icônes ou bannières de communauté
core-community-relay-stopped-answering = Le relais a cessé de répondre
core-community-still-connecting-wait-moment = { $network } est encore en cours de connexion. Patientez un instant et réessayez.
core-community-none-community-relays-reachable = Aucun relais de cette communauté n’est joignable par { $network }.
core-community-no-relay-accepted-event = Aucun relais n’a accepté l’événement
core-community-no-relay-accepted-the-event-within = Aucun relais n’a accepté l’événement en { $seconds } s
core-community-only-community-staff-hold = Seule l’équipe détient la clé d’écriture de cette communauté; demandez à un administrateur de vous redonner votre rôle
core-community-already-invite-link-labeled = Vous avez déjà un lien d’invitation nommé « { $label } ». Choisissez un autre nom.
core-community-needs-permission = { $action } nécessite la permission { $permission }
core-community-category-needs-name = La catégorie doit avoir un nom
core-community-holds-most-categories = Une communauté peut avoir au plus { $max } catégories
core-community-no-room-another-category = Plus de place pour une autre catégorie
core-community-no-room-between-those = Pas de place entre ces catégories
core-community-no-room-between-those-channels = Pas de place entre ces salons
core-community-category-sets-own-permissions = Cette catégorie a ses propres permissions : pour y placer un salon, il faut Gérer les rôles
core-community-duplicate-private-channel-read = Vous ne pouvez pas dupliquer un salon privé auquel vous n’avez pas accès
core-community-channel-permissions-set-above = Ce salon a des permissions définies au-dessus de vos rôles : seule une personne au-dessus de vous peut le dupliquer
core-community-channel-made-but-not = Le salon a été créé, mais tout n’a pas pu y être copié : { $error }
core-community-no-room-order-these = Pas de place pour les ordonner
core-community-making-channel-private-needs = Pour rendre un salon privé, la communauté doit utiliser les nouveaux rôles
core-community-only-edit-private-channel = Vous ne pouvez modifier que les salons privés auxquels vous avez accès
core-community-turn-view-channel-back = Réactivez « Voir le salon » pour tout le monde avant de rendre ce salon public
core-community-channel-public-every-member = Le salon est public : chaque membre le lit déjà
core-community-channel-is-public-every-member-already = Le salon est public : chaque membre le lit déjà
core-community-not-authorized-manage-channel = Vous n’avez pas la permission de gérer l’accès à ce salon
core-community-channel-no-permission-less = Ce salon n’a aucun rôle qui donne seulement l’accès
core-community-channel-public-there-no = Le salon est public : il n’y a aucun accès à retirer
core-community-owner-supreme-cannot-removed = Le propriétaire ne peut pas être retiré
core-community-channel-access-role-not = Le rôle d’accès de ce salon n’est pas encore arrivé; réessayez quand les relais l’auront envoyé
core-community-we-hold-no-key = Nous n’avons pas la clé de ce salon, impossible donc de la renouveler
core-community-roster-read-whole-no = La liste complète des membres n’a pas pu être lue, aucune clé de salon n’a donc encore été renouvelée
core-community-the-roster-couldn-t-be-read = La liste complète des membres n’a pas pu être lue, aucune clé de salon n’a donc encore été renouvelée; nouvelle tentative à la prochaine synchronisation
core-community-too-many-invite-links = Trop de liens d’invitation à synchroniser : révoquez-en quelques-uns ou attendez qu’ils expirent
core-community-private-channel-key-not = La clé de ce salon privé n’est pas encore arrivée
core-community-copy-invite-list-read = Une copie de votre liste d’invitations n’a pas pu être lue, elle ne sera donc pas écrasée : { $error }
core-community-channel-pins-sealed-under = Les messages épinglés de ce salon sont chiffrés avec une clé que vous n’avez pas; en épingler un effacerait les autres
core-community-channel-already-holds-pins = Ce salon a déjà { $max } messages épinglés; désépinglez-en un d’abord
core-dm-already-holds-pins = Cette discussion a déjà { $max } messages épinglés. Désépinglez-en un d’abord.
core-community-message-not-found-device = Message introuvable dans l’historique de cet appareil
core-community-message-wrap-no-longer = Les relais de cette communauté ne conservent plus l’original de ce message
core-community-message-from-key-epoch = Ce message utilise une ancienne clé que cet appareil n’a plus
core-community-message-seal-form-cannot = Les messages de ce type ne peuvent pas être épinglés
core-community-message-proof-did-not = L’authenticité de ce message n’a pas pu être vérifiée
core-community-message-from-root-epoch = Ce message utilise une ancienne clé de la communauté que cet appareil n’a plus
core-community-no-invite-list-found = Aucune invitation à révoquer
core-community-control-plane-read-whole = La configuration de la communauté n’a pas pu être lue en entier
core-community-invite-expired = Cette invitation a expiré
core-community-invite-link-been-revoked = Ce lien d’invitation a été révoqué
core-community-invite-bundle-not-found = Invitation introuvable sur les relais
core-community-timed-out-here-until = Vous êtes en exclusion temporaire ici jusqu’à : { $time }
core-community-not-authorized-kick-member = Vous n’avez pas la permission d’expulser ce membre
core-community-only-time-out-members = Vous ne pouvez exclure temporairement que les membres en dessous de vous, avec la permission Exclure temporairement des membres
core-community-nickname-hold-line-breaks = Un surnom ne peut pas contenir de sauts de ligne ni de caractères de contrôle
core-community-nickname-most-characters = Un surnom peut avoir au plus { $max } caractères
core-community-change-nickname-here = Vous ne pouvez pas changer votre surnom ici
core-community-only-change-nicknames-members = Vous ne pouvez changer que les surnoms des membres en dessous de vous, avec la permission Gérer les surnoms
core-community-do-not-outrank-member = Vous n’êtes pas au-dessus de ce membre
core-community-rescuing-stranded-members-requires = Pour récupérer des membres restés en arrière, il faut pouvoir renouveler les clés (propriétaire ou permission Bannir des membres)
core-community-rescue-requires-split-community = Cette communauté n’a pas besoin de récupération (clé de contrôle absente)
core-community-dissolved-accepts-no-new = Cette communauté est dissoute et n’accepte plus d’actions de modération
core-community-hide-message-channel = Vous ne pouvez pas masquer ce message dans ce salon
core-community-hide-system-channel = Vous ne pouvez pas masquer les messages système dans ce salon
core-community-only-owner-dissolve-community = Seul le propriétaire peut dissoudre une communauté
core-community-been-dissolved-cannot-founded = Cette communauté est dissoute; ses clés ne peuvent plus être renouvelées
core-community-founding-requires-ban-permission = Pour renouveler les clés de la communauté, il faut la permission Bannir des membres et être au-dessus de tous les membres retirés
core-community-control-plane-too-deep = La configuration de la communauté ne peut pas être lue en entier pour l’instant; le renouvellement des clés s’est arrêté pour ne laisser personne de côté.
core-community-do-member = Vous ne pouvez pas faire cela à ce membre
core-community-move-them-voice-channel = Déplacer vers un salon vocal
core-community-banned-from-community = Vous avez été banni de cette communauté
core-community-fragment-would-not-open = Un fragment n’a pas pu être ouvert, et c’est peut-être la copie la plus récente : rien ne sera écrit
core-community-no-relay-we-write = Aucun des relais où nous écrivons n’a répondu
core-community-hold-fragments-refusing-rewrite = Nous n’avons que { $count } fragments sur { $total }; rien ne sera réécrit tant qu’il en manque
core-community-tombstone-published-but-relays = L’avis de dissolution a été publié, mais il n’apparaît pas sur les relais
core-community-admin-rights-synced-device = Vos droits d’administrateur ne sont pas encore synchronisés sur cet appareil : rouvrez la communauté et réessayez
core-community-founded-mid-action-epoch = Les clés de la communauté ont été renouvelées pendant l’action (époque { $old } -> { $new }); réessayez
core-community-hold-community-staff-write = Vous n’avez pas la clé d’écriture de l’équipe de cette communauté, vous ne pouvez donc encore nommer personne dans l’équipe
core-community-held-staff-write-key = La clé d’écriture de l’équipe enregistrée ici est corrompue; resynchronisez avant de nommer quelqu’un
core-community-only-community-owner-grant = Seul le propriétaire de la communauté peut donner @admin
core-community-only-community-owner-revoke = Seul le propriétaire de la communauté peut retirer @admin
core-community-managing-roles-needs-manage = Pour gérer les rôles, il faut la permission Gérer les rôles
core-community-role-current-state-could = L’état actuel de ce rôle n’a pas pu être récupéré; réessayez quand les relais répondront
core-community-holds-most-roles = Une communauté peut avoir au plus { $max } rôles
core-community-there-no-room-beneath = Il n’y a pas de place sous votre rôle pour en créer un nouveau; réorganisez d’abord les rôles
core-community-give-role-permissions-hold = Vous ne pouvez pas donner à un rôle des permissions que vous n’avez pas
core-community-only-edit-roles-beneath = Vous ne pouvez modifier que les rôles en dessous du vôtre
core-community-role-channel-changed-once = Le salon d’un rôle ne peut plus être changé après sa création
core-community-move-permissions-hold = Vous ne pouvez pas déplacer « { $role } » : il a des permissions que vous n’avez pas
core-community-still-uses-legacy-roster = Cette communauté utilise encore l’ancien système de rôles
core-community-roles-read-try-again = Les rôles de la communauté n’ont pas pu être lus; réessayez
core-community-no-room-left-bottom = Plus de place en bas; réorganisez d’abord les rôles
core-community-only-move-roles-beneath = Vous ne pouvez déplacer que les rôles en dessous du vôtre, vers une place en dessous du vôtre
core-community-no-room-between-those-roles-move = Pas de place entre ces rôles; déplacez d’abord l’un des rôles voisins
core-community-moving-there-would-take = Déplacer « { $role } » là le ferait perdre à des membres à qui vous ne pouvez pas le donner
core-community-only-delete-roles-beneath = Vous ne pouvez supprimer que les rôles en dessous du vôtre
core-community-give-everyone-permissions-hold = Vous ne pouvez pas donner à tout le monde des permissions que vous n’avez pas
core-community-only-channel-permissions-set = Seules les permissions de salon peuvent être définies par salon
core-community-no-such-channel-category = Salon ou catégorie introuvable
core-community-owner-holds-every-permission = Le propriétaire détient toutes les permissions partout
core-community-only-set-permissions-hold = Vous ne pouvez définir que des permissions que vous avez, pour les rôles et membres en dessous de vous
core-community-syncing-swaps-permissions-set = La synchronisation changerait des permissions que vous ne pouvez pas définir; demandez à quelqu’un qui le peut
core-community-change-who-see-private = Vous ne pouvez pas changer qui voit ce salon privé, car vous n’y avez pas accès vous-même.
core-community-device-hold-channel-key = Cet appareil n’a pas la clé de ce salon
core-community-active-signer-account = Le signataire actif appartient à un autre compte
core-community-roster-read-whole-no-key-delivered = La liste complète des membres n’a pas pu être lue; aucune clé n’a été remise
core-community-only-owner-moves-community = Seul le propriétaire peut faire passer une communauté aux nouveaux rôles
core-community-already-uses-new-roles = Cette communauté utilise déjà les nouveaux rôles
core-community-moves-new-roles-most = Pour passer aux nouveaux rôles, la communauté peut avoir au plus { $max } salons
core-community-too-many-roles-carry = Trop de rôles à transférer
core-community-the-control-plane-couldn-t-be = La configuration de la communauté n’a pas pu être lue en entier; rien n’a été modifié
core-community-member-holds-permissions-their = Ce membre a des permissions que vous n’avez pas, ses décisions ne peuvent donc pas être conservées; demandez à quelqu’un qui les a
core-community-member-decided-more-than = Ce membre a pris plus de décisions qu’un enregistrement ne peut en contenir; rien n’a été modifié
core-community-member-earlier-record-being = Les relais ne renvoient pas l’enregistrement précédent de ce membre; rien n’a été modifié, réessayez dans un instant
core-community-only-owner-sets-owner = Seul le propriétaire définit les rôles du propriétaire
core-community-owner-holds-roles-only = Le propriétaire ne peut avoir des rôles que si la communauté utilise les nouveaux rôles
core-community-only-change-roles-members = Vous ne pouvez changer que les rôles des membres en dessous de vous
core-community-grant-beneath-own-role = Vous ne pouvez pas donner « { $role } » : il n’est pas en dessous de votre rôle
core-community-remove-beneath-own-role = Vous ne pouvez pas retirer « { $role } » : il n’est pas en dessous de votre rôle
core-community-member-holds-most-roles = Un membre peut avoir au plus { $max } rôles
core-community-give-opens-access-someone = Vous ne pouvez pas donner { $what } : cela ouvrirait l’accès à { $channels }, que vous n’avez pas. Demandez à quelqu’un qui a l’accès, ou obtenez-le d’abord.
core-community-member-current-grant-could = Les rôles actuels de ce membre n’ont pas pu être récupérés; réessayez quand les relais répondront
core-community-editing-banlist-needs-ban = Pour modifier la liste des bannis, il faut la permission Bannir des membres
core-community-you-do-not-outrank-a-member = Vous n’êtes pas au-dessus d’un des membres que vous voulez bannir
core-community-private-channel-details-sealed = Les détails de ce salon privé sont chiffrés avec une clé que cet appareil n’a pas
core-community-history-read-full-try = L’historique de cette communauté n’a pas pu être lu en entier; réessayez dans un instant

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } n’est pas une adresse de relais
core-move-community-needs-least-one = Une communauté a besoin d’au moins un relais
core-move-community-lists-most-relays = Une communauté peut avoir au plus { $max } relais
core-move-answer = { $relay } n’a pas répondu
core-move-account-changed-during-move = Le compte a changé pendant le transfert
core-move-accept-which-concord-community = { $relay } n’accepte pas { $what }, indispensable à une communauté Concord : rien n’a été modifié. Réponse : { $error }
core-move-rate-limiting-check-relay = Il limitait les requêtes de la vérification, et un relais qui perd ce qu’il accepte quand il est surchargé perdrait des messages de cette communauté aux heures de pointe.
core-move-said-saved-test-but = { $relay } dit avoir enregistré un test ({ $what }), mais ne le renvoie pas : rien n’a été modifié.{ $load }
core-move-only-reached-over-device = { $relay } n’est joignable que par { $kind }, et cet appareil n’utilise pas { $kind } pour l’instant, il n’a donc pas pu être vérifié et rien n’a été modifié.
core-move-checking = Vérification de { $relay }
core-move-checking-relays = Vérification de { $count ->
    [one] { $count } relais
    [many] { $count } de relais
   *[other] { $count } relais
}
core-move-copying-message-history-far = Copie de l’historique des messages ({ $count } jusqu’ici)
core-move-refused-some-message-history = { $relay } a refusé une partie de l’historique des messages ({ $error })
core-move-catching-up-anything-posted = Rattrapage de ce qui a été publié entre-temps
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } historique de salon n’a pas pu être lu
    [many] { $count } d’historiques de salon n’ont pas pu être lus
   *[other] { $count } historiques de salon n’ont pas pu être lus
} en entier depuis les anciens relais; d’anciens messages peuvent donc manquer sur les nouveaux
core-move-reading-community-from-relays = Lecture de la communauté depuis ses relais
core-move-none-relays-could-read = Aucun de ses relais n’a pu être lu
core-move-read-end = { $relay } n’a pas pu être lu jusqu’au bout
core-move-read-whole = Il n’a pas pu être lu en entier
core-move-community-rules-read-full = Les règles de cette communauté n’ont pas pu être lues en entier ({ $error }) : rien n’a été modifié.
core-move-parts-community-history-read = { $count ->
    [one] { $count } partie de l’historique de la communauté n’a pas pu être lue
    [many] { $count } de parties de l’historique de la communauté n’ont pas pu être lues
   *[other] { $count } parties de l’historique de la communauté n’ont pas pu être lues
} en entier depuis ses anciens relais
core-move-copying-community-structure = Copie de la structure de la communauté
core-move-accept-all-community-events = { $relay } n’a pas accepté tous les événements de la communauté : rien n’a été modifié. Réponse : { $error }
core-move-confirming-holds = Vérification que { $relay } a tout
core-move-accepted-community-events-but = { $relay } a accepté les événements de la communauté mais ne les renvoie pas tous : rien n’a été modifié.
core-move-announcing-move = Annonce du transfert
core-move-community-no-longer-held = Cette communauté n’est plus sur cet appareil
core-move-community-relays-changed-while = Les relais de la communauté ont changé pendant ce transfert, rien n’a donc été annoncé; réessayez
core-move-none-current-relays-took = Aucun des relais actuels n’a accepté l’annonce, les membres ne sauraient donc rien du transfert; rien n’a été modifié ({ $error })
core-move-take-announcement = { $relay } n’a pas accepté l’annonce ({ $error })
core-move-updating-community-list = Mise à jour de votre liste de communautés

## Posting in a community channel.

core-channel-join-calls-channel = Vous ne pouvez pas rejoindre les appels de ce salon
core-channel-only-channel-writers-post = Seules les personnes autorisées à écrire dans ce salon peuvent y publier

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = Le compte a changé avant cet enregistrement; sa clé n’est plus déverrouillée
core-crypto-decryption-failed-wrong-key = Échec du déchiffrement (mauvaise clé ou données corrompues)
core-crypto-account-key-derivation-from = La clé de ce compte a été créée par une version plus récente de Vector; mettez à jour pour le déverrouiller
core-crypto-account-key-derivation-record = Les données de déverrouillage de ce compte sont endommagées
core-crypto-account-encryption-changed-while = Le chiffrement de ce compte a changé pendant le déverrouillage; saisissez de nouveau votre NIP
core-crypto-incorrect-password = Mot de passe incorrect
core-crypto-encryption-failed = Échec du chiffrement : { $error }
core-crypto-file-too-large-encrypt = Fichier trop volumineux pour être chiffré en une seule pièce jointe (plus de 64 Gio)
core-crypto-refusing-download-name-outside = Un nom de fichier pointant hors du dossier de téléchargement a été refusé
core-crypto-file-changed-while-being = Le fichier a changé pendant son envoi. Joignez-le de nouveau pour l’envoyer.

## Deleting messages.

core-delete-account-changed-before-deletion = Le compte a changé avant la signature de la suppression

## Emoji packs.

core-emoji-pack-not-found-any = Pack introuvable sur les relais
core-emoji-equip-most-packs-remove = Vous pouvez avoir au plus { $max } packs actifs. Retirez-en un pour en ajouter un autre.
core-emoji-pack-hold-most-emojis = Un pack peut contenir au plus { $max } émojis.
core-emoji-cannot-delete-pack-own = Impossible de supprimer un pack qui ne vous appartient pas
core-emoji-account-swapped-during-reorder = Le compte a changé pendant la réorganisation : opération annulée

## Sending messages and files.

core-send-too-large-send-once = Trop volumineux pour être envoyé : { $size } une fois chiffré, les relais acceptent au plus 64 Ko
core-send-read-file = Impossible de lire le fichier : { $error }
core-send-upload-failed = Échec du téléversement :
core-send-upload-failed-error = Échec du téléversement : { $error }
core-send-no-relay-accepted-message = Aucun relais n’a accepté le message.
core-send-failed-send-dm-after = Impossible d’envoyer le message privé après { $max } tentatives (aucun relais ne l’a accepté)
core-send-invalid-npub = npub invalide : { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = Le service sur le port { $port } n’est pas un pont SAM I2P.
core-i2p-sam-port = SAM { $version } sur le port { $port }
core-i2p-not-answering = Ne répond pas
core-i2p-building = Construction… { $seconds } s
core-i2p-off-i2p-only = Désactivé (I2P uniquement)
core-i2p-no-outproxy-answering = Aucun proxy de sortie ne répond
core-i2p-through = Via { $name }
core-i2p-not-used-yet = Pas encore utilisé
core-i2p-reach-i2p-router-127 = Routeur I2P introuvable sur 127.0.0.1:{ $port }.
core-i2p-router-open-session = Votre routeur n’a pas pu ouvrir de session : { $error }
core-i2p-lost-i2p-session-reconnecting = Session I2P perdue. Reconnexion en cours.
core-i2p-refused-port = Port { $port } refusé ({ $code })
core-i2p-busy = Occupé ({ $code })
core-i2p-router-closed-session = Le routeur a fermé la session
core-i2p-router-closed-connection = Le routeur a fermé la connexion
core-i2p-no-router-answered-port = Aucun routeur n’a répondu sur le port { $port }
core-i2p-found-router-sam = Routeur trouvé. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Aucun routeur n’a répondu sur ce port.
core-i2p-port-sam-bridge = Ce port n’est pas un pont SAM.
core-i2p-router-asks-sam-username = Votre routeur demande un nom d’utilisateur et un mot de passe SAM.
core-i2p-router-turned-down-sam = Votre routeur a refusé le nom d’utilisateur ou le mot de passe SAM.
core-i2p-router-sam-too-old = Le SAM de votre routeur est trop ancien. Vector a besoin de la version 3.2 ou plus récente.
core-i2p-router-speaks-sam-vector = Votre routeur utilise SAM { $version }. Vector a besoin de la version 3.2 ou plus récente.
core-i2p-looking = Recherche…
core-i2p-tunnels = Tunnels
core-i2p-ready = Prêt
core-i2p-waiting = En attente…

## Preparing an image to send.

core-image-svg-images-supported-use = Les images SVG ne sont pas prises en charge; utilisez PNG, JPEG, GIF ou WebP
core-image-not-image-vector-read = Ce n’est pas une image que Vector peut lire (PNG, JPEG, GIF ou WebP)
core-image-read-strip-metadata = Ce { $format } n’a pas pu être lu pour en retirer les métadonnées
core-image-x-too-many-pixels = Cette image fait { $width }x{ $height } : trop de pixels pour être réencodée
core-image-brought-under-kb = Cette image ne peut pas être ramenée sous { $size } Ko
core-image-gif-declares-x-canvas = Ce GIF fait { $width }x{ $height }; le maximum est 4096x4096

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = I2P uniquement est activé, ses relais de réception sont donc désactivés.
core-inbox-their-inbox-relays-only = Ses relais de réception ne sont joignables que via { $network }.
core-inbox-none-their-inbox-relays = Aucun de ses relais de réception n’est joignable sur ce réseau.
core-inbox-i2p-only-vector-find = I2P uniquement est activé, donc Vector ne peut pas trouver ses relais de réception.
core-inbox-vector-find-their-inbox = Vector ne peut pas trouver ses relais de réception sur ce réseau.

## Communities, files and messages.

core-app-dms-no-per-message = Les messages privés ne peuvent pas expirer un par un
core-app-only-own-author-withdraw = Seule la personne qui a réagi peut retirer sa réaction
core-app-empty-image-file = Fichier image vide
core-app-no-blossom-servers-configured = Aucun serveur Blossom configuré
core-app-not-vector-invite-link = Ce n’est pas un lien d’invitation Vector
core-app-community-been-dissolved-invite = Cette communauté a été dissoute et l’invitation supprimée
core-app-npub-hex-pubkey = { $bot } n’est ni une npub ni une clé publique hexadécimale
core-app-empty-file = Fichier vide
core-app-community-been-dissolved = Cette communauté a été dissoute
core-app-reacted-message-not-found = Le message auquel vous avez réagi est introuvable
core-app-message-not-found-already = Message introuvable (déjà supprimé?)
core-app-no-such-channel-community = Aucun salon de ce nom dans cette communauté
core-app-private-channel-no-key = Ce salon privé n’a pas encore de clé (en attente de la nouvelle)
core-app-moderation-tools-require-concord = Les outils de modération nécessitent une communauté Concord v2
core-app-policies-require-concord-v2 = Les politiques nécessitent une communauté Concord v2
core-app-policy-exceeds-maximum-document = La politique est trop volumineuse
core-app-none-relays-answered = Aucun de vos relais n’a répondu
core-app-founding-requires-concord-v2 = Pour renouveler les clés, il faut une communauté Concord v2
core-app-kicking-requires-concord-v2 = Pour expulser, il faut une communauté Concord v2
core-app-pins-only-available-concord = Les messages épinglés ne sont disponibles que dans les communautés Concord v2
core-app-message-not-pinned = Ce message n’est pas épinglé
core-app-pin-carries-no-attachment = Cet épinglage ne contient aucune pièce jointe
core-app-roles-need-concord-v2 = Les rôles nécessitent une communauté Concord v2
core-app-new-roles-channel-access = Avec les nouveaux rôles, l’accès se règle dans le salon
core-app-needs-concord-v2-community = Il faut une communauté Concord v2
core-app-rescuing-requires-concord-v2 = Pour récupérer des membres, il faut une communauté Concord v2
core-app-community-image-url-refused = URL d’image de communauté refusée : { $error }
core-app-community-image-too-large = Image de communauté trop volumineuse
core-app-community-image-failed-integrity = L’image de la communauté est endommagée ou a été modifiée
core-app-relay-address = { $relay } n’est pas une adresse de relais
core-app-voice-relay-https-address = { $relay } : un relais vocal est une adresse https://
core-app-most-voice-relays = { $max } relais vocaux au maximum
core-app-join-leave-messages-go = Les messages d’arrivée et de départ vont dans un salon de discussion
core-app-new-members-start-public = Les nouveaux membres arrivent dans un salon texte ou forum public
core-app-send-uncompressed-share = { $error }; envoyez-le sans compression pour le partager tel quel
core-app-invalid-nsec = nsec invalide : { $error }

## Files kept on this device.

core-media-file-changed-while-being = Le fichier a changé pendant son importation
core-media-keep-file = Impossible de garder le fichier : { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = Seules les URL HTTP(S) sont autorisées
core-net-private-internal-ip-addresses = Les adresses IP privées ou internes ne sont pas autorisées
core-net-local-hostnames-not-allowed = Les noms d’hôte locaux ne sont pas autorisés
core-net-vector-open-local-proxy = Vector n’a pas pu ouvrir son proxy local.
core-net-network-changed = Le réseau a changé.

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = Ce n’est pas une référence à une publication, un article ou une vidéo
core-embed-not-found-any-relay = Introuvable sur les relais
core-embed-repost-say-what-reposted = Ce repartage n’indique pas ce qui a été repartagé
core-embed-reposted-post-wasn-found = La publication repartagée est introuvable
core-embed-unsupported-nostr-event-kind = Événement Nostr non pris en charge (kind { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = A envoyé un message
core-notify-sent-you-a-message = Vous a envoyé un message
core-notify-new-message = Nouveau message
core-notify-received-message = Vous avez reçu un message

## Pinned chats.

core-pins-pin-up-chats-unpin = Vous pouvez épingler jusqu’à { $max } discussions; désépinglez-en une d’abord
core-pins-chat-not-pinned = Cette discussion n’est pas épinglée

## Your profile.

core-profile-relays-one-vector-read = Vector ne peut pas lire votre profil sur les relais, il a donc été laissé tel quel
core-profile-find-profile-relays = Impossible de trouver votre profil sur vos relais
core-profile-read-profile-from-relays = Impossible de lire votre profil sur vos relais

## The community rail and its folders.

core-rail-arranged-newer-version-vector = Cette barre a été organisée par une version plus récente de Vector
core-rail-holds-most-folders = Une barre contient au plus { $max } dossiers
core-rail-no-such-folder = Dossier introuvable
core-rail-no-such-row = Ligne introuvable
core-rail-no-such-community = Communauté introuvable

## Downloading files.

core-download-file-exceeds-maximum-download = Le fichier dépasse la taille maximale de téléchargement
core-download-cancelled = Téléchargement annulé
core-download-failed-prepare-download = Échec de la préparation du téléchargement
core-download-failed-save-download = Échec de l’enregistrement du téléchargement

## Disappearing messages.

core-expiry-message-already-expired = Ce message a déjà expiré

## Remote signers.

core-signer-network-changed-try-again = Le réseau a changé. Réessayez.
core-signer-connected-yet = Votre signataire n’est pas encore connecté.
core-signer-invalid-bunker-url = URL bunker invalide : { $error }

## Start menu pins.

core-start-pinned = Impossible de l’épingler
core-start-pins-were-arranged-newer = Vos épingles ont été organisées par une version plus récente de Vector; mettez à jour pour les modifier
core-start-holds-up-pins = Le menu Démarrer contient jusqu’à { $max } épingles

## Settings synced between your devices.

core-sync-archive-full-chats = L’archive est pleine ({ $max } discussions)
core-sync-still-syncing-settings-try = Vos paramètres se synchronisent encore, réessayez dans un instant
core-sync-list-full-would-no = Cette liste est pleine

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = Le nœud de sortie Tor a mis trop de temps à joindre ce serveur.
core-tor-timed-out-building-path = Tor a mis trop de temps à créer un circuit. Réessayez.
core-tor-server-refused-connection-from = Ce serveur a refusé la connexion depuis Tor.
core-tor-no-tor-exit-allows = Aucun nœud de sortie Tor n’autorise ce port.
core-tor-exit-find-server = Le nœud de sortie Tor n’a pas trouvé ce serveur.
core-tor-exit-reach-server = Le nœud de sortie Tor n’a pas pu joindre ce serveur.
core-tor-server-closed-connection = Ce serveur a fermé la connexion.
core-tor-relays-busy-try-again = Les relais Tor sont occupés. Réessayez.
core-tor-onion-service-found = Ce service onion est introuvable.
core-tor-onion-service-online-right = Ce service onion n’est pas en ligne actuellement.
core-tor-reach-onion-service = Impossible de joindre ce service onion.
core-tor-onion-service-answered-incorrectly = Ce service onion a répondu de façon incorrecte.
core-tor-onion-service-needs-key = Ce service onion a besoin d’une clé que Vector n’a pas.
core-tor-onion-address-valid = Cette adresse onion n’est pas valide.
core-tor-reach-server = Tor n’a pas pu joindre ce serveur.
core-tor-needs-data-directories = Tor a besoin de ses dossiers de données.
core-tor-timed-out-after = Tor n’a pas répondu en { $seconds } s.
core-tor-closed-connection = Tor a fermé la connexion.
core-tor-program-port-tor = Le programme sur ce port n’est pas Tor.
core-tor-refused-vector-connection = Tor a refusé la connexion de Vector.
core-tor-answered-incorrectly = Tor a répondu de façon incorrecte.
core-tor-exit-policy-refused-connection = La politique de sortie de Tor a refusé cette connexion.
core-tor-exit-reach-server-network = Le nœud de sortie Tor n’a pas pu joindre le réseau de ce serveur.
core-tor-onion-service-descriptor-invalid = Le descripteur de ce service onion est invalide.
core-tor-waiting-tor-port-open = En attente de Tor sur le port { $port }. Ouvrez Tor Browser ou lancez tor.
core-tor-waiting-tor-open-tor = En attente de Tor. Ouvrez Tor Browser ou lancez tor.
core-tor-vector-built-without-tor = Vector a été compilé sans la fonctionnalité `tor`.
core-tor-install-via-brew-install = Installez via `brew install obfs4proxy`.
core-tor-install-via-apt-install = Installez via `apt install obfs4proxy` (ou le gestionnaire de paquets de votre distribution).
core-tor-download-obfs4proxy-exe-from = Téléchargez `obfs4proxy.exe` depuis torproject.org et ajoutez-le au PATH.
core-tor-obfs4-supported-android-yet = Obfs4 n’est pas encore pris en charge sur Android.
core-tor-install-obfs4proxy-platform-add = Installez `obfs4proxy` pour votre plateforme et ajoutez-le au PATH.
core-tor-obfs4-bridges-configured-but = Des ponts obfs4 sont configurés mais `obfs4proxy` (ou `lyrebird`) est introuvable. { $hint }
core-tor-not-running = Tor n’est pas lancé

## Moving your account to another device.

core-transfer-code-look-right-number = Ce code ne semble pas correct. C’est un nombre et trois mots, comme 7-orbit-lemon-stage.
core-transfer-one-code-words-check = « { $word } » ne fait pas partie des mots du code. Vérifiez l’orthographe.
core-transfer-account-no-key-device = Ce compte n’a sur cet appareil aucune clé à transférer
core-transfer-newer-transfer-replaced-one = Un transfert plus récent a remplacé celui-ci
core-transfer-no-transfer-running = Aucun transfert en cours
core-transfer-codes-match-check-code = Les codes ne correspondaient pas. Vérifiez le code et réessayez.
core-transfer-another-device-tried-use = Un autre appareil a tenté d’utiliser ce code : le transfert s’est arrêté. Recommencez avec un nouveau code.
core-transfer-both-devices-signed-new = Les deux appareils sont connectés. Sur le nouvel appareil, choisissez Se connecter avec un autre appareil sur l’écran de connexion.
core-transfer-neither-device-signed-signed = Aucun des deux appareils n’est connecté. Sur celui que vous utilisez déjà avec votre compte, ouvrez les Paramètres et choisissez Se connecter sur un autre appareil.
core-transfer-other-device-running-different = L’autre appareil utilise une version différente de Vector. Mettez les deux à jour et réessayez.
core-transfer-declined-other-device = Le transfert a été refusé sur votre autre appareil.
core-transfer-account-arrive-intact-nothing = Le compte n’est pas arrivé entier : rien n’a été enregistré. Réessayez.
core-transfer-number-entered-wrong-too = Le numéro a été mal saisi trop de fois. Recommencez.
core-transfer-something-went-wrong-between = Un problème est survenu entre les appareils. Réessayez.
core-transfer-both-devices-same-side = Les deux appareils font la même chose. L’un doit être déjà connecté, l’autre doit être le nouveau.
core-transfer-the-number-was-entered-wrong-too = Le numéro a été mal saisi trop de fois sur votre autre appareil. Recommencez.
core-transfer-other-device-stopped-waiting = Votre autre appareil a cessé d’attendre. Recommencez.
core-transfer-cancelled-other-device = Le transfert a été annulé sur votre autre appareil.
core-transfer-lost-connection-relays-check = Connexion aux relais perdue. Vérifiez votre connexion et que l’horloge de l’appareil est correcte.
core-transfer-nothing-happened-while-transfer = Rien ne s’est passé pendant un moment : le transfert s’est arrêté. Recommencez quand vous voudrez.
core-transfer-code-expired-start-again = Le code a expiré. Recommencez pour en obtenir un nouveau.
core-transfer-reach-relays-check-connection = Impossible de joindre les relais. Vérifiez votre connexion et réessayez.

## How Vector connects: networks, addresses and their status.

core-network-valid-server-address = Ce n’est pas une adresse de serveur valide.
core-network-enter-b32-i2p-address = Saisissez une adresse .b32.i2p.
core-network-enter-onion-address = Saisissez une adresse .onion.
core-network-addresses-supported-yet = Les adresses { $kind } ne sont pas encore prises en charge.
core-network-already-running = Un réseau est déjà actif.
core-network-add-up-8-outproxies = Vous pouvez ajouter jusqu’à 8 proxys de sortie.
core-network-enter-name-up-32 = Saisissez un nom de 32 caractères maximum.
core-network-enter-b32-i2p-i2p = Saisissez une adresse .b32.i2p ou .i2p.
core-network-outproxy-already-list = Ce proxy de sortie est déjà dans la liste.
core-network-keep-one-outproxy-turn = Gardez un proxy de sortie activé, ou activez I2P uniquement.
core-network-save-applies-until-vector = Impossible d’enregistrer. Cela s’applique jusqu’au redémarrage de Vector.
core-network-vector-still-connecting = Vector est encore en cours de connexion.
core-network-still-connecting = { $network } est encore en cours de connexion.
core-network-cant-reach-tor = Impossible de joindre Tor sur 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Ce nom I2P n’est pas dans le carnet d’adresses de votre routeur. Utilisez son adresse .b32.i2p.
core-network-i2p-address-online-right = Cette adresse I2P n’est pas en ligne actuellement.
core-network-outproxy-reach-server = Le proxy de sortie { $name } n’a pas pu joindre ce serveur.
core-network-no-outproxy-here-allows = Aucun proxy de sortie n’autorise ici le port { $port }.
core-network-timed-out = Délai dépassé.
core-network-use-wss-ws-i2p = Utilisez wss://, ou ws:// pour une adresse .i2p ou .onion.
core-network-relay-url-must-include = Il manque le nom du serveur dans l’URL du relais
core-network-server-only-reachable-over = Ce serveur n’est joignable que via { $network }.
core-network-vector-reach-addresses-yet = Vector ne peut pas encore joindre les adresses { $network }.
core-network-i2p-only-server-off = I2P uniquement est activé, ce serveur est donc désactivé.
core-network-i2p-reach-bare-ip = I2P ne peut pas joindre une adresse IP.
core-network-local-addresses-reachable-over = Les adresses locales ne sont pas joignables via I2P.
core-network-blocked = Bloqué : { $detail }
core-network-inside = Dans { $network }
core-network-through-onion-address = Via son adresse onion
core-network-through-i2p-address = Via son adresse I2P
core-network-through-tor = Via Tor
core-network-through-outproxy = Via le proxy de sortie { $name }
core-network-through-an-outproxy = Via un proxy de sortie
core-network-build-include = Cette version n’inclut pas { $network }.
core-network-look-up-i2p-only = Impossible de le rechercher en mode I2P uniquement.
core-network-relay-no-onion-address = Ce relais n’indique pas d’adresse onion.
core-network-relay-no-i2p-address = Ce relais n’indique pas d’adresse I2P.
core-network-relay-onion-address = Ce relais indique une adresse onion.
core-network-relay-i2p-address = Ce relais indique une adresse I2P.
core-network-checked-serves = Vérifiée. Elle mène à { $host }.
core-network-address-serve-vector-use = Cette adresse ne mène pas à { $host }. Vector ne l’utilisera pas.
core-network-connect-check-address = Connectez-vous à { $network } pour vérifier cette adresse.
core-network-server-no-onion-address = Ce serveur n’a pas encore d’adresse onion.
core-network-server-no-i2p-address = Ce serveur n’a pas encore d’adresse I2P.
core-network-cancelled = Annulé.

## Chat wallpapers.

core-wallpaper-image-too-large-mb = L’image est trop volumineuse ({ $size } Mo). Les fonds d’écran sont limités à { $max } Mo.
core-wallpaper-wallpapers-must-image-files = Les fonds d’écran doivent être des fichiers image.
core-wallpaper-svg-too-complex-use = Ce SVG est trop complexe pour servir de fond d’écran.
core-wallpaper-no-wallpaper-preview-publish = Aucun aperçu de fond d’écran à publier. Choisissez d’abord une image.
core-wallpaper-upload-failed = Échec du téléversement du fond d’écran : { $error }
core-wallpaper-send-wallpaper-check-relays = Impossible d’envoyer le fond d’écran. Vérifiez que les relais que vous partagez avec votre contact sont joignables, puis réessayez. ({ $error })
core-wallpaper-download-failed = Échec du téléchargement du fond d’écran : { $error }
core-wallpaper-remove-wallpaper-check-relays = Impossible de retirer le fond d’écran. Vérifiez que les relais que vous partagez avec votre contact sont joignables, puis réessayez. ({ $error })

## What a Mini App may ask for.

core-permission-read-clipboard = Lire le presse-papiers
core-permission-write-clipboard = Écrire dans le presse-papiers
core-permission-autoplay-media = Lecture automatique des médias
core-permission-screen-capture = Capture d’écran
core-permission-midi-devices = Appareils MIDI
core-permission-keep-screen = Garder l’écran allumé
core-permission-speaker-selection = Choix du haut-parleur
core-permission-light-sensor = Capteur de lumière
core-permission-access-microphone-voice-chat = Accéder à votre microphone pour les discussions vocales ou l’enregistrement
core-permission-access-camera-video-calls = Accéder à votre caméra pour les appels vidéo ou les photos
core-permission-access-device-location = Accéder à la position de votre appareil
core-permission-read-text-from-clipboard = Lire le texte de votre presse-papiers
core-permission-copy-text-clipboard = Copier du texte dans votre presse-papiers
core-permission-enter-fullscreen-mode = Passer en plein écran
core-permission-automatically-play-audio-video = Lire automatiquement l’audio et la vidéo
core-permission-capture-screen-window = Capturer votre écran ou une fenêtre
core-permission-connect-midi-instruments-controllers = Se connecter à des instruments et contrôleurs MIDI
core-permission-play-video-floating-window = Lire une vidéo dans une fenêtre flottante
core-permission-prevent-screen-from-sleeping = Empêcher la mise en veille de l’écran
core-permission-choose-which-speaker-use = Choisir le haut-parleur utilisé pour l’audio
core-permission-detect-device-acceleration-movement = Détecter l’accélération et le mouvement de l’appareil
core-permission-detect-device-rotation-orientation = Détecter la rotation et l’orientation de l’appareil
core-permission-access-compass-magnetic-field = Accéder aux données de la boussole et du champ magnétique
core-permission-detect-ambient-light-levels = Détecter le niveau de lumière ambiante
core-permission-connect-bluetooth-devices = Se connecter à des appareils Bluetooth
core-permission-camera = Caméra
core-permission-location = Position
core-permission-fullscreen = Plein écran
core-permission-accelerometer = Accéléromètre
core-permission-gyroscope = Gyroscope
core-permission-magnetometer = Magnétomètre
core-permission-bluetooth = Bluetooth

## Mini Apps.

core-miniapp-listing-keeps-app-id = Une fiche conserve son identifiant d’application
core-miniapp-only-publisher-edit-listing = Seul son éditeur peut modifier cette fiche
core-miniapp-realtime-unavailable = Temps réel indisponible : { $error }
core-miniapp-not-community-channel = Ce n’est pas un salon de communauté
core-miniapp-invalid-mini-app = Mini-app invalide : { $error }
core-miniapp-invalid-manifest-too-large = Manifeste invalide : trop volumineux
core-miniapp-invalid-manifest = Manifeste invalide : { $error }
core-search-prepare-failed = Échec de la préparation de la requête de recherche : { $error }
core-search-query-failed = Échec de l’exécution de la requête de recherche : { $error }
core-signer-not-answering = Votre signataire ne répond pas. Vérifiez qu’il est ouvert et en ligne.
core-signer-undecided = Votre signataire n’a pas reçu de réponse à temps. Approuvez la demande dans son application, puis réessayez.
core-signer-relays-unreachable = Aucun relais de votre signataire n’est joignable. Vérifiez votre connexion.
core-signer-declined = Votre signataire a refusé.
core-signer-dismissed = Votre signataire a été fermé avant de répondre.
core-signer-needs-foreground = Votre signataire a besoin de votre accord. Ouvrez Vector et réessayez.
core-signer-missing = Votre application de signature n’est plus installée. Réinstallez-la, puis réessayez.
