### pt-BR: machine-drafted, awaiting review by native speakers.
### Words and rows shared by many screens.

## Popup buttons

dialog-okay = OK
dialog-confirm = Confirmar
dialog-cancel = Cancelar
dialog-close = Fechar
dialog-open = Abrir
dialog-rename = Renomear
dialog-save = Salvar

## The window's title bar

window-minimize = Minimizar
window-restore = Restaurar
window-maximize = Maximizar
window-close = Fechar
# Opens the online docs.
help = Ajuda

## Vector Web: a hidden button, first on the page, that a screen reader finds.

a11y-web-enable = Ativar suporte a leitor de tela

## Shown where an action's answer never came back, because the app's background half stopped

backend-stopped = O serviço interno parou

## Toasts once something is on the clipboard

copied = Copiado
copied-link = Link Copiado
copied-clipboard = Copiado para a Área de Transferência
copied-app-link = Link do App Copiado
copy-link = Copiar Link
# The answer when a save never came back.
save-failed = Falha ao salvar

## A download's progress

# $done and $total are megabytes.
progress-mb = { NUMBER($done, minimumFractionDigits: 1, maximumFractionDigits: 1) }/{ NUMBER($total, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## Shown where an action was dropped before it finished

cancelled = Cancelado

## The placeholder in a search field

search = Pesquisar

## Copying an id, in Advanced mode

copy-id-message = Copiar ID da Mensagem
    .done = ID da Mensagem Copiado
copy-id-user = Copiar ID do Usuário
    .done = ID do Usuário Copiado
copy-id-role = Copiar ID do Cargo
    .done = ID do Cargo Copiado
copy-id-community = Copiar ID da Comunidade
    .done = ID da Comunidade Copiado
copy-id-channel = Copiar ID do Canal
    .done = ID do Canal Copiado

## Lengths of time, for choices like a timeout's

# $count is how many seconds.
time-seconds = { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}
# $count is how many minutes.
time-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
# $count is how many hours.
time-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}
# $count is how many days.
time-days = { $count ->
    [one] { $count } dia
   *[other] { $count } dias
}
# $count is how many weeks.
time-weeks = { $count ->
    [one] { $count } semana
   *[other] { $count } semanas
}

## A countdown's short form

# $days and $hours are whole numbers, like "2d 5h".
countdown-days = { $days }d { $hours }h
# $hours and $minutes are whole numbers, like "3h 20m".
countdown-hours = { $hours }h { $minutes }min

## The Main Menu toggle on anything that can be pinned there

main-menu-pin = Fixar no Menu Principal
main-menu-unpin = Desafixar

## Numbers

# A percentage. $value is the number.
percent = { $value }%

## Joining names

# Two choices, either of which will do.
either = { $first } ou { $second }

## Stand-in names

# A community whose name hasn't arrived.
community-unnamed = Comunidade

## File types in the system's file picker

picker-filter-images = Imagens
picker-filter-image = Imagem
picker-filter-audio = Arquivos de Áudio
picker-filter-files = Arquivos
