### id: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = Longgar
    .desc = Baru bereaksi setelah dua kecocokan dalam satu pesan, dengan tingkat keyakinan lebih rendah.
policies-balanced = Seimbang
    .desc = Satu kecocokan sudah cukup, dengan tingkat keyakinan bawaan templat ini.
policies-strict = Ketat
    .desc = Satu kecocokan sudah cukup, dengan tingkat keyakinan lebih tinggi.
policies-sensitivity = Sensitivitas
policies-sensitivity-intro = Sensitivitas menentukan seberapa mudah sebuah syarat terpenuhi, dan seberapa yakin hasilnya.
policies-sensitivity-relaxed = Longgar: dua kecocokan dalam satu pesan, dengan tingkat keyakinan lebih rendah.
policies-sensitivity-balanced = Seimbang: satu kecocokan, dengan tingkat keyakinan bawaan templat.
policies-sensitivity-strict = Ketat: satu kecocokan, dengan tingkat keyakinan lebih tinggi.

## Why a policy can't be previewed yet

policies-not-ready = Aturan ini belum siap.
policies-no-rules = Tambahkan setidaknya satu syarat sebelum melihat pratinjau.
policies-no-domains = Salah satu syaratmu belum berisi domain.
policies-no-words = Salah satu syaratmu belum berisi kata.
policies-invalid = Aturan ini tidak valid.
policies-save-failed = Aturan tidak bisa disimpan

## The policy list

policies-builtin = Bawaan Vector
policies-builtin-running = Mengawasi gelombang raid · berjalan
policies-builtin-replaced = Digantikan oleh versimu sendiri di bawah.
policies-inspect = Lihat syaratnya
policies-active = { $count } syarat · aktif
policies-paused = { $count } syarat · dijeda
policies-not-running = Tidak berjalan: { $reason }
policies-not-running-invalid = Tidak berjalan: tidak valid

## Templates and the editor

policies-templates = Mulai dari templat
policies-catches = Contoh yang terjaring: { $example }
policies-after-another = hanya setelah syarat lain terpenuhi
policies-no-channels = Komunitas ini tidak punya kanal.
policies-loading-channels = Memuat kanal…
policies-words-placeholder = satu kata per baris
policies-spoiler-placeholder = Filter spoiler

## The preview

policies-preview-failed = Belum siap: { $reason }
policies-preview-head = Selama 7 hari terakhir, aturan ini akan menandai <b>{ $count }</b> anggota karena <b>{ $cited }</b> pesan.
policies-preview-nothing = Sudah dicoba pada { $count } pesan, dan tidak ada yang memenuhi syarat ini. Biasanya itu kabar baik, tetapi artinya pratinjau juga tidak bisa memastikan syaratnya bekerja. Coba kata yang kamu tahu pernah dipakai seseorang.
policies-shielded-name = { $name } ({ $count } pesan)
policies-shielded = { $count } anggota tepercaya juga memenuhi syarat ini dan hanya lolos karena statusnya: { $names }. Kalau syarat ini ditujukan untuk pelaku raid, obrolan biasa ikut terjaring.
policies-unchecked = Tidak diperiksa di sini: { $rules }
policies-suspected = { $score } · dicurigai
policies-provable = { $score } · terbukti
policies-checking = Memeriksa riwayat asli…
policies-preview = Coba pada riwayat asli
policies-enable = Aktifkan aturan ini
policies-preview-first = Lihat pratinjau dulu
