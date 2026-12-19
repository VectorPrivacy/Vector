### tr: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Genel Bakış
community-settings-page-relays = Röleler
community-settings-page-roles = Roller
community-settings-page-bans = Yasaklar
community-settings-page-audit = Denetim Günlüğü

## Sections

community-settings-section-identity = Simge ve Ad
    .keys = simge avatar logo resim görsel ad isim başlık yeniden adlandır icon name rename
community-settings-section-banner = Banner
    .keys = banner kapak üst başlık görsel arka plan resim cover header background
community-settings-section-description = Açıklama
    .keys = açıklama hakkında biyografi özet description about bio
community-settings-section-system-messages = Sistem Mesajları
    .keys = sistem mesajları katıl ayrıl katıldı ayrıldı karşılama hoş geldin kanal system messages join leave welcome
community-settings-section-landing-channel = Karşılama Kanalı
    .keys = karşılama kanalı ilk başlangıç yeni üyeler kurallar doğrula captcha onboarding landing channel
community-settings-section-relay-list = Barındıran Röleler
    .keys = röleler sunucular barındırma ağ nostr relays servers hosting
community-settings-section-voice-relays = Ses Röleleri
    .keys = ses röleleri iroh aramalar sesli voice relays calls audio
community-settings-section-ban-list = Yasaklı Üyeler
    .keys = yasaklar yasaklı yasağı kaldır engellenen çıkarılan bans banned unban blocked
community-settings-section-audit-list = Denetim Günlüğü
    .keys = denetim günlüğü geçmiş değişiklikler eylemler kim ne zaman kayıt audit log history changes actions

## Checking a relay address as it's added

community-settings-relay-invalid = Bu bir röle adresi değil.
community-settings-relay-scheme = wss:// kullan; .onion veya .i2p adresi için ws:// kullan.
community-settings-relay-listed = Bu röle zaten listede.
community-settings-voice-relay-scheme = Ses rölesi bir https:// adresidir.
# $count is the most voice relays a community can list.
community-settings-voice-relays-max = { $count ->
   *[other] En fazla { $count } ses rölesi.
}

## Overview

community-settings-new = Yeni
community-settings-add-banner = Banner ekle
community-settings-no-banner = Banner yok
community-settings-change-icon = Simgeyi değiştir
community-settings-change-banner = Banner'ı değiştir
community-settings-remove = Kaldır
community-settings-remove-banner = Banner'ı Kaldır
community-settings-name = Topluluk Adı
community-settings-icon-hint = Simge şeritte ve her davetin yanında görünür. Kare görseller en iyi kırpılır.
community-settings-description-hint = Bu topluluk ne hakkında
community-settings-system-messages = Katılma ve ayrılma mesajları
community-settings-system-messages-hint = Özel bir kanalda bunları yalnızca kanalı okuyabilen üyeler görür.
community-settings-landing = Yeni üyelerin başlangıç yeri
community-settings-landing-hint = Katıldıktan sonra, başka bir kanal seçene kadar ilk bu açılır.
community-settings-landing-first = Okuyabildikleri ilk kanal
community-settings-system-messages-off = Kapalı

## Relays

community-settings-auth-tip = AUTH ne demek
community-settings-add = Ekle
community-settings-no-relays = Bu topluluk için kayıtlı röle yok.
community-settings-iroh-relays = n0 tarafından işletilen iroh'un herkese açık röleleri kullanılıyor.
community-settings-learn-more = Daha fazla bilgi
community-settings-relays-lede = Bu topluluktaki her mesaj, kanal ve üye listesi uçtan uca şifreli olarak bu rölelerde bulunur.
community-settings-relays-hint = Yeni bir röle, kimse ona geçmeden önce denetlenir ve bu topluluğun tüm geçmişi ona aktarılır; eski röleler de üyelere herkesin nereye gittiğini söyler.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Ses kanalları uçtan uca şifreli olarak bu röleler üzerinden bağlanır. Her röle, arayanların nereden bağlandığını görür.

## Bans

community-settings-no-matches = Eşleşme yok.
community-settings-no-bans = Bu topluluktan kimse yasaklı değil.
# $count is how many banned members the list shows.
community-settings-select-all = Tümünü seç ({ $count })
community-settings-deselect-all = Tüm seçimi kaldır ({ $count })
community-settings-select-matches = Eşleşenleri seç ({ $count })
community-settings-deselect-matches = Eşleşen seçimi kaldır ({ $count })
community-settings-bans-lede = Yasaklı üye bu topluluğun her yerinde susturulur ve yasağı kaldırılana kadar yeniden katılamaz.
# How full the ban list is. $count is how many are banned, $max the most it holds.
community-settings-bans-count = { $count } / { $max }
community-settings-unban-all = Tüm Yasakları Kaldır
# $count is how many selected members the button unbans.
community-settings-unban = Yasağı Kaldır ({ $count })
# $count is how many members are being unbanned.
community-settings-unbanning = Yasak kaldırılıyor ({ $count })...
# $count is how many banned members are selected.
community-settings-selected = { $count ->
   *[other] { $count } üye seçildi
}
community-settings-clear = Temizle

