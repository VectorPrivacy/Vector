### tr: machine-drafted, awaiting review by native speakers.

## A pack's menu in the emoji picker

packs-share = Paketi paylaş
packs-edit = Paketi düzenle
packs-remove = Paketi kaldır

## An emoji's menu while making a pack

packs-emoji-rename = Emojiyi yeniden adlandır
packs-emoji-delete = Emojiyi sil

## Adding and removing packs

packs-remove-failed = Paket kaldırılamadı
packs-add-failed = Paket eklenemedi
packs-equipped = Paket kullanımda
packs-full-title = Paket yerlerin dolu!
packs-full-text = Aynı anda en fazla { $max } paket kullanabilirsin. Yenisini eklemek için birini kaldır.
packs-full-hint = Önce bir paketi kaldır.

## Making or editing a pack

packs-name-placeholder = Paket adı
packs-save = Paketi kaydet
packs-upload = Emoji yükle
packs-upload-drop = veya dosya, klasör ya da zip sürükle
packs-upload-many = birkaç tane veya bir zip seç
packs-upload-full = En fazla { $max } emoji ekleyebilirsin
packs-icon-gone = Bu paket simgesi artık kullanılamıyor (silinmiş olabilir).
packs-emoji-gone = Bu emoji artık kullanılamıyor (silinmiş olabilir).
packs-got-it = Anladım
packs-try-again = Tekrar dene
packs-error-title = Tekrar dene.
packs-skip = Atla
packs-discard = At
packs-delete = Sil

## Naming an emoji

packs-name-title = Bu emojiyi adlandır
packs-shortcode-rules = Yalnızca harf, rakam ve alt çizgi.
packs-name-progress = { $done } / { $total }
packs-shortcode-used = :{ $shortcode }: bu pakette zaten kullanılıyor.
packs-shortcode-taken = Tüh! Bu ad alınmış!
packs-shortcode-taken-text = :{ $shortcode }: adını bu paketteki başka bir emoji kullanıyor. Farklı bir ad seç.
packs-shortcode-taken-title = Bu kısa kod zaten var.

## Adding images

packs-crop-failed = Tüh! Kırpılamadı!
packs-too-big = Tüh! Dosya çok büyük!
packs-too-big-text = Bu görsel 256 KB'ın altına inmedi. Daha küçük veya daha sade bir görsel dene.
packs-crop-too-big = Tüh! Kırpınca büyüdü!
packs-crop-too-big-text = Bu görsel kare olarak kırpılınca 256 KB sınırını aştı. Zaten kare olan bir görsel dene veya eklemeden önce biraz küçült.
packs-crop-too-big-title = Kırpma, boyut sınırını aştırdı.
packs-bad-format = Tüh! Bu biçim desteklenmiyor!
packs-bad-format-text = PNG, JPG, GIF veya WebP kullan.
packs-unreadable = Tüh! Okunamadı!
packs-unreadable-text = { $count ->
    [one] Bu görsel içe aktarılamadı. PNG, JPG, GIF veya WebP dene.
   *[other] { $count } görsel içe aktarılamadı. PNG, JPG, GIF veya WebP dene.
}
packs-unreadable-title = Bu görsel desteklenmiyor.

## An emoji that can't be used any more

packs-emoji-large = Tüh! Emoji çok büyük!
packs-emoji-large-text = Bu emoji 1 MB sınırını aştığı için kullanılamıyor. Bunu sil, 1 MB'ın altına indirip yeniden yükle.
packs-emoji-large-title = Sıkıştır ve yeniden yükle.
packs-emoji-unavailable = Tüh! Emoji kayıp!
packs-emoji-unavailable-text = Bu emoji bulunduğu sunucudan silinmiş. Düzeltmek için bu emojiyi sil ve yeniden yükle.
packs-emoji-unavailable-title = Sil ve yeniden yükle.

## Saving

packs-need-emoji = Tüh! Önce bir emoji ekle!
packs-need-emoji-text = Bir pakette en az bir emoji olmalı. Kaydetmek için bir tane ekle veya vazgeçtiysen taslağı sil.
packs-need-name = Tüh! Önce paketine ad ver!
packs-need-name-text = Kaydetmek için bir ad ver veya vazgeçtiysen taslağı sil.
packs-need-shortcodes = Tüh! Emojilerinin adı yok!
packs-need-shortcodes-text = Her emojiye bir ad ver, sonra kaydet.
packs-save-failed = Paket kaydedilemedi
packs-save-failed-text = Emojilerin güvende, hiçbir şey kaybolmadı. Bir yükleme yarım kaldı (genellikle geçici bir ağ sorunudur). Tekrar denemek için “Bitti” düğmesine dokun.
packs-save-failed-title = Yaptıkların güvende.

