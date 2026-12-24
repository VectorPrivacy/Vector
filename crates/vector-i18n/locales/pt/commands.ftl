### pt: machine-drafted, awaiting review by native speakers.
### The / command picker, and the commands built into Vector.

command-text-arg = A mensagem a colorir
command-message-arg = O que dizer antes
command-rainbow = Envie a sua mensagem em cores do arco-íris
command-gradient = Faça a mensagem passar de uma cor para outra
command-gradient-from = A cor em que começa: um nome ou #hex
command-gradient-to = A cor em que termina: um nome ou #hex
command-colour = Envie a sua mensagem numa só cor
command-colour-arg = A sua cor: um nome ou #hex
command-time = Uma hora que todos veem no seu próprio fuso horário
command-time-arg = Como “friday 8pm” ou “in 2 hours”
command-face = Adicionar { $face } à sua mensagem
command-coinflip = Lançar uma moeda ao ar: cara ou coroa
command-coinflip-heads = 🪙 Moeda ao ar: **Cara**
command-coinflip-tails = 🪙 Moeda ao ar: **Coroa**
command-translate = Traduza a sua mensagem e edite-a antes de enviar
command-translate-language = Um idioma ou o respetivo código, como “ja” ou “alemão”
command-translate-text = O que traduzir
command-translate-unknown = /translate: o Vector não traduz para “{ $language }”

## When a command's arguments don't fit

command-arg-too-long = “{ $name }” é demasiado longo (máx. 1024 caracteres)
command-arg-whole-number = “{ $name }” tem de ser um número inteiro
command-arg-number = “{ $name }” tem de ser um número
command-arg-bool = “{ $name }” tem de ser true ou false
command-arg-user = “{ $name }” tem de ser um utilizador (npub)
command-arg-choice = “{ $name }” tem de ser um de: { $choices }
command-arg-colour = “{ $name }” tem de ser um nome de cor ou #hex
command-arg-missing = Falta o argumento obrigatório “{ $name }”
command-unclosed-quote = Aspas por fechar em /{ $command }
command-error = /{ $command }: { $error }

## The picker

command-loading-bots = { $count ->
    [0] A carregar { $count } bots…
    [one] A carregar { $count } bot…
    [many] A carregar { $count } de bots…
   *[other] A carregar { $count } bots…
}
command-finding-bots = A procurar bots…
command-recent = Usados recentemente
command-checking-updates = A procurar atualizações
command-using = A usar <b>{ $command }</b> com <bot>{ $bot }</bot>
