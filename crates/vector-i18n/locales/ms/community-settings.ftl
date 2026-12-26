### ms: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Gambaran Keseluruhan
community-settings-page-relays = Geganti
community-settings-page-roles = Peranan
community-settings-page-bans = Larangan
community-settings-page-audit = Log Audit

## Sections

community-settings-section-identity = Ikon & Nama
    .keys = ikon avatar logo gambar imej nama tajuk namakan semula icon picture image name rename
community-settings-section-banner = Sepanduk
    .keys = sepanduk penutup pengepala seni latar gambar imej banner cover header background
community-settings-section-description = Penerangan
    .keys = penerangan perihal bio ringkasan description about summary
community-settings-section-system-messages = Mesej Sistem
    .keys = mesej sistem sertai keluar menyertai keluar selamat datang saluran system messages join leave welcome channel
community-settings-section-landing-channel = Saluran Permulaan
    .keys = saluran permulaan pertama mula ahli baharu peraturan selamat datang sahkan captcha landing channel rules welcome verify onboarding
community-settings-section-relay-list = Geganti Pengehosan
    .keys = geganti pelayan pengehosan rangkaian nostr relays servers hosting network
community-settings-section-voice-relays = Geganti Suara
    .keys = geganti suara iroh panggilan audio voice relays calls
community-settings-section-ban-list = Ahli Dilarang
    .keys = larangan dilarang batal larangan disekat dikeluarkan bans banned unban blocked removed
community-settings-section-audit-list = Log Audit
    .keys = log audit sejarah perubahan tindakan siapa bila rekod audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = Itu bukan alamat geganti.
community-settings-relay-scheme = Gunakan wss://, atau ws:// untuk alamat .onion atau .i2p.
community-settings-relay-listed = Geganti itu sudah disenaraikan.
community-settings-voice-relay-scheme = Geganti suara ialah alamat https://.
community-settings-voice-relays-max = { $count ->
   *[other] Paling banyak { $count } geganti suara.
}

## Overview

community-settings-new = Baharu
community-settings-add-banner = Tambah sepanduk
community-settings-no-banner = Tiada sepanduk
community-settings-change-icon = Tukar ikon
community-settings-change-banner = Tukar sepanduk
community-settings-remove = Buang
community-settings-remove-banner = Buang Sepanduk
community-settings-name = Nama Komuniti
community-settings-icon-hint = Ikon dipaparkan pada rel dan di sebelah setiap jemputan. Imej segi empat sama dipotong dengan paling baik.
community-settings-description-hint = Perihal komuniti ini
community-settings-system-messages = Mesej sertai dan keluar
community-settings-system-messages-hint = Dalam saluran persendirian, hanya ahli yang boleh membacanya melihat mesej ini.
community-settings-landing = Tempat ahli baharu bermula
community-settings-landing-hint = Ia dibuka dahulu selepas menyertai, sehingga mereka memilih saluran lain.
community-settings-landing-first = Saluran pertama yang boleh mereka baca
community-settings-system-messages-off = Mati

## Relays

community-settings-auth-tip = Maksud AUTH
community-settings-add = Tambah
community-settings-no-relays = Tiada geganti direkodkan untuk komuniti ini.
community-settings-iroh-relays = Menggunakan geganti awam iroh, dikendalikan oleh n0.
community-settings-learn-more = Ketahui lebih lanjut
community-settings-relays-lede = Setiap mesej, saluran dan senarai ahli dalam komuniti ini berada pada geganti ini, disulitkan hujung ke hujung.
community-settings-relays-hint = Geganti baharu disemak dan diberi seluruh sejarah komuniti ini sebelum sesiapa berpindah kepadanya, dan geganti lama memberitahu ahli ke mana semua orang pergi.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Saluran suara bersambung melalui geganti ini, disulitkan hujung ke hujung. Setiap geganti melihat dari mana pemanggil menyambung.

## Bans

community-settings-no-matches = Tiada padanan.
community-settings-no-bans = Tiada sesiapa dilarang daripada komuniti ini.
community-settings-select-all = Pilih semua ({ $count })
community-settings-deselect-all = Nyahpilih semua ({ $count })
community-settings-select-matches = Pilih padanan ({ $count })
community-settings-deselect-matches = Nyahpilih padanan ({ $count })
community-settings-bans-lede = Ahli yang dilarang disenyapkan di mana-mana dalam komuniti ini dan tidak boleh menyertai semula sehingga larangannya dibatalkan.
community-settings-bans-count = { $count } daripada { $max }
community-settings-unban-all = Batal Larangan Semua
community-settings-unban = Batal Larangan { $count }
community-settings-unbanning = Membatalkan larangan { $count }...
community-settings-selected = { $count ->
   *[other] { $count } ahli dipilih
}
community-settings-clear = Kosongkan

