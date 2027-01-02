### ms: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Senarai Peranan
    .keys = peranan senarai peranan susunan pangkat cipta kebenaran roles role list order rank create permissions
roles-section-everyone-permissions = Kebenaran
    .keys = semua orang peranan kebenaran larang tendang urus everyone role permissions ban kick manage
roles-section-role-display = Paparan
    .keys = peranan nama warna akses saluran skop role name colour color access channel scope
roles-section-role-permissions = Kebenaran
    .keys = peranan kebenaran larang tendang urus role permissions ban kick manage
roles-section-role-members = Ahli
    .keys = peranan ahli pemegang tugaskan beri role members holders assign give

## Permissions

roles-perm-manage-community = Urus Komuniti
    .desc = Tukar nama, ikon dan penerangan komuniti.
roles-perm-manage-channels = Urus Saluran
    .desc = Cipta, namakan semula dan padam saluran.
roles-perm-manage-roles = Urus Peranan
    .desc = Cipta dan edit peranan di bawah peranan mereka, dan berikannya kepada ahli.
roles-perm-create-invites = Cipta Jemputan
    .desc = Buat pautan jemputan dan jemput orang secara terus.
roles-perm-view-audit-log = Lihat Log Audit
    .desc = Lihat rekod tindakan moderasi dan pengurusan.
roles-perm-kick = Tendang Ahli
    .desc = Keluarkan ahli di bawah mereka. Ahli yang ditendang boleh menyertai semula.
roles-perm-ban = Larang Ahli
    .desc = Larang ahli di bawah mereka, menyenyapkan dan memutuskan sambungan mereka selama-lamanya.
roles-perm-manage-messages = Urus Mesej
    .desc = Sembunyikan mesej daripada ahli di bawah mereka.
roles-perm-pin = Semat Mesej
    .desc = Semat mesej ke saluran untuk dilihat semua orang.
roles-perm-manage-threads = Urus utas
    .desc = Kunci kiriman, sunting tajuk dan tag mana-mana kiriman.
roles-perm-timeout = Timeout Ahli
    .desc = Senyapkan ahli di bawah mereka untuk seketika.
roles-perm-manage-nicknames = Urus Nama Panggilan
    .desc = Tukar nama panggilan ahli di bawah mereka.
roles-perm-view-channels = Lihat Saluran
    .desc = Lihat saluran dan baca apa yang disiarkan di dalamnya.
roles-perm-view-channels-locks = Semasa dimatikan, saluran menjadi persendirian: hanya peranan dan ahli yang dibenarkan oleh saluran boleh membacanya.
roles-perm-send = Hantar Mesej
    .desc = Siarkan dalam saluran.
roles-perm-threads = Hantar dalam Utas
    .desc = Balas dalam utas.
roles-perm-attach = Lampirkan Fail
    .desc = Kongsi imej, video dan fail.
roles-perm-react = Tambah Reaksi
    .desc = Beri reaksi kepada mesej.
roles-perm-history = Baca Sejarah Mesej
    .desc = Baca apa yang disiarkan sebelum mereka dapat melihat saluran.
roles-perm-connect = Sambung
    .desc = Sertai panggilan.
roles-perm-speak = Bercakap
    .desc = Bercakap dalam panggilan.
roles-perm-video = Video
    .desc = Kongsi kamera atau skrin mereka dalam panggilan.
roles-perm-priority = Penutur Keutamaan
    .desc = Didengari mengatasi orang lain semasa mereka bercakap.
roles-perm-mute = Senyapkan Ahli
    .desc = Senyapkan ahli di bawah mereka dalam panggilan.
roles-perm-deafen = Matikan Pendengaran Ahli
    .desc = Matikan pendengaran ahli di bawah mereka dalam panggilan.
roles-perm-move = Alihkan Ahli
    .desc = Alihkan ahli di bawah mereka antara panggilan.
roles-perm-mention-everyone = Sebut @everyone
    .desc = Beritahu semua orang sekali gus, dan sebut mana-mana peranan.
roles-perm-change-nickname = Tukar Nama Panggilan
    .desc = Pilih nama yang digunakan dalam komuniti ini.

