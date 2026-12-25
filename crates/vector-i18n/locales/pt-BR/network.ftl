### pt-BR: machine-drafted, awaiting review by native speakers.

## Asked before calls, voice and multiplayer Mini Apps connect directly. <br> is a line break.

# $network is the network chosen in Settings, such as Tor or I2P.
outside-connect-title = Conectar fora do { $network }?
# Before the app knows which network is chosen.
outside-connect-title-unknown = Conectar fora da rede em uso?
outside-connect-text = Chamadas e Mini Apps multijogador se conectam diretamente.<br>As pessoas com quem você se conecta e o relay do iroh podem ver seu endereço IP.<br>Permitido até você fechar o Vector, trocar de conta ou mudar de rede.
outside-connect = Conectar

## Asked before a web link opens in the browser, off Clearnet. <br> is a line break.

outside-browser-title = Abrir no seu navegador?
# $network is the network chosen in Settings, such as Tor or I2P; $url is the link.
outside-browser-text = Ele carrega fora do { $network }.<br><br>{ $url }
# Before the app knows which network is chosen. $url is the link.
outside-browser-text-unknown = Ele carrega fora da rede em uso.<br><br>{ $url }
outside-browser-open = Abrir
outside-browser-copy = Copiar link
link-request-title = Abrir este link?
link-request-warning = Você ainda não aceitou esta pessoa. Só abra se confiar nela.
# $count is how many relays you use.
network-relays-unreachable = { $count ->
    [one] Não foi possível acessar seu relay, novas mensagens podem estar faltando
    [many] Não foi possível acessar nenhum dos seus { $count } de relays, novas mensagens podem estar faltando
   *[other] Não foi possível acessar nenhum dos seus { $count } relays, novas mensagens podem estar faltando
}
