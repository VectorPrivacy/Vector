### pt-BR: machine-drafted, awaiting review by native speakers.

server-notice-offline = O Vector não conseguiu alcançar este servidor recentemente. Os envios são roteados para outro lugar até ele responder de novo.
server-notice-maxed = Um limite neste servidor foi atingido. Os envios são roteados para outro lugar até ele liberar.
server-notice-no-access = Este servidor não aceita envios da sua conta.
server-notice-disabled = Desativado — os envios não são roteados para cá.
server-remove = Remover
server-add-failed = Não foi possível adicionar o servidor
server-disable = Desativar
server-enable = Ativar
server-latency = Latência
server-upload = Envio
server-best = Melhor
server-unit-ms = ms
server-unit-mbits = Mbit/s
# $speed is a number of megabits a second.
server-mbits = { $speed } Mbit/s
# $count is how many files this device has uploaded there.
server-uploads = { $count ->
    [one] { $count } envio
    [many] { $count } de envios
   *[other] { $count } envios
}
# $count is how many of the latest uploads the chart shows.
server-speed-of-last = { $count ->
    [one] Velocidade do seu último envio
    [many] Velocidade dos seus últimos { $count } de envios
   *[other] Velocidade dos seus últimos { $count } envios
}
# A meter's limit. $size is an amount of data, like "4.2 GB".
server-meter-of = de { $size }
# $size is a file size, like "100 MB".
server-accepts-up-to = Aceita arquivos de até { $size }.
server-no-access = Sem acesso
server-member = Membro
server-your-plan = Seu plano
server-per-file = por arquivo
server-storage = Armazenamento
# $count is how many files are stored there.
server-files = { $count ->
    [one] { $count } arquivo
    [many] { $count } de arquivos
   *[other] { $count } arquivos
}
server-today = Hoje
server-resets = reinicia às 00:00 UTC
server-caps-title = O que aprendemos
server-caps-blurb = Este servidor não diz o que aceita, então o Vector aprende conforme você envia: o maior arquivo que ele já aceitou de cada tipo e os tipos que recusou. Os envios são roteados automaticamente para o servidor mais adequado.
server-caps-loading = Carregando…
server-caps-error = Não foi possível carregar os dados de capacidade.
server-caps-none = Ainda não há dados de capacidade. O Vector aprende os limites de tipo e tamanho de arquivo de cada servidor conforme você envia arquivos.
server-caps-accepts = Aceita
server-caps-limited = Limitado por tamanho
server-caps-rejects = Recusa
server-cap-encrypted = Criptografado
    .tip = Testado com dados de chat criptografados
server-cap-public = Público
    .tip = Testado com envios públicos (avatar, banner etc.)
# $size is a file size, like "25 MB".
server-cap-max = máx. { $size }
# $size is a file size, like "25 MB".
server-cap-rejects-from = recusa ≥ { $size }

## Why a media server couldn't be added or changed

server-exists = O servidor já existe
server-not-found = Servidor não encontrado
server-is-default = Não é possível adicionar um servidor padrão como personalizado
