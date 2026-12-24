### tr: machine-drafted, awaiting review by native speakers.

command-text-arg = Renklendirilecek mesaj
command-message-arg = Öncesine yazılacaklar
command-rainbow = Mesajını gökkuşağı renkleriyle gönder
command-gradient = Mesajını bir renkten diğerine geçişle gönder
command-gradient-from = Başlangıç rengi: renk adı veya #hex
command-gradient-to = Bitiş rengi: renk adı veya #hex
command-colour = Mesajını tek renkle gönder
command-colour-arg = Mesajın rengi: renk adı veya #hex
command-time = Herkesin kendi saat diliminde gördüğü bir saat
command-time-arg = Örneğin “friday 8pm” veya “in 2 hours”
command-face = Mesajına { $face } ekle
command-coinflip = Yazı tura at
command-coinflip-heads = 🪙 Yazı tura: **Yazı**
command-coinflip-tails = 🪙 Yazı tura: **Tura**
command-translate = Mesajını çevir, göndermeden önce düzenle
command-translate-language = Dilin adı veya kodu, örneğin “ja” veya “Almanca”
command-translate-text = Çevrilecek metin
command-translate-unknown = /translate: “{ $language }”, Vector'ın çevirebildiği bir dil değil

command-arg-too-long = “{ $name }” çok uzun (en fazla 1024 karakter)
command-arg-whole-number = “{ $name }” bir tam sayı olmalı
command-arg-number = “{ $name }” bir sayı olmalı
command-arg-bool = “{ $name }” true veya false olmalı
command-arg-user = “{ $name }” bir kullanıcı olmalı (npub)
command-arg-choice = “{ $name }” şunlardan biri olmalı: { $choices }
command-arg-colour = “{ $name }” bir renk adı veya #hex olmalı
command-arg-missing = “{ $name }” eksik
command-unclosed-quote = /{ $command } komutunda tırnak kapatılmamış
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } bot yükleniyor…
   *[other] { $count } bot yükleniyor…
}
command-finding-bots = Botlar aranıyor…
command-recent = Son kullanılanlar
command-checking-updates = Güncellemeler denetleniyor
command-using = Kullanılan komut: <b>{ $command }</b> · <bot>{ $bot }</bot>
