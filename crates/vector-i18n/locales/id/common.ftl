### id: machine-drafted, awaiting review by native speakers.

### Words and rows shared by many screens.

## Popup buttons

dialog-okay = Oke
dialog-confirm = Konfirmasi
dialog-cancel = Batal
dialog-close = Tutup
dialog-open = Buka
dialog-rename = Ganti Nama
dialog-save = Simpan

## The window's title bar

window-minimize = Kecilkan
window-restore = Pulihkan
window-maximize = Perbesar
window-close = Tutup
# Opens the online docs.
help = Bantuan

## Vector Web: a hidden button, first on the page, that a screen reader finds. The browser
## can't say whether one runs, so Vector draws for it only once asked.

a11y-web-enable = Aktifkan dukungan pembaca layar

## Shown where an action's answer never came back, because the app's background half stopped

backend-stopped = Backend berhenti

## Toasts once something is on the clipboard

copied = Disalin
copied-link = Tautan Disalin
copied-clipboard = Disalin ke Papan Klip
copied-app-link = Tautan Aplikasi Disalin
copy-link = Salin Tautan
# The answer when a save never came back.
save-failed = Gagal menyimpan

## A download's progress

# $done and $total are megabytes.
progress-mb = { NUMBER($done, minimumFractionDigits: 1, maximumFractionDigits: 1) }/{ NUMBER($total, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## Shown where an action was dropped before it finished

cancelled = Dibatalkan

## The placeholder in a search field

search = Cari

## Copying an id, in Advanced mode: the menu row, and .done is the toast once it's copied

copy-id-message = Salin ID Pesan
    .done = ID Pesan Disalin
copy-id-user = Salin ID Pengguna
    .done = ID Pengguna Disalin
copy-id-role = Salin ID Peran
    .done = ID Peran Disalin
copy-id-community = Salin ID Komunitas
    .done = ID Komunitas Disalin
copy-id-channel = Salin ID Kanal
    .done = ID Kanal Disalin

## Lengths of time, for choices like a timeout's

# $count is how many seconds.
time-seconds = { $count ->
   *[other] { $count } detik
}
# $count is how many minutes.
time-minutes = { $count ->
   *[other] { $count } menit
}
# $count is how many hours.
time-hours = { $count ->
   *[other] { $count } jam
}
# $count is how many days.
time-days = { $count ->
   *[other] { $count } hari
}
# $count is how many weeks.
time-weeks = { $count ->
   *[other] { $count } minggu
}

## A countdown's short form, over a minute; under one it's a clock like 3:05

# $days and $hours are whole numbers, like "2d 5h".
countdown-days = { $days }h { $hours }j
# $hours and $minutes are whole numbers, like "3h 20m".
countdown-hours = { $hours }j { $minutes }m

## The Main Menu toggle on anything that can be pinned there

main-menu-pin = Sematkan ke Menu Utama
main-menu-unpin = Lepas Sematan

## Numbers

# A percentage, such as a volume or a share of lost audio. $value is the number.
percent = { $value }%

## Joining names

# Two choices, either of which will do. $first and $second are names, such as Tor and I2P.
either = { $first } atau { $second }

## Stand-in names

# A community whose name hasn't arrived.
community-unnamed = Komunitas

## File types in the system's file picker

picker-filter-images = Gambar
picker-filter-image = Gambar
picker-filter-audio = File Audio
picker-filter-files = File
