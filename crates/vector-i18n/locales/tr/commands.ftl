### tr: machine-drafted, awaiting review by native speakers.

command-text-arg = Renklendirilecek mesaj
command-message-arg = Öncesinde söylenecek söz
command-rainbow = Mesajını gökkuşağı renkleriyle gönder
command-gradient = Mesajını bir renkten diğerine geçişli gönder
command-gradient-from = Başlangıç rengi: bir ad veya #hex
command-gradient-to = Bitiş rengi: bir ad veya #hex
command-colour = Mesajını tek renkle gönder
command-colour-arg = Rengi: bir ad veya #hex
command-time = Herkesin kendi saat diliminde gördüğü bir zaman
command-time-arg = “friday 8pm” veya “in 2 hours” gibi
command-face = Mesajına { $face } ekle
command-coinflip = Yazı tura at
command-coinflip-heads = 🪙 Yazı tura: **Yazı**
command-coinflip-tails = 🪙 Yazı tura: **Tura**

command-arg-too-long = "{ $name }" çok uzun (en fazla 1024 karakter)
command-arg-whole-number = "{ $name }" tam sayı olmalı
command-arg-number = "{ $name }" bir sayı olmalı
command-arg-bool = "{ $name }" true veya false olmalı
command-arg-user = "{ $name }" bir kullanıcı (npub) olmalı
command-arg-choice = "{ $name }" şunlardan biri olmalı: { $choices }
command-arg-colour = "{ $name }" bir renk adı veya #hex olmalı
command-arg-missing = Gerekli "{ $name }" değeri eksik
command-unclosed-quote = /{ $command } içinde kapatılmamış tırnak
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } bot yükleniyor…
   *[other] { $count } bot yükleniyor…
}
command-finding-bots = Botlar aranıyor…
command-recent = Son Kullanılanlar
command-checking-updates = Güncellemeler Denetleniyor
command-using = <bot>{ $bot }</bot> ile <b>{ $command }</b> kullanılıyor
