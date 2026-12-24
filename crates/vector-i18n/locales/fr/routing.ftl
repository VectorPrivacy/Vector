### fr: machine-drafted, awaiting review by native speakers.

## Paramètres > Confidentialité > Routage : une pastille par réseau, la carte de celui affiché, puis les
## paramètres propres à ce réseau. Tor et I2P sont des noms et restent tels quels.

routing-standard = Standard
routing-in-use = Utilisé
routing-choose = Choisissez comment Vector se connecte.
# $network is the network's name, like Tor or I2P.
routing-missing = Cette version n’inclut pas { $network }.
routing-direct-note = Se connecte directement aux relais et serveurs.
routing-connected = Connecté.
# $percent is a whole number from 0 to 100.
routing-bootstrapping-at = Initialisation { $percent } %…
routing-bootstrapping = Initialisation…
routing-failed = Échec du démarrage.
routing-starting = Démarrage…
routing-connected-inside = Connecté à l’intérieur d’I2P uniquement.
routing-finding-router = Recherche de votre routeur…
routing-building-tunnels = Construction des tunnels…
routing-not-in-use = Non utilisé.
routing-held-call = Terminez l’appel pour changer de réseau.
routing-held-tor = Attendez que Tor ait fini de se connecter.
# $seconds is a whole number of seconds.
routing-retrying-in = Nouvel essai dans { $seconds } s.
routing-retry-now = Réessayer maintenant
routing-retry = Réessayer
routing-choose-title = Choisir un réseau
routing-tor-title = Faire passer le trafic par Tor
routing-direct-title = Connexion directe
# $network is the network's name, like I2P.
routing-route-through = Faire passer le trafic par { $network }
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-connected = { $network } connecté.
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-failed = Échec du démarrage de { $network }.
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-connecting = { $network } en cours de connexion.
routing-visit-tor = Visiter torproject.org
# $network is the network's name, like Tor or I2P, or the word for Standard.
routing-use = Utiliser { $network }

## Tor

routing-tor-external = Utiliser un Tor déjà lancé
routing-save = Enregistrer
routing-find = Détecter
routing-port = Port
# $port is a port number.
routing-found-tor-browser = Tor Browser trouvé sur le port { $port }.
# $port is a port number.
routing-found-tor = Tor trouvé sur le port { $port }.
routing-no-tor = Aucun Tor trouvé. Ouvrez Tor Browser ou lancez tor.
routing-bridges = Utiliser des ponts
routing-multi-circuit = Multi-circuit
routing-bridges-none = Aucun pont configuré.
# $count is how many bridges are saved.
routing-bridges-count = { $count ->
    [one] { $count } pont configuré
    [many] { $count } ponts configurés
   *[other] { $count } ponts configurés
}
routing-obfs4-missing = Les ponts obfs4 ont besoin d’obfs4proxy. Vous ne pourrez pas enregistrer tant qu’il n’est pas installé.
routing-bridges-hint = Un pont par ligne. obfs4 est recommandé, car il contourne les blocages. Pour les ponts privés, le format simple « IP:port empreinte » fonctionne aussi.
routing-bridges-get = Obtenez des ponts sur bridges.torproject.org.
routing-apply-reconnect = Appliquer et se reconnecter
routing-circuit-new-tip = Construire un nouveau circuit
routing-circuit-new = Nouveau
routing-circuits = Circuits
routing-circuit-active = Circuit actif
routing-circuits-external = C’est ce Tor qui crée les circuits. « Nouveau » en donne un neuf à chaque serveur.
# Under the number of open circuits, which shows larger beside it. $count is that number.
routing-circuits-active = { $count ->
    [one] circuit actif
    [many] circuits actifs
   *[other] circuits actifs
}
# $hosts is how many relays and servers the circuits serve.
routing-circuits-across = { $hosts ->
    [one] sur { $hosts } serveur. Le circuit de chacun est dans ses infos.
    [many] sur { $hosts } relais et serveurs. Le circuit de chacun est dans ses infos.
   *[other] sur { $hosts } relais et serveurs. Le circuit de chacun est dans ses infos.
}
routing-circuit-building = Construction du circuit…
# $error is the reason, as the network gave it.
routing-circuit-failed = Échec : { $error }
routing-circuit-none = Aucun circuit actif.
routing-hop-guard = Garde
routing-hop-middle = Milieu
routing-hop-exit = Sortie
routing-hop-onion = Onion
routing-hop-rendezvous = Rendez-vous
# A circuit hop that is also a bridge. $position is the hop's name, like Guard.
routing-hop-bridge = { $position } · Pont

## I2P