## Groups

roles-group-community = Komuniti
roles-group-moderation = Moderasi
roles-group-channels = Saluran
roles-group-voice = Suara
roles-group-chat = Sembang

## The role list

roles-title = Peranan
roles-loading = Memuatkan...
roles-private-channel = saluran persendirian
roles-owner = Pemilik
roles-none = Belum ada peranan. Cipta satu untuk mula memberi kebenaran kepada ahli.
roles-unnamed = Peranan tanpa nama
roles-held = { $count ->
   *[other] { $count } ahli
}
roles-held-everyone = semua ahli
roles-upgrade-title = Peranan baharu tersedia
roles-upgrade-text = @everyone, kebenaran saluran dan suara, dan peranan yang boleh anda padam. Setiap peranan dibawa bersama, dan saluran persendirian mengekalkan siapa yang boleh membacanya.
roles-upgrade = Tukar
roles-create = Cipta Peranan
roles-lede = Ahli mendapat kebenaran setiap peranan yang mereka pegang. Peranan hanya boleh mengurus peranan di bawahnya, jadi susunan penting: seret untuk menyusun.
roles-count = { $max ->
   *[other] { $count } daripada { $max } peranan
}

## One role's pages

roles-back = Semua Peranan
roles-everyone-lede = Apa yang dipegang setiap ahli sebelum sebarang peranan. Peranan boleh menambah kepadanya, tidak pernah mengurangkannya.
roles-custom-colour = Warna tersuai
roles-preview-unnamed = peranan baharu
roles-new = Peranan Baharu
roles-read-only = Peranan ini berada pada atau di atas peranan anda, jadi anda boleh melihatnya tetapi tidak mengubahnya.
roles-name = Nama Peranan
roles-colour = Warna Peranan
roles-display-separately = Tunjuk ahli secara berasingan
    .desc = Senaraikan ahlinya di bawah nama peranan dalam senarai ahli.
roles-mentionable = Benarkan sesiapa menyebut peranan ini
    .desc = Jika tidak, hanya ahli yang boleh menyebut @everyone memberitahunya.
roles-access = Akses
roles-access-every-channel = Setiap saluran
roles-access-only = #{ $channel } sahaja
roles-access-hint = Peranan yang diskop kepada saluran persendirian ialah senarai akses saluran itu: memegangnya membolehkan seseorang membaca di sana. Ini tidak boleh diubah selepas peranan wujud.
roles-access-scoped = #{ $channel } sahaja. Memegang peranan ini membolehkan seseorang membaca saluran itu.
roles-access-everywhere = Setiap saluran.
roles-permissions-lede = Anda hanya boleh menghidupkan kebenaran yang anda pegang sendiri.
roles-all-hold = Semua orang sudah memegang peranan ini.
roles-no-matches = Tiada padanan.
roles-cancel = Batal
roles-adding = Menambah...
roles-add = Tambah
roles-add-count = Tambah { $count }
roles-nobody = Belum ada sesiapa memegang peranan ini.
roles-remove = Buang daripada peranan
roles-members = Ahli
roles-add-members = Tambah Ahli
roles-delete = Padam Peranan

## Deleting a role

roles-new-name = peranan baharu
roles-this-role = peranan ini
roles-delete-title = Padam peranan
roles-delete-text = { $holders ->
    [0] Padam { $name }? Ini tidak boleh dibuat asal.
   *[other] Padam { $name }? { $holders } ahli yang memegangnya kehilangan kebenarannya. Ini tidak boleh dibuat asal.
}
roles-switch-title = Tukar ke peranan baharu
roles-switch-text = Menambah @everyone, kebenaran saluran dan pemadaman peranan. Setiap peranan dibawa bersama. Ahli pada Vector yang lebih lama mengekalkan peranan sebelum pertukaran dan tidak akan melihat perubahan kemudian sehingga mereka mengemas kini.
roles-switch = Tukar
roles-name-required = Peranan memerlukan nama
roles-change-failed = Peranan tidak dapat diubah
roles-holders-failed = Tidak dapat menukar siapa yang memegang peranan ini