## Audit Log

community-settings-audit-reading = Membaca sejarah komuniti ini…
community-settings-audit-empty = Belum ada apa-apa yang berlaku di sini.
community-settings-show-more = Tunjuk lagi
community-settings-audit-compacted = Sebahagian sejarah sebelum putaran kunci yang tidak dialami peranti ini tidak dapat dibaca semula.
community-settings-sync-report = Laporan Segerak
community-settings-refresh = Muat Semula
community-settings-audit-lede = Setiap perubahan pada komuniti ini, ditandatangani oleh sesiapa yang membuatnya.

## The save bar

community-settings-saving-progress = Menyimpan { $percent }%
community-settings-saving = Menyimpan...
community-settings-save-before-closing = Simpan atau tetapkan semula perubahan anda sebelum menutup
community-settings-unsaved = Anda mempunyai perubahan yang belum disimpan
community-settings-reset = Tetap Semula
community-settings-save = Simpan Perubahan

community-settings-unnamed = Komuniti

## Sync Report

community-settings-report-reading = Membaca satah kawalan…
community-settings-report-flagged = Patut diperiksa
community-settings-report-full = Laporan penuh
community-settings-report-lede = Cara peranti ini membaca komuniti. Versi dan ID pendek sahaja, selamat untuk dikongsi.
community-settings-report-close = Tutup
community-settings-report-copy = Salin Laporan

## Leaving or deleting a community

community-settings-not-deleted = Tidak Dipadam
community-settings-not-deleted-text = Nama tidak sepadan, jadi tiada apa-apa yang diubah.
community-settings-delete-failed = Gagal Memadam
community-settings-leave-failed = Gagal Keluar

## Relays

community-settings-auth-title = Geganti ini menggunakan AUTH
community-settings-auth-text = Geganti AUTH meminta setiap apl log masuk dengan kunci Nostr masing-masing. Vector log masuk sebagai anda, jadi geganti boleh mengaitkan npub anda dengan komuniti ini setiap kali anda menyambung. Tanpa AUTH, geganti hanya melihat komuniti ini melalui kunci tanpa nama Concord.

    Untuk sambungan lebih pantas dan lebih privasi, gunakan geganti tanpa AUTH.
community-settings-relays-max = Paling banyak { $max } geganti.
community-settings-relays-checking = Menyemak geganti baharu
community-settings-relay-refused = Geganti ini tidak boleh menghoskan komuniti
community-settings-relay-cant-hold = { $relay } tidak boleh menampung komuniti ini.
community-settings-move-title = Sebelum komuniti ini berpindah
community-settings-move-text = { $cautions }<br><br>Pindah juga?
community-settings-move-anyway = Pindah Juga
community-settings-moving = Berpindah ke geganti baharu
community-settings-moved = Semua orang akan mengikuti komuniti ke geganti barunya
community-settings-moved-gaps = Dipindahkan, dengan beberapa kekosongan
community-settings-unban-failed = Pembatalan larangan gagal
community-settings-report-copied = Laporan Segerak Disalin
community-settings-report-unread = Laporan tidak dapat dibaca.
community-settings-audit-unread = Log audit tidak dapat dibaca.

## Cautions

community-settings-caution-throttled = { $relays } memperlahankan sedikit lonjakan peristiwa ujian. Komuniti pada geganti yang dihadkan kadar boleh kehilangan siaran dan tidak segerak apabila sibuk.
community-settings-caution-tor = { $count ->
   *[other] { $relays } hanya boleh dicapai melalui Tor. Ahli yang menggunakan Vector melalui Standard atau I2P tidak akan dapat mencapainya.
}
community-settings-caution-tor-last = { $count ->
   *[other] { $relays } hanya boleh dicapai melalui Tor. Ahli yang menggunakan Vector melalui Standard atau I2P tidak akan dapat mencapainya, dan tanpa geganti lain yang tinggal mereka akan kehilangan komuniti ini.
}
community-settings-caution-i2p = { $count ->
   *[other] { $relays } hanya boleh dicapai melalui I2P. Ahli yang menggunakan Vector melalui Standard atau Tor tidak akan dapat mencapainya.
}
community-settings-caution-i2p-last = { $count ->
   *[other] { $relays } hanya boleh dicapai melalui I2P. Ahli yang menggunakan Vector melalui Standard atau Tor tidak akan dapat mencapainya, dan tanpa geganti lain yang tinggal mereka akan kehilangan komuniti ini.
}

## Changing a community's icon or banner

community-art-upload-stopped = Muat naik dihentikan
community-art-icon-failed = Tidak Dapat Mengemas Kini Ikon
community-art-pick-icon = Pilih Ikon Komuniti
community-art-pick-image = Pilih Imej
community-art-unreadable = Imej itu tidak dapat dibaca
