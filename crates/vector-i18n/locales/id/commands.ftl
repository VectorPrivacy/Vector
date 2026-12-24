### id: machine-drafted, awaiting review by native speakers.

### The / command picker, and the commands built into Vector.

## What each built-in command does. $colour is "colour" or "color", as the reader spells it,
## and $colours its plural; another language can use its own word instead.

# $colour is "colour" or "color".
command-text-arg = Pesan yang akan diwarnai
command-message-arg = Teks sebelum pesan
# $colours is "colours" or "colors".
command-rainbow = Kirim pesanmu dalam warna pelangi
# $colour is "colour" or "color".
command-gradient = Buat warna pesanmu bergradasi dari satu warna ke warna lain
# $colour is "colour" or "color".
command-gradient-from = Warna awal: nama atau #hex
# $colour is "colour" or "color".
command-gradient-to = Warna akhir: nama atau #hex
# $colour is "colour" or "color".
command-colour = Kirim pesanmu dalam satu warna
# $colour is "colour" or "color".
command-colour-arg = Warnanya: nama atau #hex
command-time = Waktu yang tampil sesuai zona waktu setiap orang
# The examples are typed in English, which is what Vector reads, so keep them as they are.
command-time-arg = Misalnya “friday 8pm” atau “in 2 hours”
# $face is a text face, like ¯\_(ツ)_/¯.
command-face = Tambahkan { $face } ke pesanmu
command-coinflip = Lempar koin: gambar atau angka
# Sent into the chat. ** makes the result bold.
command-coinflip-heads = 🪙 Lempar koin: **Gambar**
# Sent into the chat. ** makes the result bold.
command-coinflip-tails = 🪙 Lempar koin: **Angka**
command-translate = Terjemahkan pesanmu, lalu edit sebelum dikirim
command-translate-language = Nama bahasa atau kodenya, misalnya “ja” atau “German”
command-translate-text = Teks yang mau diterjemahkan
command-translate-unknown = /translate: Vector tidak bisa menerjemahkan ke “{ $language }”

## When a command's arguments don't fit. $name is the argument's name.

# $name is the argument.
command-arg-too-long = "{ $name }" terlalu panjang (maks. 1024 karakter)
# $name is the argument.
command-arg-whole-number = "{ $name }" harus berupa bilangan bulat
# $name is the argument.
command-arg-number = "{ $name }" harus berupa angka
# $name is the argument.
command-arg-bool = "{ $name }" harus berisi true atau false
# $name is the argument.
command-arg-user = "{ $name }" harus berupa pengguna (npub)
# $name is the argument and $choices lists what it can be.
command-arg-choice = "{ $name }" harus salah satu dari: { $choices }
# $name is the argument, and $colour is "colour" or "color".
command-arg-colour = "{ $name }" harus berupa nama warna atau #hex
# $name is the argument.
command-arg-missing = "{ $name }" wajib diisi
# $command is the command's name.
command-unclosed-quote = Tanda kutip belum ditutup di /{ $command }
# $command is the command's name and $error what's wrong.
command-error = /{ $command }: { $error }

## The picker

# $count is how many bots are loading.
command-loading-bots = Memuat { $count } bot…
command-finding-bots = Mencari bot…
command-recent = Terakhir dipakai
command-checking-updates = Memeriksa pembaruan
# The strip above the composer while a command's form is open. $command is the command with
# its slash ("/roll"), drawn in the accent colour; <bot> marks the bot, drawn with its picture.
command-using = Menggunakan <b>{ $command }</b> dengan <bot>{ $bot }</bot>
