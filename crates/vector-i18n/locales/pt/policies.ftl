### pt: machine-drafted, awaiting review by native speakers.

policies-relaxed = Descontraída
    .desc = Duas correspondências na mesma mensagem antes de dizer alguma coisa, com menor confiança.
policies-balanced = Equilibrada
    .desc = Basta uma correspondência, com a confiança própria deste modelo.
policies-strict = Rigorosa
    .desc = Basta uma correspondência, com maior confiança.
policies-sensitivity = Sensibilidade
policies-sensitivity-intro = A sensibilidade define o que é preciso para acionar uma regra e quão fiável é o resultado.
policies-sensitivity-relaxed = Descontraída: duas correspondências numa mensagem, com menor confiança.
policies-sensitivity-balanced = Equilibrada: uma correspondência, com a confiança própria do modelo.
policies-sensitivity-strict = Rigorosa: uma correspondência, com maior confiança.

## Why a policy can't be previewed yet

policies-not-ready = Esta política ainda não está pronta.
policies-no-rules = Adicione pelo menos uma regra antes de pré-visualizar.
policies-no-domains = Uma das suas regras não tem domínios.
policies-no-words = Uma das suas regras não tem palavras.
policies-invalid = Esta política não é válida.
policies-save-failed = Não foi possível guardar a política

## The policy list

policies-builtin = Regras do Vector
policies-builtin-running = A vigiar vagas de raids · em execução
policies-builtin-replaced = Substituída pela sua própria versão abaixo.
policies-inspect = Ver as regras
policies-active = { $count ->
    [0] { $count } regras · ativas
    [one] { $count } regra · ativa
    [many] { $count } de regras · ativas
   *[other] { $count } regras · ativas
}
policies-paused = { $count ->
    [0] { $count } regras · em pausa
    [one] { $count } regra · em pausa
    [many] { $count } de regras · em pausa
   *[other] { $count } regras · em pausa
}
policies-not-running = Não está em execução: { $reason }
policies-not-running-invalid = Não está em execução: inválida

## Templates and the editor

policies-templates = Começar a partir de um modelo
policies-catches = Apanha: { $example }
policies-after-another = só depois de outra regra disparar
policies-no-channels = Esta comunidade não tem canais.
policies-loading-channels = A carregar canais…
policies-words-placeholder = uma palavra por linha
policies-spoiler-placeholder = Filtro de spoilers

## The preview

policies-preview-failed = Não está pronta: { $reason }
policies-preview-head = Nos últimos 7 dias isto teria sinalizado { $count ->
    [one] <b>{ $count }</b> membro
    [many] <b>{ $count }</b> de membros
   *[other] <b>{ $count }</b> membros
} e citado { $cited ->
    [one] <b>{ $cited }</b> mensagem
    [many] <b>{ $cited }</b> de mensagens
   *[other] <b>{ $cited }</b> mensagens
}.
policies-preview-nothing = { $count ->
    [0] Verificada com { $count } mensagens, e nada acionou esta regra. Normalmente é boa notícia, mas também significa que a pré-visualização não consegue dizer se a regra funciona. Experimente uma palavra que saiba que alguém já usou.
    [one] Verificada com { $count } mensagem, e nada acionou esta regra. Normalmente é boa notícia, mas também significa que a pré-visualização não consegue dizer se a regra funciona. Experimente uma palavra que saiba que alguém já usou.
    [many] Verificada com { $count } de mensagens, e nada acionou esta regra. Normalmente é boa notícia, mas também significa que a pré-visualização não consegue dizer se a regra funciona. Experimente uma palavra que saiba que alguém já usou.
   *[other] Verificada com { $count } mensagens, e nada acionou esta regra. Normalmente é boa notícia, mas também significa que a pré-visualização não consegue dizer se a regra funciona. Experimente uma palavra que saiba que alguém já usou.
}
policies-shielded-name = { $count ->
    [0] { $name } ({ $count } msgs)
    [one] { $name } ({ $count } msg)
    [many] { $name } ({ $count } de msgs)
   *[other] { $name } ({ $count } msgs)
}
policies-shielded = { $count ->
    [0] { $count } membros fiáveis também corresponderam a esta regra e só foram poupados pela sua reputação: { $names }. Se esta regra se destina a raiders, está a apanhar conversa normal.
    [one] { $count } membro fiável também correspondeu a esta regra e só foi poupado pela sua reputação: { $names }. Se esta regra se destina a raiders, está a apanhar conversa normal.
    [many] { $count } de membros fiáveis também corresponderam a esta regra e só foram poupados pela sua reputação: { $names }. Se esta regra se destina a raiders, está a apanhar conversa normal.
   *[other] { $count } membros fiáveis também corresponderam a esta regra e só foram poupados pela sua reputação: { $names }. Se esta regra se destina a raiders, está a apanhar conversa normal.
}
policies-unchecked = Não verificado aqui: { $rules }
policies-suspected = { $score } · suspeito
policies-provable = { $score } · comprovável
policies-checking = A verificar o histórico real…
policies-preview = Pré-visualizar no histórico real
policies-enable = Ativar esta política
policies-preview-first = Pré-visualizar antes de ativar
