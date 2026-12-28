### fr-CA: machine-drafted, awaiting review by native speakers.
### Appel 1 à 1 : fenêtre, commandes et panneau de connexion.

## What the call is doing

call-calling = Appel en cours…
call-incoming = Appel entrant
call-incoming-video = Appel vidéo entrant
call-connecting = Connexion…
call-peer-away = En attente de son retour…
call-reconnecting = Reconnexion…
call-status-muted = { $status } · micro coupé

## Why a call ended

call-ended = Appel terminé
call-ended-declined = Refusé
call-ended-busy = Occupé
call-ended-no-answer = Pas de réponse
call-ended-missed = Appel manqué
call-ended-connect-failed = Connexion impossible
call-ended-disconnected = Connexion perdue
call-ended-audio-failed = Microphone indisponible
call-ended-send-failed = Impossible de joindre les relais
call-ended-elsewhere = Répondu sur un autre appareil

## Controls

call-mic-off = L’accès au microphone est désactivé
call-mic-denied-muted = Votre micro est coupé : Vector n’a pas accès à votre microphone.
call-no-video = Cette personne ne peut pas recevoir de vidéo depuis cet appareil
call-camera-failed = Impossible d’ouvrir la caméra
call-screen-failed = Impossible de partager l’écran
call-not-in-call = Aucun appel en cours

## Asking for the microphone

call-mic-access-title = Accès au microphone
call-mic-access-text-macos = Vector n’a pas accès à votre microphone. Autorisez-le dans Réglages système → Confidentialité et sécurité → Microphone, puis réessayez.
call-mic-access-text-windows = Vector n’a pas accès à votre microphone. Autorisez-le dans Paramètres → Confidentialité → Microphone, puis réessayez.
call-mic-access-text-other = Vector n’a pas accès à votre microphone. Autorisez-le dans les paramètres des applications de votre appareil, puis réessayez.
call-mic-open-settings = Ouvrir les paramètres
call-mute = Couper le microphone
call-unmute = Réactiver le microphone
call-hang-up = Raccrocher
call-sound-earpiece = Son : téléphone
call-sound-headset = Son : casque
call-sound-speaker = Son : haut-parleur
call-sound-bluetooth = Son : Bluetooth
call-route-unavailable = Indisponible pour le moment
call-accept = Accepter
call-decline = Refuser
call-open-channel = Ouvrir le salon
call-their-volume = Volume de l’interlocuteur

## How good the connection is

call-quality-excellent = Excellente
call-quality-good = Bonne
call-quality-fair = Moyenne
call-quality-poor = Mauvaise
call-weak-connection = La connexion est lente ou perd des données

## The connection panel

call-your-voice = Votre voix
call-processing = Traitement de la voix
call-auto-gain = Gain automatique
call-echo-cancel = Annulation d’écho
call-noise-suppress = Suppression du bruit
call-connection = Connexion
call-quality = Qualité
call-measuring = Mesure…
call-delay = Latence
call-delay-ms = { $ms } ms
call-via-relay = via un relais
call-direct = directe
call-lost = Audio perdu
    .tip = Moments qu’il a fallu combler parce que l’audio était en retard ou manquant
call-lost-none = aucun
call-lost-under-one = moins de 1 %
call-bitrate = Débit
    .tip = Quantité de données utilisée par votre voix. Elle augmente sur une bonne connexion et diminue quand des paquets sont perdus
call-bitrate-kbps = { $kbps } kbit/s
call-bitrate-lowered = réduit, le réseau perd des paquets
call-bitrate-full = pleine qualité

## The connection graph

call-graph-measuring = Mesure de la connexion…
call-graph-delay = latence, jusqu’à { $ms } ms
call-graph-lost = audio perdu
call-graph-now = maintenant
call-graph-ago = il y a { $seconds } s
call-graph-lost-none = rien de perdu
call-graph-lost-under-one = moins de 1 % perdu
call-graph-lost-percent = { $percent } % perdu

## Cameras and screens

call-camera-off = Désactiver la caméra
call-camera-on = Activer la caméra
call-screen-stop = Arrêter le partage d’écran
call-screen-share = Partager l’écran
call-waiting-camera = En attente de sa caméra…
call-waiting-screen = En attente de son écran…
call-fill-window = Remplir la fenêtre
call-fill-with-camera = Remplir la fenêtre avec sa caméra
call-sharing-screen = { $name } partage un écran
call-their-camera-off = Sa caméra est désactivée
call-restore = Retour à la fenêtre d’appel (Échap)
call-swap = Inverser

## The panel's picture blocks

call-camera-quality = Qualité de la caméra
call-screen-quality = Qualité du partage d’écran
call-video-stats = { $size } · { $fps } i/s · { $kbps } kbit/s
call-video-size = { $size } · { $fps } i/s
call-adaptive = Adaptative
call-rung-low = Basse
call-rung-medium = Moyenne
call-rung-high = Élevée
call-rung-best = Maximale
call-rung-ultra = Ultra
call-window = Fenêtre
call-window-change = Changer…
call-sound = Son
call-sound-sharing = Partage
call-share-window-audio = Partager le son de la fenêtre
call-share-system-audio = Partager le son du système
call-sound-not-shared = Non partagé
call-sound-permission = Permission système requise
call-sound-unavailable = Non proposé par cette fenêtre
call-their-camera = Sa caméra
call-their-screen = Son écran

## Choosing what to share

call-share-unavailable = Le partage d’écran n’est pas disponible sur ce système
call-share-needs-portal = Sur ce bureau, le partage d’écran nécessite PipeWire et xdg-desktop-portal
call-share-desktop-asks = Votre bureau vous demandera quel écran ou quelle fenêtre partager.
call-share-entire-screen = Écran entier
call-share-screen = Écran { $number }
call-share-window = { $title } — { $app }
call-share-screen-gone = L’écran n’est plus disponible
call-share-window-closed = La fenêtre a été fermée
call-share-pixel-format = Le format de pixels de cet écran n’est pas pris en charge
call-in-progress = Un appel est en cours

## The camera

call-camera-blocked = L’accès à la caméra est bloqué dans les paramètres de confidentialité de votre système
call-camera-silent = La caméra n’a jamais répondu
call-camera-open-failed = Impossible d’ouvrir la caméra
call-share-looking = Recherche des écrans et des fenêtres…
call-share-screens = Écrans
call-share-windows = Fenêtres
call-share-something-else = Partager autre chose
call-share-button = Partager

call-stream-quality = Qualité de diffusion
call-stream-screen = Écran
call-stream-camera = Caméra
call-stream-sharp = Texte net
call-stream-smooth = Mouvement fluide
call-stream-full-size = Taille réelle
call-stream-spec = { $size } · { $fps } i/s · { $rate } Mbit/s
call-stream-chip = { $size } · { $fps } i/s
call-stream-auto-note = Suit votre connexion
call-stream-watching = Spectateurs : { $count } · environ { $rate } Mbit/s de votre téléversement
call-stream-copies = Chaque personne qui regarde reçoit sa propre copie : plus il y en a, plus votre débit montant est utilisé.
call-stream-relay = Passe par un relais, donc limité à { $rate } Mbit/s pour que les voix restent claires.
