### tr: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Rol Listesi
    .keys = roller rol listesi sıra düzen oluştur izinler roles role list order rank create permissions
roles-section-everyone-permissions = İzinler
    .keys = herkes rol izinler yasakla at yönet everyone role permissions ban kick manage
roles-section-role-display = Görünüm
    .keys = rol adı renk erişim kanal kapsam role name colour color access channel scope
roles-section-role-permissions = İzinler
    .keys = rol izinler yasakla at yönet role permissions ban kick manage
roles-section-role-members = Üyeler
    .keys = rol üyeler sahipler ata ver role members holders assign give

## Permissions

roles-perm-manage-community = Topluluğu Yönet
    .desc = Topluluğun adını, simgesini ve açıklamasını değiştirir.
roles-perm-manage-channels = Kanalları Yönet
    .desc = Kanal oluşturur, yeniden adlandırır ve siler.
roles-perm-manage-roles = Rolleri Yönet
    .desc = Kendi rolünün altındaki rolleri oluşturur, düzenler ve üyelere verir.
roles-perm-create-invites = Davet Oluştur
    .desc = Davet bağlantıları oluşturur ve kişileri doğrudan davet eder.
roles-perm-view-audit-log = Denetim Günlüğünü Gör
    .desc = Moderasyon ve yönetim işlemlerinin kaydını görür.
roles-perm-kick = Üyeleri At
    .desc = Altındaki üyeleri çıkarır. Atılan üye yeniden katılabilir.
roles-perm-ban = Üyeleri Yasakla
    .desc = Altındaki üyeleri yasaklar, susturur ve kalıcı olarak uzaklaştırır.
roles-perm-manage-messages = Mesajları Yönet
    .desc = Altındaki üyelerin mesajlarını gizler.
roles-perm-pin = Mesajları Sabitle
    .desc = Mesajları herkesin görmesi için kanala sabitler.
roles-perm-timeout = Üyelere Zaman Aşımı Uygula
    .desc = Altındaki üyeleri bir süreliğine susturur.
roles-perm-manage-nicknames = Takma Adları Yönet
    .desc = Altındaki üyelerin takma adlarını değiştirir.
roles-perm-view-channels = Kanalları Gör
    .desc = Kanalları görür ve içlerinde paylaşılanları okur.
roles-perm-send = Mesaj Gönder
    .desc = Kanallara mesaj yazar.
roles-perm-threads = Konularda Mesaj Gönder
    .desc = Konularda yanıt verir.
roles-perm-attach = Dosya Ekle
    .desc = Görsel, video ve dosya paylaşır.
roles-perm-react = Tepki Ekle
    .desc = Mesajlara tepki verir.
roles-perm-history = Mesaj Geçmişini Oku
    .desc = Bir kanalı görebilmelerinden önce paylaşılanları okur.
roles-perm-connect = Bağlan
    .desc = Aramalara katılır.
roles-perm-speak = Konuş
    .desc = Aramalarda konuşur.
roles-perm-video = Video
    .desc = Aramalarda kamerasını veya ekranını paylaşır.
roles-perm-priority = Öncelikli Konuşmacı
    .desc = Konuşurken diğerlerinden daha net duyulur.
roles-perm-mute = Üyeleri Sessize Al
    .desc = Aramalarda altındaki üyeleri sessize alır.
roles-perm-deafen = Üyeleri Sağırlaştır
    .desc = Aramalarda altındaki üyeleri sağırlaştırır.
roles-perm-move = Üyeleri Taşı
    .desc = Altındaki üyeleri aramalar arasında taşır.
roles-perm-mention-everyone = @everyone Etiketle
    .desc = Herkese aynı anda bildirim gönderir ve herhangi bir rolü etiketler.
roles-perm-change-nickname = Takma Adı Değiştir
    .desc = Bu toplulukta kendi görünen adını seçer.

## Groups

roles-group-community = Topluluk
roles-group-moderation = Moderasyon
roles-group-channels = Kanallar
roles-group-voice = Ses
roles-group-chat = Sohbet

