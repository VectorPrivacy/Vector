### pt-BR: machine-drafted, awaiting review by native speakers.

## Sensitivity, how much it takes to trip a rule

policies-relaxed = Relaxada
    .desc = Duas ocorrências em uma mensagem antes de agir, com menos confiança.
policies-balanced = Equilibrada
    .desc = Uma ocorrência basta, com a confiança própria deste modelo.
policies-strict = Rigorosa
    .desc = Uma ocorrência basta, com mais confiança.
policies-sensitivity = Sensibilidade
policies-sensitivity-intro = A sensibilidade define o quanto é preciso para acionar uma regra e quão confiável é o resultado.
policies-sensitivity-relaxed = Relaxada: duas ocorrências em uma mensagem, com menos confiança.
policies-sensitivity-balanced = Equilibrada: uma ocorrência, com a confiança própria do modelo.
policies-sensitivity-strict = Rigorosa: uma ocorrência, com mais confiança.

## Why a policy can't be previewed yet

policies-not-ready = Esta política ainda não está pronta.
policies-no-rules = Adicione pelo menos uma regra antes de ver a prévia.
policies-no-domains = Uma das suas regras não tem nenhum domínio.
policies-no-words = Uma das suas regras não tem nenhuma palavra.
policies-invalid = Esta política não é válida.
policies-save-failed = Não foi possível salvar a política

## The policy list

policies-builtin = Regras do Vector
policies-builtin-running = Vigiando ondas de raid · em execução
policies-builtin-replaced = Substituída pela sua própria versão abaixo.
policies-inspect = Ver as regras
# $count is how many rules the policy has.
policies-active = { $count ->
    [one] { $count } regra · ativa
    [many] { $count } de regras · ativas
   *[other] { $count } regras · ativas
}
# $count is how many rules the policy has.
policies-paused = { $count ->
    [one] { $count } regra · pausada
    [many] { $count } de regras · pausadas
   *[other] { $count } regras · pausadas
}
# $reason is why the engine refused it, from the engine in English.
policies-not-running = Não está em execução: { $reason }
policies-not-running-invalid = Não está em execução: inválida

## Templates and the editor

# Shown in capitals
policies-templates = Comece por um modelo
# $example is a message the template would catch.
policies-catches = Pega: { $example }
policies-after-another = só depois que outra regra dispara
policies-no-channels = Esta comunidade não tem canais.
policies-loading-channels = Carregando canais…
policies-words-placeholder = uma palavra por linha
policies-spoiler-placeholder = Filtro de spoiler

## The preview

# $reason is why the preview couldn't run.
policies-preview-failed = Não está pronta: { $reason }
# $count is how many members it would have flagged, $cited how many messages it cited. The <b> parts are emphasised.
policies-preview-head = Nos últimos 7 dias isto teria sinalizado { $count ->
    [one] <b>{ $count }</b> membro
    [many] <b>{ $count }</b> de membros
   *[other] <b>{ $count }</b> membros
} e citado { $cited ->
    [one] <b>{ $cited }</b> mensagem
    [many] <b>{ $cited }</b> de mensagens
   *[other] <b>{ $cited }</b> mensagens
}.
# $count is how many messages were checked.
policies-preview-nothing = { $count ->
    [one] Verificada em { $count } mensagem, e nada acionou esta regra. Normalmente é uma boa notícia, mas também significa que a prévia não consegue dizer se a regra funciona. Tente uma palavra que você sabe que alguém já usou.
    [many] Verificada em { $count } de mensagens, e nada acionou esta regra. Normalmente é uma boa notícia, mas também significa que a prévia não consegue dizer se a regra funciona. Tente uma palavra que você sabe que alguém já usou.
   *[other] Verificada em { $count } mensagens, e nada acionou esta regra. Normalmente é uma boa notícia, mas também significa que a prévia não consegue dizer se a regra funciona. Tente uma palavra que você sabe que alguém já usou.
}
# A trusted member the rule also caught. $name is who, $count how many of their messages.
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } msg)
    [many] { $name } ({ $count } de msgs)
   *[other] { $name } ({ $count } msgs)
}
# $count is how many trusted members matched, $names who, separated by commas.
policies-shielded = { $count ->
    [one] { $count } membro confiável também correspondeu a esta regra e só foi poupado pela sua reputação: { $names }. Se esta regra é para raiders, ela está pegando conversa normal.
    [many] { $count } de membros confiáveis também corresponderam a esta regra e só foram poupados pela reputação: { $names }. Se esta regra é para raiders, ela está pegando conversa normal.
   *[other] { $count } membros confiáveis também corresponderam a esta regra e só foram poupados pela reputação: { $names }. Se esta regra é para raiders, ela está pegando conversa normal.
}
# $rules names the rules the preview couldn't check, separated by commas.
policies-unchecked = Não verificado aqui: { $rules }
# $score is how strongly the member was flagged.
policies-suspected = { $score } · suspeito
# $score is how strongly the member was flagged.
policies-provable = { $score } · comprovável
policies-checking = Verificando o histórico real…
policies-preview = Ver prévia com o histórico real
policies-enable = Ativar esta política
policies-preview-first = Veja a prévia antes de ativar
