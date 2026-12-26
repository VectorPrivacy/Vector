### tr: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Genel bakış
community-settings-page-relays = Röleler
community-settings-page-roles = Roller
community-settings-page-bans = Yasaklar
community-settings-page-audit = Denetim günlüğü

## Sections

community-settings-section-identity = Simge ve ad
    .keys = simge avatar logo resim görsel ad isim başlık yeniden adlandır icon name rename
community-settings-section-banner = Afiş
    .keys = afiş banner kapak üst başlık görsel arka plan resim cover header background
community-settings-section-description = Açıklama
    .keys = açıklama hakkında biyografi özet description about bio
community-settings-section-system-messages = Sistem mesajları
    .keys = sistem mesajları katıl ayrıl katıldı ayrıldı karşılama hoş geldin kanal system messages join leave welcome
community-settings-section-landing-channel = Karşılama kanalı
    .keys = karşılama kanalı ilk başlangıç yeni üyeler kurallar doğrula captcha onboarding landing channel
community-settings-section-relay-list = Topluluğun röleleri
    .keys = röleler sunucular barındırma ağ nostr relays servers hosting
community-settings-section-voice-relays = Ses röleleri
    .keys = ses röleleri iroh aramalar sesli voice relays calls audio
community-settings-section-ban-list = Yasaklı üyeler
    .keys = yasaklar yasaklı yasağı kaldır engellenen çıkarılan bans banned unban blocked
community-settings-section-audit-list = Denetim günlüğü
    .keys = denetim günlüğü geçmiş değişiklikler eylemler kim ne zaman kayıt audit log history changes actions

## Checking a relay address as it's added

community-settings-relay-invalid = Bu bir röle adresi değil.
community-settings-relay-scheme = wss:// kullan; .onion veya .i2p adresi için ws:// kullan.
community-settings-relay-listed = Bu röle zaten listede.
community-settings-voice-relay-scheme = Ses rölesi bir https:// adresidir.
# $count is the most voice relays a community can list.
community-settings-voice-relays-max = { $count ->
    [one] En fazla { $count } ses rölesi eklenebilir.
   *[other] En fazla { $count } ses rölesi eklenebilir.
}

## Overview

community-settings-new = Yeni
community-settings-add-banner = Afiş ekle
community-settings-no-banner = Afiş yok
community-settings-change-icon = Simgeyi değiştir
community-settings-change-banner = Afişi değiştir
community-settings-remove = Kaldır
community-settings-remove-banner = Afişi kaldır
community-settings-name = Topluluk adı
community-settings-icon-hint = Simge topluluk çubuğunda ve davetlerin yanında görünür. En iyi sonucu kare görseller verir.
community-settings-description-hint = Bu topluluk ne hakkında?
community-settings-system-messages = Katılma ve ayrılma mesajları
community-settings-system-messages-hint = Özel bir kanalda bunları yalnızca o kanalı okuyabilen üyeler görür.
community-settings-landing = Yeni üyelerin ilk gördüğü yer
community-settings-landing-hint = Topluluğa katılınca ilk bu kanal açılır; üye başka kanal seçene kadar böyle kalır.
community-settings-landing-first = Okuyabildikleri ilk kanal
community-settings-system-messages-off = Kapalı

## Relays

community-settings-auth-tip = AUTH nedir?
community-settings-add = Ekle
community-settings-no-relays = Bu topluluk için kayıtlı röle yok.
community-settings-iroh-relays = iroh'un n0 tarafından işletilen herkese açık röleleri kullanılıyor.
community-settings-learn-more = Daha fazla bilgi
community-settings-relays-lede = Bu topluluktaki her mesaj, kanal ve üye listesi bu rölelerde uçtan uca şifreli olarak durur.
community-settings-relays-hint = Yeni röle önce denetlenir ve topluluğun tüm geçmişi oraya kopyalanır. Üyeler ancak ondan sonra geçer; eski röleler de nereye gidileceğini gösterir.
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = Ses kanalları bu röleler üzerinden, uçtan uca şifreli bağlanır. Her röle, arayanların nereden bağlandığını görür.

## Bans

community-settings-no-matches = Eşleşme yok.
community-settings-no-bans = Bu toplulukta yasaklı kimse yok.
# $count is how many banned members the list shows.
community-settings-select-all = Tümünü seç ({ $count })
community-settings-deselect-all = Tümünün seçimini kaldır ({ $count })
community-settings-select-matches = Eşleşenleri seç ({ $count })
community-settings-deselect-matches = Eşleşenlerin seçimini kaldır ({ $count })
community-settings-bans-lede = Yasaklanan üye bu topluluğun hiçbir yerinde yazamaz ve yasağı kaldırılana kadar yeniden katılamaz.
# How full the ban list is. $count is how many are banned, $max the most it holds.
community-settings-bans-count = { $count } / { $max }
community-settings-unban-all = Tüm yasakları kaldır
# $count is how many selected members the button unbans.
community-settings-unban = Yasağını kaldır ({ $count })
# $count is how many members are being unbanned.
community-settings-unbanning = Yasaklar kaldırılıyor ({ $count })...
# $count is how many banned members are selected.
community-settings-selected = { $count ->
    [one] { $count } üye seçildi
   *[other] { $count } üye seçildi
}
community-settings-clear = Temizle

## Audit Log