## Audit Log

community-settings-audit-reading = Bu topluluğun geçmişi okunuyor…
community-settings-audit-empty = Burada henüz hiçbir şey olmadı.
community-settings-show-more = Daha fazla göster
community-settings-audit-compacted = Bu cihazın yaşamadığı bir anahtar değişiminden önceki bazı geçmiş geri okunamıyor.
community-settings-sync-report = Eşitleme Raporu
community-settings-refresh = Yenile
community-settings-audit-lede = Bu topluluktaki her değişiklik, onu yapan kişi tarafından imzalanmıştır.

## The save bar

# $percent is how much of an upload has gone.
community-settings-saving-progress = Kaydediliyor %{ $percent }
community-settings-saving = Kaydediliyor...
community-settings-save-before-closing = Kapatmadan önce değişiklikleri kaydet veya sıfırla
community-settings-unsaved = Kaydedilmemiş değişikliklerin var
community-settings-reset = Sıfırla
community-settings-save = Değişiklikleri Kaydet

community-settings-unnamed = Topluluk

## Sync Report

community-settings-report-reading = Kontrol düzlemi okunuyor…
community-settings-report-flagged = Göz atmaya değer
community-settings-report-full = Tam rapor
community-settings-report-lede = Bu cihazın topluluğu nasıl okuduğu. Yalnızca sürümler ve kısa kimlikler; paylaşması güvenli.
community-settings-report-close = Kapat
community-settings-report-copy = Raporu Kopyala

## Leaving or deleting a community

community-settings-not-deleted = Silinmedi
community-settings-not-deleted-text = Ad eşleşmedi, bu yüzden hiçbir şey değiştirilmedi.
community-settings-delete-failed = Silinemedi
community-settings-leave-failed = Ayrılınamadı

## Relays

community-settings-auth-title = Bu röle AUTH kullanıyor
community-settings-auth-text = AUTH röleleri her uygulamadan Nostr anahtarıyla oturum açmasını ister. Vector senin adına oturum açar; böylece röle, her bağlandığında npub'ını bu topluluğa bağlayabilir. AUTH olmadan röle bu topluluğu yalnızca Concord'un anonim anahtarları üzerinden görür.

    Daha hızlı bağlantılar ve daha fazla gizlilik için AUTH kullanmayan röleleri kullan.
# $max is the most relays a community can have.
community-settings-relays-max = En fazla { $max } röle.
community-settings-relays-checking = Yeni röleler denetleniyor
community-settings-relay-refused = Bu röle topluluğu barındıramaz
# $relay is the relay's address.
community-settings-relay-cant-hold = { $relay } bu topluluğu tutamaz.
community-settings-move-title = Bu topluluk taşınmadan önce
community-settings-move-text = { $cautions }<br><br>Yine de taşınsın mı?
community-settings-move-anyway = Yine de Taşı
community-settings-moving = Yeni rölelere taşınıyor
community-settings-moved = Herkes topluluğu yeni rölelerine kadar takip edecek
community-settings-moved-gaps = Taşındı, birkaç boşlukla
community-settings-unban-failed = Yasak kaldırılamadı
community-settings-report-copied = Eşitleme Raporu kopyalandı
community-settings-report-unread = Rapor okunamadı.
community-settings-audit-unread = Denetim günlüğü okunamadı.

## What could go wrong moving to these relays.

# $relays lists the relays, in bold.
community-settings-caution-throttled = { $relays }, kısa bir test olayı yoğunluğunu yavaşlattı. Hız sınırlı bir röledeki topluluk, yoğun olduğunda gönderileri kaybedebilir ve eşitlemeden kopabilir.
# $relays lists the relays and $count is how many.
community-settings-caution-tor = { $count ->
   *[other] { $relays } yalnızca Tor üzerinden erişilebilir. Vector'ı Standart veya I2P üzerinden kullanan üyeler ona ulaşamaz.
}
community-settings-caution-tor-last = { $count ->
   *[other] { $relays } yalnızca Tor üzerinden erişilebilir. Vector'ı Standart veya I2P üzerinden kullanan üyeler ona ulaşamaz ve başka röle kalmadığı için bu topluluğu kaybeder.
}
community-settings-caution-i2p = { $count ->
   *[other] { $relays } yalnızca I2P üzerinden erişilebilir. Vector'ı Standart veya Tor üzerinden kullanan üyeler ona ulaşamaz.
}
community-settings-caution-i2p-last = { $count ->
   *[other] { $relays } yalnızca I2P üzerinden erişilebilir. Vector'ı Standart veya Tor üzerinden kullanan üyeler ona ulaşamaz ve başka röle kalmadığı için bu topluluğu kaybeder.
}

## Changing a community's icon or banner

community-art-upload-stopped = Yükleme durdu
community-art-icon-failed = Simge Güncellenemedi
community-art-pick-icon = Topluluk Simgesi Seç
community-art-pick-image = Görsel Seç
community-art-unreadable = Bu görsel okunamadı
