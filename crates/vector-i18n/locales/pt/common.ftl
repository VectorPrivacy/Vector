### pt: machine-drafted, awaiting review by native speakers.
### Words and rows shared by many screens.

## Popup buttons

dialog-okay = OK
dialog-confirm = Confirmar
dialog-cancel = Cancelar
dialog-close = Fechar
dialog-open = Abrir
dialog-rename = Renomear
dialog-save = Guardar
dialog-shift-skip = Dica: mantenha Shift premido ao clicar para saltar esta confirmação.

## The window's title bar

window-minimize = Minimizar
window-restore = Restaurar
window-maximize = Maximizar
window-close = Fechar
help = Ajuda

## Vector Web

a11y-web-enable = Ativar suporte para leitor de ecrã

## Shown where an action's answer never came back

backend-stopped = Serviço interno parado

## Toasts once something is on the clipboard

copied = Copiado
copied-link = Ligação copiada
copied-clipboard = Copiado para a área de transferência
copied-app-link = Ligação da aplicação copiada
copy-link = Copiar ligação
save-failed = Falha ao guardar

## A download's progress

progress-mb = { NUMBER($done, minimumFractionDigits: 1, maximumFractionDigits: 1) }/{ NUMBER($total, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## Shown where an action was dropped before it finished

cancelled = Cancelado

## The placeholder in a search field

search = Pesquisar

## Copying an id

copy-id-message = Copiar ID da mensagem
    .done = ID da mensagem copiado
copy-id-user = Copiar ID do utilizador
    .done = ID do utilizador copiado
copy-id-role = Copiar ID do cargo
    .done = ID do cargo copiado
copy-id-community = Copiar ID da comunidade
    .done = ID da comunidade copiado
copy-id-channel = Copiar ID do canal
    .done = ID do canal copiado

## Lengths of time

time-seconds = { $count ->
    [0] { $count } segundos
    [one] { $count } segundo
    [many] { $count } de segundos
   *[other] { $count } segundos
}
time-minutes = { $count ->
    [0] { $count } minutos
    [one] { $count } minuto
    [many] { $count } de minutos
   *[other] { $count } minutos
}
time-hours = { $count ->
    [0] { $count } horas
    [one] { $count } hora
    [many] { $count } de horas
   *[other] { $count } horas
}
time-days = { $count ->
    [0] { $count } dias
    [one] { $count } dia
    [many] { $count } de dias
   *[other] { $count } dias
}
time-weeks = { $count ->
    [0] { $count } semanas
    [one] { $count } semana
    [many] { $count } de semanas
   *[other] { $count } semanas
}

## A countdown's short form

countdown-days = { $days }d { $hours }h
countdown-hours = { $hours }h { $minutes }m

## The Main Menu toggle

main-menu-pin = Fixar no menu principal
main-menu-unpin = Desafixar

## Numbers

percent = { $value }%

## Joining names

either = { $first } ou { $second }

## Stand-in names

community-unnamed = Comunidade

## File types in the system's file picker

picker-filter-images = Imagens
picker-filter-image = Imagem
picker-filter-audio = Ficheiros de áudio
picker-filter-program = Programas
picker-filter-files = Ficheiros
select-search = Pesquisar
select-no-match = Sem resultados
