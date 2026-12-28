### fr-CA: machine-drafted, awaiting review by native speakers.
### Discussion : chronologie, en-tête, saisie.

## Date dividers in the message timeline

day-today = Aujourd’hui
day-yesterday = Hier

## Typing

typing-dm = Écrit…

typing-group = { $count ->
    [1] { $first } écrit…
    [2] { $first } et { $second } écrivent…
    [3] { $first }, { $second } et { $third } écrivent…
   *[other] Plusieurs personnes écrivent…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> écrit
    [2] <b>{ $first }</b> et <b>{ $second }</b> écrivent
    [3] <b>{ $first }</b>, <b>{ $second }</b> et <b>{ $third }</b> écrivent
   *[other] { $count } personnes écrivent
}
doing-recording = <b>{ $name }</b> enregistre un message vocal
doing-recording-short = <b>{ $name }</b> enregistre
doing-sending-file = <b>{ $name }</b> envoie un fichier
doing-sending-image = <b>{ $name }</b> envoie une image
doing-sending-video = <b>{ $name }</b> envoie une vidéo
doing-sending-audio = <b>{ $name }</b> envoie un fichier audio
doing-sending-voice = <b>{ $name }</b> envoie un message vocal
doing-and-others = { $said }, { $count ->
    [one] { $count } autre personne écrit
   *[other] { $count } autres écrivent
}
doing-as-yapping = <b>{ $name }</b> papote
doing-as-scribing = <b>{ $name }</b> gratte
doing-as-pondering = <b>{ $name }</b> cogite
doing-as-waffling = <b>{ $name }</b> blablate
doing-as-spilling-tea = <b>{ $name }</b> balance tout
doing-as-ranting = <b>{ $name }</b> râle
doing-as-cooking = <b>{ $name }</b> mijote
doing-as-scheming = <b>{ $name }</b> complote
doing-as-strongly-debating = <b>{ $name }</b> débat à fond
doing-as-daydreaming = <b>{ $name }</b> rêvasse
doing-as-overthinking = <b>{ $name }</b> surréfléchit
doing-as-typing-with-paws = <b>{ $name }</b> tape à pattes
doing-words-typing = écrit
doing-words-yapping = papote
doing-words-scribing = gratte
doing-words-pondering = cogite
doing-words-waffling = blablate
doing-words-spilling-tea = balance tout
doing-words-ranting = râle
doing-words-cooking = mijote
doing-words-scheming = complote
doing-words-strongly-debating = débat à fond
doing-words-daydreaming = rêvasse
doing-words-overthinking = surréfléchit
doing-words-typing-with-paws = tape à pattes
doing-own-hint = prépare sa revanche
doing-preview-recording = Enregistrement d’un message vocal…
doing-preview-file = Envoi d’un fichier…
doing-preview-image = Envoi d’une image…
doing-preview-video = Envoi d’une vidéo…
doing-preview-audio = Envoi d’un fichier audio…
doing-preview-voice = Envoi d’un message vocal…

## Messages shown collapsed

hidden-blocked = Message bloqué
hidden-unauthorized = Expéditeur non autorisé
hidden-no-send = Publié là où l’envoi n’est pas permis
hidden-timed-out = Envoyé pendant une exclusion temporaire
hidden-blocked-run = { $count ->
    [one] { $count } message bloqué
    [many] { $count } de messages bloqués
   *[other] { $count } messages bloqués
}
hidden-hide = { $what } · Masquer

## Membership and chat events

system-left = <b>{ $name }</b> a quitté la communauté
system-joined = <b>{ $name }</b> a rejoint la communauté
system-joined-via = <b>{ $name }</b> a rejoint la communauté via { $link }
system-removed = <b>{ $name }</b> a été exclu
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> a changé le fond d’écran
   *[other] <b>{ $name }</b> a changé le fond d’écran { $count } fois
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> a supprimé le fond d’écran
   *[other] <b>{ $name }</b> a supprimé le fond d’écran { $count } fois
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> a modifié les messages épinglés
   *[other] <b>{ $name }</b> a modifié les messages épinglés { $count } fois
}
system-hide-title = { $count ->
    [one] Masquer ce message système?
   *[other] Masquer ces { $count } messages système?
}
system-hide-text = { $count ->
    [one] Ce message système sera masqué définitivement pour toute la communauté. Cette action est irréversible.
   *[other] Ces messages système seront masqués définitivement pour toute la communauté. Cette action est irréversible.
}
system-timer-set = <b>{ $name }</b> a réglé le minuteur d’autodestruction sur { $duration }
system-timer-off = <b>{ $name }</b> a désactivé le minuteur d’autodestruction
system-via-tip = Lien d’invitation partagé par { $name }

## Why the composer can't send

compose-lock-blocked = Débloquez pour envoyer des messages
compose-lock-dissolved = Cette communauté a été dissoute.
compose-lock-no-permission = Vous ne pouvez pas envoyer de messages dans ce salon
compose-lock-key-pending = Votre clé pour publier ici est en route
compose-lock-timed-out = Vous êtes en exclusion temporaire jusqu’au { $until }

## What closes the timeline

chat-end-blocked = Bloqué : vous ne recevrez plus de nouveaux messages de cette personne
chat-end-dissolved = Cette communauté a été dissoute par son propriétaire.
chat-end-dissolved-named = { $name } a été dissoute par son propriétaire.

## A chat's wallpaper