routing-connection = Connexion
routing-test = Tester
routing-router = Routeur
# $user is the user name the router knows Vector by.
routing-signs-in-as = Se connecte en tant que { $user }.
routing-remove = Retirer
routing-sam-password = Mot de passe SAM
routing-username = Nom d’utilisateur
routing-password = Mot de passe
routing-add-sam-password = Ajouter un mot de passe SAM
routing-address = Adresse
routing-address-account = vos relais
routing-address-shared = autres serveurs
routing-new-address = Nouvelle adresse
routing-renew = Renouveler
routing-i2p-only = I2P uniquement
routing-stranded = Aucun de vos relais n’est sur I2P.
routing-open-network = Réseau ouvert
routing-only-note = Uniquement les serveurs I2P et les adresses I2P que vous avez ajoutées.
routing-outproxies = Proxys de sortie
routing-reset = Réinitialiser
routing-move-up = Monter
routing-move-down = Descendre
routing-stale = Dernier état connu. I2P n’est pas connecté.
routing-on = Activé
routing-off = Désactivé
routing-name = Nom
routing-add-outproxy = Ajouter un proxy de sortie
# $count is the most outproxies allowed.
routing-outproxies-max = Vous pouvez ajouter jusqu’à { $count } proxys de sortie.
routing-foot = Fonctionne avec i2pd ou Java I2P avec SAM activé.
routing-health-untried = Non essayé
# $minutes is a whole number of minutes.
routing-health-resting = En pause { $minutes } min
routing-health-failing = En échec
routing-health-ok = OK
# $ports is a list of port numbers, like "80, 443".
routing-health-ok-except = OK, sauf le port { $ports }
# $ports is a list of port numbers, like "80, 443".
routing-health-refuses = Refuse le port { $ports }
routing-health-unreached = Pas encore joint

## The line over the chat list while the network holds traffic back. The pane is narrow, so
## these are short.

routing-notice-router-unreachable = Le routeur I2P ne répond pas.
routing-notice-sam-refused = Ce port n’est pas un routeur I2P.
routing-notice-sam-too-old = Routeur I2P trop ancien pour Vector.
routing-notice-sam-auth-required = Le routeur I2P demande un mot de passe.
routing-notice-sam-auth-failed = Le routeur I2P a refusé le mot de passe.
routing-notice-session-failed = Le routeur I2P n’a pas pu ouvrir de session.
routing-notice-session-lost = Reconnexion à I2P.
routing-notice-tor-failed = Tor n’a pas pu se connecter.
# $network is the network's name, like Tor or I2P.
routing-notice-not-starting = { $network } ne démarre pas.
routing-notice-unnamed-not-starting = Le réseau ne démarre pas.
routing-notice-stranded = Le mode I2P uniquement est activé et aucun de vos relais n’est sur I2P.
routing-notice-no-outproxy = Aucun proxy de sortie n’est joignable pour le moment.

## Routing's popups, toasts and notes

routing-new-address-toast = Nouvelle adresse I2P utilisée.
routing-port-auto = Auto
routing-i2p-only-ask = Activer le mode I2P uniquement ?
routing-i2p-only-ask-text = Aucun de vos relais n’est sur I2P. Activer le mode I2P uniquement malgré tout ?
routing-i2p-only-ask-confirm = Activer
# $name is the outproxy's name.
routing-outproxy-remove-ask = Retirer { $name } ?
routing-outproxy-remove-text = Vector cessera d’utiliser ce proxy de sortie.
routing-outproxies-reset-ask = Utiliser les proxys de sortie intégrés ?
routing-outproxies-reset-own = Vos propres proxys de sortie sont retirés.
routing-outproxies-reset-order = L’ordre d’origine est rétabli.
routing-address-copied = Adresse copiée
# $port is a port number.
routing-no-router = Aucun routeur I2P n’a répondu sur le port { $port }.
routing-switch-i2p-ask = Passer à I2P ?
# $reason is why the router check failed, in one or more sentences.
routing-switch-i2p-text = { $reason } Passer quand même ?
routing-switch = Passer
routing-keep-realtime-ask = Garder votre session de mini-app ?
# $network is the network's name, like Tor or I2P.
routing-keep-realtime-text = Elle se connecte directement, en dehors de { $network }.
# $network is the network's name, like Tor or I2P.
routing-keep-realtime-end = Terminez-la pour garder tout sur { $network }.
routing-keep = Garder
routing-end = Terminer
routing-bridges-add-apply = Ajoutez des lignes de pont, puis Appliquer.
routing-bridges-add-save = Ajoutez des lignes de pont, puis Enregistrer.
routing-bridges-enabling = Activation des ponts, reconnexion…
routing-bridges-disabling = Désactivation des ponts, reconnexion…
routing-bridges-applying = Application et reconnexion…
routing-bridges-saving = Enregistrement…
routing-bridges-enabled = Ponts activés. Tor s’est reconnecté.
routing-bridges-disabled = Ponts désactivés. Tor s’est reconnecté directement.
routing-bridges-on = Ponts activés. Tor se connectera par leur intermédiaire.
routing-bridges-off = Ponts désactivés. Tor se connectera directement.
routing-bridges-saved = Ponts enregistrés. Tor les utilisera.
routing-bridges-applied = Ponts appliqués. Tor s’est reconnecté.
routing-port-range = Saisissez un port de 1 à 65535.

## Why a network change was refused

routing-pref-not-loaded = Le réglage du réseau n’est pas encore chargé.
routing-change-before-login = Le réseau ne peut être changé ici qu’avant la connexion.
routing-finish-signer = Terminez ou annulez d’abord la connexion au signataire.
routing-end-call = Terminez l’appel pour changer de réseau.
routing-save-failed = Impossible d’enregistrer le choix du réseau. Il s’applique jusqu’au redémarrage de Vector.
routing-alias-needs-network = Utilisez Tor ou I2P pour vérifier cette adresse.
routing-alias-own-relays = Vector ne les recherche que pour vos propres relais.
routing-tor-before-login = Tor ne peut être activé ici qu’avant la connexion.
routing-circuit-timeout = Délai dépassé lors de la préparation du circuit (20 s)
