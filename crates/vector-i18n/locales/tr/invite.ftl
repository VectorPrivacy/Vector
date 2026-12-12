### tr: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = Bu bağlantıyı etiketle
invite-label-text = İsteğe bağlı. Etiket, insanların hangi bağlantıyla katıldığını görmeni sağlar (ör. "Reddit", "Twitter"). Atlamak için boş bırak.
invite-label-create = Bağlantı oluştur
invite-label-placeholder = Etiket (isteğe bağlı)

## Progress

invite-creating = Bağlantı oluşturuluyor...
invite-revoking = Geri alınıyor…
invite-privatizing = Topluluk özel yapılıyor
invite-privatized = Topluluk artık özel
invite-privatize-failed = Özel yapılamadı

## Making a community public or private through its links

invite-public-title = Topluluk herkese açık yapılsın mı?
invite-public-text = Davet bağlantısı oluşturmak bu topluluğu <b>herkese açık</b> yapar: bağlantıya sahip herkes katılabilir. Tüm bağlantıları geri alarak sonra yeniden özel yapabilirsin.
invite-public-confirm = Herkese açık yap
invite-private-title = Topluluk özel yapılsın mı?
invite-private-text = Son davet bağlantısını geri almak bu topluluğu yeniden <b>özel</b> yapar. Bu birkaç saniye sürebilir.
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
invite-partial = { $ok } davet edildi, { $failed } başarısız.

## A community link's visibility tag

invite-public = Herkese Açık
invite-private = Özel

## The invite screen

invite-public-tip = Bağlantıya sahip herkes katılabilir
invite-private-tip = Yalnızca davetle — herkese açık bağlantı yok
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
invite-links-title = Davet Bağlantıları
invite-links-text = Bağlantıya sahip herkes katılabilir. Yeniden özel olmak için tüm bağlantıları geri al.
invite-link-unlabelled = Davet · { $tail }
invite-link-joins = { $count ->
    [one] { $count } üye bu bağlantıyla katıldı
   *[other] { $count } üye bu bağlantıyla katıldı
}
invite-copy-link = Bağlantıyı kopyala
invite-revoke-link = Bağlantıyı geri al
invite-creating-short = Oluşturuluyor…
invite-create-link = Davet bağlantısı oluştur
invite-title = Davet: { $name }
invite-lead = İnsanları topluluğuna getir.
invite-direct-title = Doğrudan Davetler
invite-direct-text = Davet edilecek kişileri seç veya yeni birini eklemek için bir npub yapıştır.
invite-send = Davet et ({ $count })
invite-done = Bitti
