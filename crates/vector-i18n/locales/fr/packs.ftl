### fr: machine-drafted, awaiting review by native speakers.

packs-share = Partager le pack
packs-edit = Modifier le pack
packs-remove = Retirer le pack

packs-emoji-rename = Renommer l’émoji
packs-emoji-delete = Supprimer l’émoji

packs-remove-failed = Impossible de retirer le pack
packs-add-failed = Impossible d’ajouter le pack
packs-equipped = Pack équipé
packs-full-title = Emplacements de packs pleins !
packs-full-text = Vector prend en charge jusqu’à { $max } packs équipés. Retirez-en un pour en ajouter un autre.
packs-full-hint = Retirez d’abord un pack.

packs-name-placeholder = Nom du pack
packs-save = Enregistrer le pack
packs-upload = Importer un émoji
packs-upload-full = Maximum de { $max } atteint
packs-icon-gone = L’icône de ce pack n’est plus disponible (elle a peut-être été supprimée).
packs-emoji-gone = Cet émoji n’est plus disponible (il a peut-être été supprimé).
packs-got-it = Compris
packs-try-again = Réessayer
packs-error-title = Veuillez réessayer.
packs-skip = Passer
packs-discard = Abandonner
packs-delete = Supprimer

packs-name-title = Nommer cet émoji
packs-shortcode-rules = Lettres, chiffres et tirets bas uniquement.
packs-name-progress = { $done } sur { $total }
packs-shortcode-used = :{ $shortcode }: est déjà utilisé dans ce pack.
packs-shortcode-taken = Oups ! Nom déjà pris !
packs-shortcode-taken-text = :{ $shortcode }: est déjà utilisé par un autre émoji de ce pack. Choisissez un autre nom.
packs-shortcode-taken-title = Raccourci en double.

packs-crop-failed = Oups ! Recadrage impossible !
packs-too-big = Oups ! Taille de fichier dépassée !
packs-too-big-text = Cette image n’a pas pu être réduite sous 256 Ko. Essayez-en une plus petite ou plus simple.
packs-crop-too-big = Oups ! Trop lourd après recadrage !
packs-crop-too-big-text = Le recadrage en carré a ré-encodé l’image au-dessus de la limite de 256 Ko. Essayez une version déjà carrée, ou réduisez-la un peu avant de l’ajouter.
packs-crop-too-big-title = Le recadrage l’a fait dépasser.
packs-bad-format = Oups ! Format non pris en charge !
packs-bad-format-text = Utilisez PNG, JPG, GIF ou WebP.
packs-unreadable = Oups ! Lecture impossible !
packs-unreadable-text = { $count ->
    [one] Cette image n’a pas pu être importée. Essayez PNG, JPG, GIF ou WebP.
    [many] { $count } d’images n’ont pas pu être importées. Essayez PNG, JPG, GIF ou WebP.
   *[other] { $count } images n’ont pas pu être importées. Essayez PNG, JPG, GIF ou WebP.
}
packs-unreadable-title = Image non prise en charge.

packs-emoji-large = Oups ! Émoji trop volumineux !
packs-emoji-large-text = Cet émoji dépasse la limite de 1 Mo et ne peut donc pas être utilisé. Compressez-le sous 1 Mo, puis supprimez celui-ci et importez la version plus légère.
packs-emoji-large-title = Compresser et réimporter.
packs-emoji-unavailable = Oups ! Émoji indisponible !
packs-emoji-unavailable-text = Cet émoji a été supprimé par son hébergeur. Le réimporter règle le problème : supprimez cet émoji, puis importez-le de nouveau.
packs-emoji-unavailable-title = Le supprimer et le réimporter.

packs-need-emoji = Oups ! Ajoutez d’abord un émoji !
packs-need-emoji-text = Un pack a besoin d’au moins un émoji. Ajoutez-en un pour l’enregistrer, ou supprimez-le pour abandonner le brouillon.
packs-need-name = Oups ! Nommez d’abord votre pack !
packs-need-name-text = Donnez-lui un nom pour l’enregistrer, ou supprimez-le pour abandonner le brouillon.
packs-need-shortcodes = Oups ! Vos émojis ont besoin de noms !
packs-need-shortcodes-text = Donnez un nom à chaque émoji, puis enregistrez.
packs-save-failed = Impossible d’enregistrer le pack
packs-save-failed-text = Vos émojis sont en sécurité, rien n’a été perdu. Un envoi ne s’est pas terminé (en général un incident réseau passager). Touchez Terminé pour réessayer.
packs-save-failed-title = Votre progression est sauvegardée.

packs-discard-title = Abandonner ce pack ?
packs-discard-text = Ce pack n’a jamais été enregistré. Les émojis que vous avez ajoutés seront perdus.
packs-delete-title = Supprimer ce pack ?
packs-delete-text = Cette action supprime définitivement les fichiers d’émojis de vos serveurs de médias et le pack de Nostr. Elle est irréversible.
packs-deleting = Suppression du pack
packs-deleting-files = { $count ->
    [one] Suppression de { $count } fichier des serveurs de médias…
    [many] Suppression de { $count } de fichiers des serveurs de médias…
   *[other] Suppression de { $count } fichiers des serveurs de médias…
}
packs-deleting-nostr = Suppression de Nostr…
packs-deleting-emoji = Suppression de l’émoji { $done } sur { $total } des serveurs de médias…
packs-deleting-icon = Suppression de l’icône du pack ({ $done } sur { $total })…
packs-deleting-orphans = { $count ->
    [one] Nettoyage de { $count } fichier orphelin…
    [many] Nettoyage de { $count } de fichiers orphelins…
   *[other] Nettoyage de { $count } fichiers orphelins…
}
packs-deleting-pack = Suppression du pack de Nostr…

packs-loading = Chargement du pack…
packs-unavailable = Pack indisponible
packs-fetch-failed = Échec de la récupération
packs-untitled = Sans titre
packs-empty = Pack vide
packs-removing = Retrait…
packs-adding = Ajout…
packs-card-remove = Retirer
packs-add-pack = Ajouter le pack
packs-copy-share-link = Copier le lien de partage
packs-details-count = { $count ->
    [one] <b>{ $count }</b> émoji
    [many] <b>{ $count }</b> d’émojis
   *[other] <b>{ $count }</b> émojis
}
packs-emoji-count = { $count ->
    [one] { $count } émoji
    [many] { $count } d’émojis
   *[other] { $count } émojis
}

packs-image-unreadable = Impossible de lire l’image (fichier non pris en charge ou corrompu)
packs-file-too-large = Le fichier fait { $size } Ko, le maximum est { $max } Ko.
packs-file-empty = Le fichier est vide.
packs-no-media-servers = Aucun serveur Blossom configuré.
packs-needs-emoji = Un pack a besoin d’au moins un émoji.
