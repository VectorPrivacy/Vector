### tr: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = Bu bağlantıyı etiketle
invite-label-text = İsteğe bağlı. Etiket koyarsan insanların hangi bağlantıyla katıldığını görürsün (ör. “Reddit”, “Twitter”). İstemiyorsan boş bırak.
invite-label-create = Bağlantı oluştur
invite-label-placeholder = Etiket (isteğe bağlı)

## Progress

invite-creating = Bağlantı oluşturuluyor...
invite-revoking = İptal ediliyor…
invite-privatizing = Topluluk özel yapılıyor
invite-privatized = Topluluk artık özel
invite-privatize-failed = Özel yapılamadı

## Making a community public or private through its links

invite-public-title = Topluluk herkese açık yapılsın mı?
invite-public-text = Davet bağlantısı oluşturursan bu topluluk <b>herkese açık</b> olur: Bağlantıyı bilen herkes katılabilir. Tüm bağlantıları iptal ederek sonradan yeniden özel yapabilirsin.
invite-public-confirm = Herkese açık yap
invite-private-title = Topluluk özel yapılsın mı?
invite-private-text = Son davet bağlantısını iptal edersen bu topluluk yeniden <b>özel</b> olur. Bu birkaç saniye sürebilir.
invite-private-confirm = Özel yap

## Inviting people directly

invite-sending = { $count ->
    [one] { $count } kişi davet ediliyor…
   *[other] { $count } kişi davet ediliyor…
}
invite-sent = { $count ->
    [one] { $count } kişi davet edildi!
   *[other] { $count } kişi davet edildi!
}
invite-partial = { $ok } kişi davet edildi, { $failed } kişi davet edilemedi.

## A community link's visibility tag

invite-public = Herkese açık
invite-private = Özel

## The invite screen

invite-public-tip = Bağlantısı olan herkes katılabilir
invite-private-tip = Yalnızca davetle, herkese açık bağlantı yok
invite-view-others = { $count ->
    [one] Diğer { $count } daveti gör
   *[other] Diğer { $count } daveti gör
}
invite-member-links = { $count ->
    [one] { $name }: { $count } etkin davet bağlantısı
   *[other] { $name }: { $count } etkin davet bağlantısı
}
invite-none-yet = Henüz etkin bağlantı yok. Davet etmeye başlamak için bir tane oluştur.
invite-none-own = Henüz kendi bağlantın yok. Davet etmeye başlamak için bir tane oluştur.
invite-links-title = Davet bağlantıları
invite-links-text = Bağlantısı olan herkes katılabilir. Topluluğu yeniden özel yapmak için tüm bağlantıları iptal et.
invite-link-unlabelled = Davet · { $tail }
invite-link-joins = { $count ->
    [one] { $count } üye bu bağlantıyla katıldı
   *[other] { $count } üye bu bağlantıyla katıldı
}
invite-copy-link = Bağlantıyı kopyala
invite-revoke-link = Bağlantıyı iptal et
invite-creating-short = Oluşturuluyor…
invite-create-link = Davet bağlantısı oluştur
invite-title = Davet: { $name }
invite-lead = Topluluğuna yeni insanlar kat.
invite-direct-title = Doğrudan davetler
invite-direct-text = Davet etmek için kişi seç veya yeni birini eklemek için npub'ını yapıştır.
invite-send = Davet et ({ $count })
invite-done = Bitti