## Discarding or deleting a pack

packs-discard-title = Bu paket atılsın mı?
packs-discard-text = Bu paket hiç kaydedilmedi. Eklediğin emojiler kaybolacak.
packs-delete-title = Bu paket silinsin mi?
packs-delete-text = Emoji dosyaları medya sunucularından, paket de Nostr'dan kalıcı olarak silinir. Bu geri alınamaz.
packs-deleting = Paket siliniyor
packs-deleting-files = { $count ->
    [one] { $count } dosya medya sunucularından siliniyor…
   *[other] { $count } dosya medya sunucularından siliniyor…
}
packs-deleting-nostr = Nostr'dan siliniyor…
packs-deleting-emoji = Emojiler medya sunucularından siliniyor ({ $done } / { $total })…
packs-deleting-icon = Paket simgesi siliniyor ({ $done } / { $total })…
packs-deleting-orphans = { $count ->
    [one] Sahipsiz { $count } dosya temizleniyor…
   *[other] Sahipsiz { $count } dosya temizleniyor…
}
packs-deleting-pack = Paket Nostr'dan siliniyor…

## A pack's card and details

packs-loading = Paket yükleniyor…
packs-unavailable = Paket kullanılamıyor
packs-fetch-failed = Alınamadı
packs-untitled = Adsız
packs-empty = Boş paket
packs-removing = Kaldırılıyor…
packs-adding = Ekleniyor…
packs-card-remove = Kaldır
packs-add-pack = Paketi ekle
packs-copy-share-link = Paylaşım bağlantısını kopyala
packs-details-count = { $count ->
    [one] <b>{ $count }</b> emoji
   *[other] <b>{ $count }</b> emoji
}
packs-emoji-count = { $count ->
    [one] { $count } emoji
   *[other] { $count } emoji
}

## Why an emoji or pack couldn't be uploaded

packs-image-unreadable = Görsel okunamadı (desteklenmeyen veya bozuk dosya)
packs-file-too-large = Dosya { $size } KB, üst sınır { $max } KB.
packs-file-empty = Dosya boş.
packs-no-media-servers = Ayarlı Blossom sunucusu yok.
packs-needs-emoji = Bir pakette en az bir emoji olmalı.
packs-import-title = Emoji içe aktar
packs-import-reading = Görsellerin okunuyor…
packs-import-count = { $count } seçildi, { $room } boş yer var
packs-import-fill = Kareyi doldur
packs-import-keep = Olduğu gibi bırak
packs-import-upload = { $count ->
    [one] { $count } emojiyi yükle
   *[other] { $count } emojiyi yükle
}
packs-import-over = { $over ->
    [one] Bu pakete { $over } emoji fazla geliyor.
   *[other] Bu pakete { $over } emoji fazla geliyor.
}
packs-import-trim = Fazlaları çıkar
packs-import-skipped = { $count ->
    [one] Görsel olmayan { $count } dosya atlandı.
   *[other] Görsel olmayan { $count } dosya atlandı.
}
packs-import-cut = Yalnızca ilk { $max } görsel alındı.
packs-import-bad-zip = Bir zip açılamadı veya çok büyük.
packs-import-empty = Burada hiç görsel bulunamadı.
packs-import-hint = Yeniden adlandırmak veya kırpmak için bir emoji seç.
packs-import-crop = Kırp
packs-import-uncrop = Kırpmayı geri al
packs-import-remove = Kaldır
packs-import-renamed = Bu ad alınmıştı, sonuna bir sayı eklendi.
packs-import-wide = Bu görsel çok geniş veya uzun, küçük görünebilir.
packs-import-duplicate = İki emojinin adı aynı olamaz.
packs-import-unreadable = Bu görsel okunamadı.
packs-import-too-large = Bu görsel alınamayacak kadar büyük.
packs-import-too-long = Bu animasyonda çok fazla kare var.
packs-import-too-big = Küçültülünce de 256 KB'ı aşıyor. Kırpmayı dene.
packs-import-left-out = { $count ->
    [one] { $count } görsel kullanılamıyor, dışarıda bırakılacak.
   *[other] { $count } görsel kullanılamıyor, dışarıda bırakılacak.
}
packs-retry = { $count ->
    [one] { $count } yüklemeyi tekrar dene
   *[other] { $count } yüklemeyi tekrar dene
}
packs-upload-partial = { $total } emojiden { $failed } tanesi yüklenemedi. Kalanlar burada kayıtlı: Paketi tamamlamak için tekrar dene.
