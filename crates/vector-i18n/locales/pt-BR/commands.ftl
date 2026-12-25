### pt-BR: machine-drafted, awaiting review by native speakers.
### The / command picker, and the commands built into Vector.

# $colour is "colour" or "color".
command-text-arg = A mensagem para colorir
command-message-arg = O que dizer antes
# $colours is "colours" or "colors".
command-rainbow = Envie sua mensagem em cores do arco-íris
# $colour is "colour" or "color".
command-gradient = Faça sua mensagem passar de uma cor para outra
# $colour is "colour" or "color".
command-gradient-from = A cor em que ela começa: um nome ou #hex
# $colour is "colour" or "color".
command-gradient-to = A cor em que ela termina: um nome ou #hex
# $colour is "colour" or "color".
command-colour = Envie sua mensagem em uma só cor
# $colour is "colour" or "color".
command-colour-arg = Sua cor: um nome ou #hex
command-time = Um horário que todos veem no próprio fuso
# The examples are typed in English, which is what Vector reads, so keep them as they are.
command-time-arg = Como “friday 8pm” ou “in 2 hours”
# $face is a text face, like ¯\_(ツ)_/¯.
command-face = Adicionar { $face } à sua mensagem
command-coinflip = Jogue uma moeda: cara ou coroa
# Sent into the chat. ** makes the result bold.
command-coinflip-heads = 🪙 Cara ou coroa: **Cara**
# Sent into the chat. ** makes the result bold.
command-coinflip-tails = 🪙 Cara ou coroa: **Coroa**
command-translate = Traduza sua mensagem e edite antes de enviar
command-translate-language = Um idioma ou o código dele, como “ja” ou “alemão”
command-translate-text = O que traduzir
command-translate-unknown = /translate: o Vector não traduz para “{ $language }”

## When a command's arguments don't fit.

# $name is the argument.
command-arg-too-long = "{ $name }" é longo demais (máx. 1024 caracteres)
# $name is the argument.
command-arg-whole-number = "{ $name }" deve ser um número inteiro
# $name is the argument.
command-arg-number = "{ $name }" deve ser um número
# $name is the argument.
command-arg-bool = "{ $name }" deve ser true ou false
# $name is the argument.
command-arg-user = "{ $name }" deve ser um usuário (npub)
# $name is the argument and $choices lists what it can be.
command-arg-choice = "{ $name }" deve ser um destes: { $choices }
# $name is the argument, and $colour is "colour" or "color".
command-arg-colour = "{ $name }" deve ser um nome de cor ou #hex
# $name is the argument.
command-arg-missing = Falta o argumento obrigatório "{ $name }"
# $command is the command's name.
command-unclosed-quote = Aspas não fechadas em /{ $command }
# $command is the command's name and $error what's wrong.
command-error = /{ $command }: { $error }

## The picker

# $count is how many bots are loading.
command-loading-bots = { $count ->
    [one] Carregando { $count } bot…
   *[other] Carregando { $count } bots…
}
command-finding-bots = Procurando bots…
command-recent = Usados recentemente
command-checking-updates = Verificando atualizações
# The strip above the composer while a command's form is open.
command-using = Usando <b>{ $command }</b> com <bot>{ $bot }</bot>