wallpaper-remove-title = Supprimer le fond d’écran?
wallpaper-remove-text = Cela supprimera le fond d’écran et rétablira le thème par défaut. Ce changement est synchronisé avec votre contact et vos autres appareils.
wallpaper-uploading = Téléversement…
wallpaper-uploading-percent = Téléversement… { $percent } %

## Blocking someone from a chat

block-user-title = Bloquer l’utilisateur
block-user-text = Voulez-vous vraiment bloquer cet utilisateur? Vous ne recevrez plus ses messages privés.

## Titles of the popup when a notification setting couldn't be saved

chat-notify-failed = Paramètres de notification
chat-mute-failed = Sourdine

## Jumping to the first unread message

unread-jump-syncing = Synchronisation…
unread-jump-syncing-percent = Synchronisation… { $percent } %
unread-jump-unreachable = Impossible d’atteindre le premier message non lu.

## A custom emoji that didn't load

emoji-unavailable-title = Émoji indisponible
emoji-unavailable-text = Cet émoji n’a pas pu être chargé (le serveur est peut-être hors ligne, ou le fichier a été supprimé).
emoji-unavailable-why = Cet émoji n’a pas pu être chargé ({ $why }).

## Blocking and unblocking

block-user-done = Utilisateur bloqué
unblock-user-done = Utilisateur débloqué
unblock-user-title = Débloquer l’utilisateur
unblock-user-text = Voulez-vous vraiment débloquer { $name }?
request-accept-failed = Échec de l’acceptation
wallpaper-remove-failed = Fond d’écran non supprimé
self-destruct-share-failed = Minuteur d’autodestruction inchangé
self-destruct-unshared = Le dernier message de { $name } n’est pas réglé pour disparaître. Son application ne partage peut-être pas encore le minuteur.
wallpaper-processing = Traitement de l’image…
wallpaper-bad-image = Impossible d’utiliser cette image
wallpaper-edit-mode = Le mode édition est activé.
wallpaper-static-title = Fonds d’écran fixes uniquement
wallpaper-static-text = Les fonds d’écran de Vector ne sont pas animés. Nous avons pris la première image de la vôtre à la place.
wallpaper-hidden-title = Fond d’écran
wallpaper-hidden-text = Votre fond d’écran est défini. Pour le voir, activez <b>Paramètres → Affichage → Fond d’écran</b>.
wallpaper-not-sent = Fond d’écran non envoyé

## A chat's header

chat-notes = Notes
chat-notes-subtitle = Notes chiffrées pour soi-même
chat-call = Appeler
chat-options = Options de la discussion
chat-menu-self-destruct = Minuteur d’autodestruction
chat-menu-auto-translate = Traduction automatique
chat-menu-edit-channel = Modifier le salon
chat-menu-wallpaper-change = Changer le fond d’écran
chat-menu-wallpaper-remove = Supprimer le fond d’écran

## How long new messages last

self-destruct-permanent = Permanent
self-destruct-channel = Minuteur du salon ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } an
   *[other] { $count } ans
}
self-destruct-weeks = { $count ->
    [one] { $count } semaine
   *[other] { $count } semaines
}
self-destruct-days = { $count ->
    [one] { $count } jour
   *[other] { $count } jours
}
self-destruct-hours = { $count ->
    [one] { $count } heure
   *[other] { $count } heures
}
self-destruct-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}
self-destruct-seconds = { $count ->
    [one] { $count } seconde
   *[other] { $count } secondes
}

## The timeline

chat-timeline = Messages
day-divider = <b>{ $day }</b>, { $time }
history-loading = Chargement des anciens messages…
history-failed = Impossible de charger les anciens messages
history-retry = Réessayer
chat-unread-divider = Nouveau
chat-start-channel-title = Bienvenue dans #{ $name }
chat-start-channel = C’est ici que commence le salon.
chat-start-channel-alone = C’est le tout début du salon, dites bonjour! 👋
chat-start-limited = C’est ici que commence votre historique.
chat-start-notes = C’est ici que commencent vos notes.
chat-start-dm = C’est ici que commence votre conversation.
unread-jump-lots = Beaucoup d’historique non lu : continuer à charger?
unread-jump-count = { NUMBER($count) }+ nouveaux messages

## A message request

request-title = Demande de message
request-load-pictures = Accepter pour charger les médias et le profil
request-load = Accepter pour charger les médias
request-block = Bloquer
request-accept = Accepter
emoji-why-cancelled = Annulé
emoji-why-not-found = Introuvable
emoji-why-invalid = Image invalide
emoji-why-too-large = Image trop volumineuse
emoji-why-no-cache = Aucun dossier de cache
emoji-why-bad-url = URL d’émoji invalide
emoji-why-integrity = L’image a échoué à la vérification d’intégrité
wallpaper-blur = Flou
wallpaper-brightness = Luminosité

## Who reacted

react-by-1 = réaction par { $a }
react-by-2 = réaction par { $a } et { $b }
react-by-3 = réaction par { $a }, { $b } et { $c }
react-by-more = { $count ->
    [one] réaction par { $a }, { $b }, { $c } et { $count } autre
    [many] réaction par { $a }, { $b }, { $c } et { $count } autres
   *[other] réaction par { $a }, { $b }, { $c } et { $count } autres
}
react-details = Clic droit pour les détails

## The button back to the newest message

jump-present = Aller au dernier message
jump-new = { $count ->
    [one] { $count } nouveau message
    [many] { $count } de nouveaux messages
   *[other] { $count } nouveaux messages
}
jump-new-many = 99+ nouveaux messages
share-choose-chat = Choisissez une discussion vers laquelle transférer
