### fr-CA: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = Couper pour moi
voice-unmute-for-me = Réactiver pour moi
voice-volume = Volume

voice-server-mute = Couper le micro (serveur)
voice-server-unmute = Réactiver le micro (serveur)
voice-server-deafen = Couper le son (serveur)
voice-server-undeafen = Réactiver le son (serveur)
voice-move-to = Déplacer vers { $channel }
voice-disconnect = Déconnecter

voice-sharing-their-screen = Partage son écran
voice-camera-on = Caméra activée
voice-muted = Micro coupé
voice-muted-by-mod = Micro coupé par la modération
voice-deafened = Son coupé
voice-deafened-by-mod = Son coupé par la modération
voice-live = En direct
voice-you = Vous
voice-stage-compact = Afficher seulement les visages
voice-stage-minimise = Réduire sur une ligne
voice-stage-expand = Afficher tout l’appel
voice-note-elsewhere = une autre application
voice-note-connecting = connexion
voice-elsewhere-tip = Participe à cet appel avec une autre application : vous ne vous entendez pas
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % de perte, direct
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % de perte, via un relais
voice-path-usual-direct = { $ms } ms (habituellement { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % de perte, direct
voice-path-usual-relay = { $ms } ms (habituellement { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % de perte, via un relais
voice-link-loss = { $percent } % de perte
voice-hide-their-screen = Masquer son écran
voice-show-their-screen = Afficher son écran

voice-mute-key = Couper le micro ({ $key })
voice-unmute-key = Réactiver le micro ({ $key })
voice-deafen-key = Couper le son ({ $key })
voice-undeafen-key = Réactiver le son ({ $key })
voice-camera-turn-off = Désactiver votre caméra
voice-camera-turn-on = Activer votre caméra
voice-screen-stop = Arrêter le partage de votre écran
voice-screen-share = Partager votre écran
voice-leave = Quitter l’appel
voice-join = Rejoindre le vocal
voice-joining = Connexion…

voice-your-screen = Votre écran
voice-their-screen = Écran partagé par { $name }
voice-smaller = Plus petit
voice-bigger = Plus grand
voice-hide = Masquer

voice-nobody = Personne n’est encore là
voice-in-call = { $count ->
    [one] { $count } dans l’appel
   *[other] { $count } dans l’appel
}
voice-sharing = Partage de votre écran
voice-sharing-watched = { $count ->
    [one] Partage de votre écran · { $count } spectateur
   *[other] Partage de votre écran · { $count } spectateurs
}
voice-no-mic = Pas d’accès au micro : les autres ne vous entendent pas
voice-unstable = Votre connexion est instable
voice-unstable-tip = La plupart de vos connexions sont lentes ou perdent des données
voice-no-audio = Sans audio
voice-waiting = En attente des autres · { $time }
voice-in-call-time = { $count ->
    [one] { $count } dans l’appel · { $time }
   *[other] { $count } dans l’appel · { $time }
}
voice-fallback-name = Vocal
voice-here-you = Vous êtes dans un appel vocal ici
voice-here-someone = Quelqu’un est dans un appel vocal
voice-restore = Retour au salon (Échap)
