### ms: machine-drafted, awaiting review by native speakers.

policies-relaxed = Santai
    .desc = Dua padanan dalam satu mesej sebelum ia bertindak, dengan keyakinan lebih rendah.
policies-balanced = Seimbang
    .desc = Satu padanan sudah mencukupi, pada keyakinan templat itu sendiri.
policies-strict = Ketat
    .desc = Satu padanan sudah mencukupi, dengan keyakinan lebih tinggi.
policies-sensitivity = Kepekaan
policies-sensitivity-intro = Kepekaan menetapkan berapa banyak yang diperlukan untuk mencetuskan peraturan, dan seberapa yakin hasilnya.
policies-sensitivity-relaxed = Santai: dua padanan dalam satu mesej, dengan keyakinan lebih rendah.
policies-sensitivity-balanced = Seimbang: satu padanan, pada keyakinan templat itu sendiri.
policies-sensitivity-strict = Ketat: satu padanan, dengan keyakinan lebih tinggi.

## Why a policy can't be previewed yet

policies-not-ready = Dasar ini belum sedia.
policies-no-rules = Tambah sekurang-kurangnya satu peraturan sebelum pratonton.
policies-no-domains = Salah satu peraturan anda tidak mempunyai domain.
policies-no-words = Salah satu peraturan anda tidak mempunyai perkataan.
policies-invalid = Dasar ini tidak sah.
policies-save-failed = Tidak dapat menyimpan dasar

## The policy list

policies-builtin = Lalai Vector
policies-builtin-running = Memerhati gelombang serbuan · berjalan
policies-builtin-replaced = Digantikan oleh versi anda sendiri di bawah.
policies-inspect = Lihat peraturan
policies-active = { $count ->
   *[other] { $count } peraturan · aktif
}
policies-paused = { $count ->
   *[other] { $count } peraturan · dijeda
}
policies-not-running = Tidak berjalan: { $reason }
policies-not-running-invalid = Tidak berjalan: tidak sah

## Templates and the editor

policies-templates = Mula daripada templat
policies-catches = Menangkap: { $example }
policies-after-another = hanya selepas peraturan lain tercetus
policies-no-channels = Komuniti ini tiada saluran.
policies-loading-channels = Memuatkan saluran…
policies-words-placeholder = satu perkataan setiap baris
policies-spoiler-placeholder = Penapis spoiler

## The preview

policies-preview-failed = Belum sedia: { $reason }
policies-preview-head = Sepanjang 7 hari lalu ini akan menandakan { $count ->
   *[other] <b>{ $count }</b> ahli
} dan memetik { $cited ->
   *[other] <b>{ $cited }</b> mesej
}.
policies-preview-nothing = { $count ->
   *[other] Disemak terhadap { $count } mesej, dan tiada apa-apa mencetuskan peraturan ini. Biasanya berita baik, walaupun ia juga bermakna pratonton tidak dapat memberitahu anda sama ada peraturan itu berfungsi. Cuba perkataan yang anda tahu pernah digunakan seseorang.
}
policies-shielded-name = { $count ->
   *[other] { $name } ({ $count } mesej)
}
policies-shielded = { $count ->
   *[other] { $count } ahli dipercayai turut sepadan dengan peraturan ini dan terlepas hanya kerana kedudukan mereka: { $names }. Jika peraturan ini ditujukan kepada penyerbu, ia menangkap perbualan biasa.
}
policies-unchecked = Tidak disemak di sini: { $rules }
policies-suspected = { $score } · disyaki
policies-provable = { $score } · boleh dibuktikan
policies-checking = Menyemak sejarah sebenar…
policies-preview = Pratonton pada sejarah sebenar
policies-enable = Dayakan dasar ini
policies-preview-first = Pratonton sebelum Mendayakan
