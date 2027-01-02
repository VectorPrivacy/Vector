### fr-CA: machine-drafted, awaiting review by native speakers.

## La boîte de dialogue d’un serveur de médias : son état, les débits de cet appareil vers lui, le forfait
## auquel il soumet ce compte, et ce que les envois ont appris à Vector sur ce qu’il accepte.

server-notice-offline = Vector n’a pas pu joindre ce serveur récemment. Les téléversements sont dirigés ailleurs jusqu’à ce qu’il réponde de nouveau.
server-notice-maxed = Un quota de ce serveur est épuisé. Les téléversements sont dirigés ailleurs jusqu’à ce qu’il se libère.
server-notice-no-access = Ce serveur n’acceptera pas de téléversements depuis votre compte.
server-notice-disabled = Désactivé : les téléversements ne passent pas par ici.
server-remove = Retirer
server-add-failed = Impossible d’ajouter le serveur
server-disable = Désactiver
server-enable = Activer
server-latency = Latence
server-upload = Téléversement
server-best = Meilleur
server-unit-ms = ms
server-unit-mbits = Mbit/s
# $speed is a number of megabits a second.
server-mbits = { $speed } Mbit/s
# $count is how many files this device has uploaded there.
server-uploads = { $count ->
    [one] { $count } téléversement
    [many] { $count } téléversements
   *[other] { $count } téléversements
}
# $count is how many of the latest uploads the chart shows.
server-speed-of-last = { $count ->
    [one] Débit de votre dernier téléversement
    [many] Débit de vos { $count } derniers téléversements
   *[other] Débit de vos { $count } derniers téléversements
}
# A meter's limit. $size is an amount of data, like "4.2 GB".
server-meter-of = sur { $size }
# $size is a file size, like "100 MB".
server-accepts-up-to = Accepte les fichiers jusqu’à { $size }.
server-no-access = Aucun accès
server-member = Membre
server-your-plan = Votre forfait
server-per-file = par fichier
server-storage = Stockage
# $count is how many files are stored there.
server-files = { $count ->
    [one] { $count } fichier
    [many] { $count } fichiers
   *[other] { $count } fichiers
}
server-today = Aujourd’hui
server-resets = réinitialisation à 00:00 UTC
server-caps-title = Ce que nous avons appris
server-caps-blurb = Ce serveur n’indique pas ce qu’il accepte, donc Vector l’apprend à mesure que vous envoyez des fichiers : le plus gros fichier qu’il a pris pour chaque type, et les types qu’il a refusés. Les téléversements sont dirigés automatiquement vers le serveur le mieux adapté.
server-caps-loading = Chargement…
server-caps-error = Impossible de charger les données du serveur.
server-caps-none = Aucune donnée pour l’instant. Vector apprend quels types et tailles de fichiers chaque serveur accepte au fil de vos envois.
server-caps-accepts = Accepte
server-caps-limited = Taille limitée
server-caps-rejects = Refuse
server-cap-encrypted = Chiffré
    .tip = Testé avec des données de discussion chiffrées
server-cap-public = Public
    .tip = Testé avec des téléversements publics (avatar, bannière, etc.)
# $size is a file size, like "25 MB".
server-cap-max = { $size } max.
# $size is a file size, like "25 MB".
server-cap-rejects-from = refuse ≥ { $size }

## Why a media server couldn't be added or changed

server-exists = Ce serveur existe déjà
server-not-found = Serveur introuvable
server-is-default = Impossible d’ajouter un serveur par défaut comme serveur personnalisé
