### nl: machine-drafted, awaiting review by native speakers.

### Words and rows shared by many screens.

## Popup buttons

dialog-okay = Oké
dialog-confirm = Bevestigen
dialog-cancel = Annuleren
dialog-close = Sluiten
dialog-open = Openen
dialog-rename = Hernoemen
dialog-save = Opslaan
dialog-shift-skip = Tip: houd Shift ingedrukt terwijl je klikt om deze vraag over te slaan.

## The window's title bar

window-minimize = Minimaliseren
window-restore = Herstellen
window-maximize = Maximaliseren
window-close = Sluiten
help = Help

## Vector Web: a hidden button, first on the page, that a screen reader finds.

a11y-web-enable = Ondersteuning voor schermlezers aanzetten

## Shown where an action's answer never came back, because the app's background half stopped

backend-stopped = De app is op de achtergrond gestopt

## Toasts once something is on the clipboard

copied = Gekopieerd
copied-link = Link gekopieerd
copied-clipboard = Gekopieerd naar klembord
copied-app-link = Applink gekopieerd
copy-link = Link kopiëren
save-failed = Opslaan mislukt

## A download's progress

progress-mb = { NUMBER($done, minimumFractionDigits: 1, maximumFractionDigits: 1) }/{ NUMBER($total, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## Shown where an action was dropped before it finished

cancelled = Geannuleerd

## The placeholder in a search field

search = Zoeken

## Copying an id, in Advanced mode

copy-id-message = Bericht-ID kopiëren
    .done = Bericht-ID gekopieerd
copy-id-user = Gebruikers-ID kopiëren
    .done = Gebruikers-ID gekopieerd
copy-id-role = Rol-ID kopiëren
    .done = Rol-ID gekopieerd
copy-id-community = Community-ID kopiëren
    .done = Community-ID gekopieerd
copy-id-channel = Kanaal-ID kopiëren
    .done = Kanaal-ID gekopieerd

## Lengths of time, for choices like a timeout's

time-seconds = { $count ->
    [one] { $count } seconde
   *[other] { $count } seconden
}
time-minutes = { $count ->
    [one] { $count } minuut
   *[other] { $count } minuten
}
time-hours = { $count ->
    [one] { $count } uur
   *[other] { $count } uur
}
time-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dagen
}
time-weeks = { $count ->
    [one] { $count } week
   *[other] { $count } weken
}

## A countdown's short form

countdown-days = { $days }d { $hours }u
countdown-hours = { $hours }u { $minutes }m

## The Main Menu toggle on anything that can be pinned there

main-menu-pin = Vastzetten in hoofdmenu
main-menu-unpin = Losmaken

## Numbers

percent = { $value }%

## Joining names

either = { $first } of { $second }

## Stand-in names

community-unnamed = Community

## File types in the system's file picker

picker-filter-images = Afbeeldingen
picker-filter-image = Afbeelding
picker-filter-audio = Audiobestanden
picker-filter-program = Programma's
picker-filter-files = Bestanden
select-search = Zoeken
select-no-match = Geen resultaten
