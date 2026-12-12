### pt: machine-drafted, awaiting review by native speakers.

server-notice-offline = O Vector não conseguiu alcançar este servidor recentemente. Os envios são encaminhados para outro lado até ele voltar a responder.
server-notice-maxed = Uma quota deste servidor está esgotada. Os envios são encaminhados para outro lado até ser libertada.
server-notice-no-access = Este servidor não aceita envios da sua conta.
server-notice-disabled = Desativado — os envios não são encaminhados para aqui.
server-remove = Remover
server-add-failed = Não foi possível adicionar o servidor
server-disable = Desativar
server-enable = Ativar
server-latency = Latência
server-upload = Envio
server-best = Melhor
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [0] { $count } envios
    [one] { $count } envio
    [many] { $count } de envios
   *[other] { $count } envios
}
server-speed-of-last = { $count ->
    [0] Velocidade dos seus últimos { $count } envios
    [one] Velocidade do seu último envio
    [many] Velocidade dos seus últimos { $count } de envios
   *[other] Velocidade dos seus últimos { $count } envios
}
server-meter-of = de { $size }
server-accepts-up-to = Aceita ficheiros até { $size }.
server-no-access = Sem acesso
server-member = Membro
server-your-plan = O seu plano
server-per-file = por ficheiro
server-storage = Armazenamento
server-files = { $count ->
    [0] { $count } ficheiros
    [one] { $count } ficheiro
    [many] { $count } de ficheiros
   *[other] { $count } ficheiros
}
server-today = Hoje
server-resets = repõe às 00:00 UTC
server-caps-title = O que aprendemos
server-caps-blurb = Este servidor não diz o que aceita, por isso o Vector aprende à medida que envia: o maior ficheiro que aceitou de cada tipo e os tipos que recusou. Os envios são encaminhados automaticamente para o servidor mais adequado.
server-caps-loading = A carregar…
server-caps-error = Não foi possível carregar os dados de capacidades.
server-caps-none = Ainda não há dados de capacidades. O Vector aprende os limites de tipo e tamanho de ficheiros de cada servidor à medida que envia ficheiros.
server-caps-accepts = Aceita
server-caps-limited = Limitado em tamanho
server-caps-rejects = Recusa
server-cap-encrypted = Cifrado
    .tip = Testado com dados de conversa cifrados
server-cap-public = Público
    .tip = Testado com envios públicos (avatar, banner, etc.)
server-cap-max = máx. { $size }
server-cap-rejects-from = recusa ≥ { $size }

server-exists = O servidor já existe
server-not-found = Servidor não encontrado
server-is-default = Não é possível adicionar um servidor predefinido como personalizado