## The role list

roles-title = Roller
roles-loading = Yükleniyor...
roles-private-channel = özel bir kanal
roles-owner = Sahip
roles-none = Henüz rol yok. Üyelere izin vermeye başlamak için bir rol oluştur.
roles-unnamed = Adsız rol
roles-held = { $count ->
    [one] { $count } üye
   *[other] { $count } üye
}
roles-held-everyone = tüm üyeler
roles-upgrade-title = Yeni roller kullanılabilir
roles-upgrade-text = @everyone, kanal ve ses izinleri, silinebilen roller. Tüm roller aktarılır, özel kanallar da kimin okuyabileceğini korur.
roles-upgrade = Geç
roles-create = Rol Oluştur
roles-lede = Üyeler sahip oldukları tüm rollerin izinlerini alır. Bir rol yalnızca altındaki rolleri yönetebilir, bu yüzden sıra önemlidir: düzenlemek için sürükle.
roles-count = { $max ->
    [one] { $count } / { $max } rol
   *[other] { $count } / { $max } rol
}

## One role's pages

roles-back = Tüm Roller
roles-everyone-lede = Herhangi bir rolden önce her üyenin sahip olduğu izinler. Bir rol buna ekleme yapabilir ama çıkaramaz.
roles-custom-colour = Özel renk
roles-preview-unnamed = yeni rol
roles-new = Yeni Rol
roles-read-only = Bu rol seninkiyle aynı veya daha üstte, bu yüzden görebilirsin ama değiştiremezsin.
roles-name = Rol Adı
roles-colour = Rol Rengi
roles-display-separately = Üyeleri ayrı göster
    .desc = Üyelerini üye listesinde rolün adı altında listeler.
roles-mentionable = Herkesin bu rolü etiketlemesine izin ver
    .desc = Aksi halde yalnızca @everyone etiketleyebilen üyeler bildirim gönderebilir.
roles-access = Erişim
roles-access-every-channel = Her kanal
roles-access-only = Yalnızca #{ $channel }
roles-access-hint = Özel bir kanala bağlı rol, o kanalın erişim listesidir: bu role sahip olmak orada okuyabilmeyi sağlar. Rol oluşturulduktan sonra bu değiştirilemez.
roles-access-scoped = Yalnızca #{ $channel }. Bu role sahip olmak o kanalı okuyabilmeyi sağlar.
roles-access-everywhere = Her kanal.
roles-permissions-lede = Yalnızca kendi sahip olduğun izinleri açabilirsin.
roles-all-hold = Bu role zaten herkes sahip.
roles-no-matches = Eşleşme yok.
roles-cancel = İptal
roles-adding = Ekleniyor...
roles-add = Ekle
roles-add-count = Ekle ({ $count })
roles-nobody = Bu role henüz kimse sahip değil.
roles-remove = Rolden çıkar
roles-members = Üyeler
roles-add-members = Üye Ekle
roles-delete = Rolü Sil

## Deleting a role, and switching a community to the new roles

roles-new-name = yeni rol
roles-this-role = bu rol
roles-delete-title = Rolü sil
roles-delete-text = { $holders ->
    [0] { $name } silinsin mi? Bu geri alınamaz.
    [one] { $name } silinsin mi? Role sahip üye, rolün izinlerini kaybeder. Bu geri alınamaz.
   *[other] { $name } silinsin mi? Role sahip { $holders } üye, rolün izinlerini kaybeder. Bu geri alınamaz.
}
roles-switch-title = Yeni rollere geç
roles-switch-text = @everyone'ı, kanal izinlerini ve rol silmeyi ekler. Tüm roller aktarılır. Eski bir Vector sürümündeki üyeler geçişten önceki rollerini korur ve güncelleyene kadar sonraki değişiklikleri görmez.
roles-switch = Geç
roles-name-required = Rolün bir adı olmalı
roles-change-failed = Roller değiştirilemedi
roles-holders-failed = Role kimlerin sahip olduğu değiştirilemedi
