### fr-CA: machine-drafted, awaiting review by native speakers.

packs-share = Partager le pack
packs-edit = Modifier le pack
packs-remove = Retirer le pack

packs-emoji-rename = Renommer l’émoji
packs-emoji-delete = Supprimer l’émoji

packs-remove-failed = Impossible de retirer le pack
packs-add-failed = Impossible d’ajouter le pack
packs-equipped = Pack ajouté
packs-full-title = Plus de place pour un autre pack!
packs-full-text = Vous pouvez avoir jusqu’à { $max } packs. Retirez-en un pour en ajouter un autre.
packs-full-hint = Retirez d’abord un pack.

packs-name-placeholder = Nom du pack
packs-save = Enregistrer le pack
packs-upload = Importer un émoji
packs-upload-drop = ou déposez des fichiers, un dossier ou un zip
packs-upload-many = choisissez-en plusieurs, ou un zip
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
packs-shortcode-used = :{ $shortcode }: est déjà utilisé dans ce pack.
packs-shortcode-taken = Oups! Nom déjà pris!
packs-shortcode-taken-text = :{ $shortcode }: est déjà utilisé par un autre émoji de ce pack. Choisissez un autre nom.
packs-shortcode-taken-title = Raccourci en double.

packs-crop-failed = Oups! Recadrage impossible!
packs-too-big = Oups! Taille de fichier dépassée!
packs-too-big-text = Cette image n’a pas pu être réduite sous 256 Ko. Essayez-en une plus petite ou plus simple.
packs-crop-too-big = Oups! Trop lourd après recadrage!
packs-crop-too-big-text = Une fois recadrée en carré, l’image dépasse la limite de 256 Ko. Essayez une image déjà carrée, ou réduisez-la un peu avant de l’ajouter.
packs-crop-too-big-title = Le recadrage l’a fait dépasser.
packs-bad-format = Oups! Format non pris en charge!
packs-bad-format-text = Utilisez PNG, JPG, GIF ou WebP.
packs-unreadable = Oups! Lecture impossible!
packs-unreadable-text = { $count ->
    [one] Cette image n’a pas pu être importée. Essayez PNG, JPG, GIF ou WebP.
    [many] { $count } d’images n’ont pas pu être importées. Essayez PNG, JPG, GIF ou WebP.
   *[other] { $count } images n’ont pas pu être importées. Essayez PNG, JPG, GIF ou WebP.
}
packs-unreadable-title = Image non prise en charge.

packs-emoji-large = Oups! Émoji trop volumineux!
packs-emoji-large-text = Cet émoji dépasse la limite de 1 Mo et ne peut donc pas être utilisé. Compressez-le sous 1 Mo, puis supprimez celui-ci et importez la version plus légère.
packs-emoji-large-title = Compresser et réimporter.
packs-emoji-unavailable = Oups! Émoji indisponible!
packs-emoji-unavailable-text = Cet émoji a été supprimé par son hébergeur. Le réimporter règle le problème : supprimez cet émoji, puis importez-le de nouveau.
packs-emoji-unavailable-title = Le supprimer et le réimporter.

packs-need-emoji = Oups! Ajoutez d’abord un émoji!
packs-need-emoji-text = Un pack a besoin d’au moins un émoji. Ajoutez-en un pour l’enregistrer, ou supprimez-le pour abandonner le brouillon.
packs-need-name = Oups! Nommez d’abord votre pack!
packs-need-name-text = Donnez-lui un nom pour l’enregistrer, ou supprimez-le pour abandonner le brouillon.
packs-need-shortcodes = Oups! Vos émojis ont besoin de noms!
packs-need-shortcodes-text = Donnez un nom à chaque émoji, puis enregistrez.
packs-save-failed = Impossible d’enregistrer le pack
packs-save-failed-text = Vos émojis sont en sécurité, rien n’a été perdu. Un téléversement ne s’est pas terminé (en général un incident réseau passager). Touchez Terminé pour réessayer.
packs-save-failed-title = Votre progression est sauvegardée.

packs-discard-title = Abandonner ce pack?
packs-discard-text = Ce pack n’a jamais été enregistré. Les émojis que vous avez ajoutés seront perdus.
packs-delete-title = Supprimer ce pack?
packs-delete-text = Cette action supprime définitivement les fichiers d’émojis de vos serveurs multimédias et le pack de Nostr. Elle est irréversible.
packs-deleting = Suppression du pack
packs-deleting-files = { $count ->
    [one] Suppression de { $count } fichier des serveurs multimédias…
    [many] Suppression de { $count } de fichiers des serveurs multimédias…
   *[other] Suppression de { $count } fichiers des serveurs multimédias…
}
packs-deleting-nostr = Suppression de Nostr…
packs-deleting-emoji = Suppression de l’émoji { $done } sur { $total } des serveurs multimédias…
packs-deleting-icon = Suppression de l’icône du pack ({ $done } sur { $total })…
packs-deleting-orphans = { $count ->
    [one] Nettoyage de { $count } fichier inutilisé…
   *[other] Nettoyage de { $count } fichiers inutilisés…
}
packs-deleting-pack = Suppression du pack de Nostr…

packs-loading = Chargement du pack…
packs-unavailable = Pack indisponible
packs-fetch-failed = Échec du chargement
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
packs-import-title = Importer des émojis
packs-import-reading = Lecture de vos images…
packs-import-count = { $count } choisis, { $room } emplacements libres
packs-import-fill = Remplir le carré
packs-import-keep = Garder le cadrage
packs-import-upload = { $count ->
    [one] Téléverser { $count } émoji
   *[other] Téléverser { $count } émojis
}
packs-import-over = { $over ->
    [one] { $over } émoji de trop pour ce pack.
   *[other] { $over } émojis de trop pour ce pack.
}
packs-import-trim = Laisser le surplus de côté
packs-import-skipped = { $count ->
    [one] { $count } fichier ignoré : ce n’est pas une image.
   *[other] { $count } fichiers ignorés : ce ne sont pas des images.
}
packs-import-cut = Seules les { $max } premières images ont été prises.
packs-import-bad-zip = Un zip n’a pas pu être ouvert, ou il est trop volumineux.
packs-import-empty = Aucune image trouvée ici.
packs-import-hint = Sélectionnez un émoji pour le renommer ou le recadrer.
packs-import-crop = Recadrer
packs-import-uncrop = Annuler le recadrage
packs-import-remove = Retirer
packs-import-renamed = Ce nom était déjà pris, un numéro a donc été ajouté.
packs-import-wide = Cette image est très large ou très haute, elle risque de paraître petite.
packs-import-duplicate = Deux émojis ne peuvent pas porter le même nom.
packs-import-unreadable = Impossible de lire cette image.
packs-import-too-large = Cette image est trop grande.
packs-import-too-long = Cette animation compte trop d’images.
packs-import-too-big = Dépasse encore 256 Ko après réduction. Essayez de la recadrer.
packs-import-left-out = { $count ->
    [one] { $count } image est inutilisable et sera laissée de côté.
   *[other] { $count } images sont inutilisables et seront laissées de côté.
}
packs-retry = { $count ->
    [one] Réessayer { $count } téléversement
   *[other] Réessayer { $count } téléversements
}
packs-upload-partial = { $failed } émojis sur { $total } n’ont pas été téléversés. Les autres sont enregistrés ici : réessayez pour terminer le pack.