community-settings-audit-reading = Bu topluluğun geçmişi okunuyor…
community-settings-audit-empty = Burada henüz bir şey olmadı.
community-settings-show-more = Daha fazla göster
community-settings-audit-compacted = Topluluğun anahtarları bu cihaz katılmadan önce yenilenmiş; daha eski geçmişin bir kısmı burada okunamıyor.
community-settings-sync-report = Eşitleme raporu
community-settings-refresh = Yenile
community-settings-audit-lede = Topluluktaki her değişiklik, onu yapan kişinin imzasını taşır.

## The save bar

# $percent is how much of an upload has gone.
community-settings-saving-progress = Kaydediliyor %{ $percent }
community-settings-saving = Kaydediliyor...
community-settings-save-before-closing = Kapatmadan önce değişiklikleri kaydet veya sıfırla
community-settings-unsaved = Kaydedilmemiş değişikliklerin var
community-settings-reset = Sıfırla
community-settings-save = Değişiklikleri kaydet

community-settings-unnamed = Topluluk

## Sync Report

community-settings-report-reading = Topluluk kayıtları okunuyor…
community-settings-report-flagged = Bakmaya değer
community-settings-report-full = Tam rapor
community-settings-report-lede = Bu cihazın topluluğu nasıl okuduğunu gösterir. İçinde yalnızca sürümler ve kısa kimlikler var, güvenle paylaşabilirsin.
community-settings-report-close = Kapat
community-settings-report-copy = Raporu kopyala

## Leaving or deleting a community

community-settings-not-deleted = Silinmedi
community-settings-not-deleted-text = Ad eşleşmedi, hiçbir şey değiştirilmedi.
community-settings-delete-failed = Silinemedi
community-settings-leave-failed = Ayrılınamadı

## Relays

community-settings-auth-title = Bu röle AUTH kullanıyor
community-settings-auth-text = AUTH kullanan röleler, her uygulamanın Nostr anahtarıyla giriş yapmasını ister. Vector senin hesabınla giriş yaptığı için röle, her bağlandığında npub'ını bu toplulukla ilişkilendirebilir. AUTH yoksa röle bu topluluğu yalnızca Concord'un anonim anahtarlarıyla görür.

    Daha hızlı bağlantılar ve daha fazla gizlilik için AUTH kullanmayan röleleri kullan.
# $max is the most relays a community can have.
community-settings-relays-max = En fazla { $max } röle eklenebilir.
community-settings-relays-checking = Yeni röleler denetleniyor
community-settings-relay-refused = Bu röle topluluğu barındıramaz
# $relay is the relay's address.
community-settings-relay-cant-hold = { $relay } rölesi bu topluluğu barındıramaz.
community-settings-move-title = Bu topluluk taşınmadan önce
community-settings-move-text = { $cautions }<br><br>Yine de taşınsın mı?
community-settings-move-anyway = Yine de taşı
community-settings-moving = Yeni rölelere taşınıyor
community-settings-moved = Herkes toplulukla birlikte yeni rölelere geçecek
community-settings-moved-gaps = Taşındı, birkaç eksikle
community-settings-unban-failed = Yasak kaldırılamadı
community-settings-report-copied = Eşitleme raporu kopyalandı
community-settings-report-unread = Rapor okunamadı.
community-settings-audit-unread = Denetim günlüğü okunamadı.

## What could go wrong moving to these relays.

# $relays lists the relays, in bold.
community-settings-caution-throttled = Hız sınırı uygulayan röleler: { $relays }. Kısa bir denemede art arda gönderilen kayıtları yavaşlattılar. Böyle bir rölede topluluk, yoğun anlarda mesaj kaybedebilir ve eşitliği bozulabilir.
# $relays lists the relays and $count is how many.
community-settings-caution-tor = { $count ->
    [one] { $relays } rölesine yalnızca Tor üzerinden ulaşılabiliyor. Vector'ı Standart veya I2P üzerinden kullanan üyeler bu röleye ulaşamaz.
   *[other] Yalnızca Tor üzerinden ulaşılabilen röleler: { $relays }. Vector'ı Standart veya I2P üzerinden kullanan üyeler bunlara ulaşamaz.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } rölesine yalnızca Tor üzerinden ulaşılabiliyor. Vector'ı Standart veya I2P üzerinden kullanan üyeler bu röleye ulaşamaz; başka röle kalmadığı için de topluluğu kaybeder.
   *[other] Yalnızca Tor üzerinden ulaşılabilen röleler: { $relays }. Vector'ı Standart veya I2P üzerinden kullanan üyeler bunlara ulaşamaz; başka röle kalmadığı için de topluluğu kaybeder.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } rölesine yalnızca I2P üzerinden ulaşılabiliyor. Vector'ı Standart veya Tor üzerinden kullanan üyeler bu röleye ulaşamaz.
   *[other] Yalnızca I2P üzerinden ulaşılabilen röleler: { $relays }. Vector'ı Standart veya Tor üzerinden kullanan üyeler bunlara ulaşamaz.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } rölesine yalnızca I2P üzerinden ulaşılabiliyor. Vector'ı Standart veya Tor üzerinden kullanan üyeler bu röleye ulaşamaz; başka röle kalmadığı için de topluluğu kaybeder.
   *[other] Yalnızca I2P üzerinden ulaşılabilen röleler: { $relays }. Vector'ı Standart veya Tor üzerinden kullanan üyeler bunlara ulaşamaz; başka röle kalmadığı için de topluluğu kaybeder.
}

## Changing a community's icon or banner

community-art-upload-stopped = Yükleme durdu
community-art-icon-failed = Simge güncellenemedi
community-art-pick-icon = Topluluk simgesi seç
community-art-pick-image = Görsel seç
community-art-unreadable = Bu görsel okunamadı
