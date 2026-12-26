### fr: machine-drafted, awaiting review by native speakers.

### Le réseau par lequel passe le trafic du compte, et en sortir.

## Asked before calls, voice and multiplayer Mini Apps connect directly. <br> is a line break.

# $network is the network chosen in Settings, such as Tor or I2P.
outside-connect-title = Se connecter en dehors de { $network } ?
# Before the app knows which network is chosen.
outside-connect-title-unknown = Se connecter en dehors du réseau utilisé ?
outside-connect-text = Les appels et les mini-apps multijoueurs se connectent directement.<br>Les personnes avec qui vous vous connectez et le relais iroh peuvent voir votre adresse IP.<br>Autorisé jusqu’à ce que vous fermiez Vector, changiez de compte ou de réseau.
outside-connect = Se connecter

## Asked before a web link opens in the browser, off Clearnet. <br> is a line break.

outside-browser-title = Ouvrir dans votre navigateur ?
# $network is the network chosen in Settings, such as Tor or I2P; $url is the link.
outside-browser-text = Il se charge en dehors de { $network }.<br><br>{ $url }
# Before the app knows which network is chosen. $url is the link.
outside-browser-text-unknown = Il se charge en dehors du réseau utilisé.<br><br>{ $url }
outside-browser-open = Ouvrir
outside-browser-copy = Copier le lien
link-request-title = Ouvrir ce lien ?
link-request-warning = Vous n’avez pas encore accepté cette personne. N’ouvrez ce lien que si vous lui faites confiance.
# $count is how many relays you use.
network-relays-unreachable = { $count ->
    [one] Votre relais est injoignable, il peut manquer de nouveaux messages
   *[other] Aucun de vos { $count } relais n’est joignable, il peut manquer de nouveaux messages
}
