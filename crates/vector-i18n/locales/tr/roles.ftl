### tr: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Rol listesi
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

roles-perm-manage-community = Topluluğu yönet
    .desc = Topluluğun adını, simgesini ve açıklamasını değiştirir.
roles-perm-manage-channels = Kanalları yönet
    .desc = Kanal oluşturur, yeniden adlandırır ve siler.
roles-perm-manage-roles = Rolleri yönet
    .desc = Kendi rolünden alttaki rolleri oluşturur, düzenler ve üyelere verir.
roles-perm-create-invites = Davet oluştur
    .desc = Davet bağlantısı oluşturur ve kişileri doğrudan davet eder.
roles-perm-view-audit-log = Denetim günlüğünü gör
    .desc = Moderasyon ve yönetim işlemlerinin kaydını görür.
roles-perm-kick = Üyeleri at
    .desc = Kendinden alttaki üyeleri çıkarır. Atılan üye yeniden katılabilir.
roles-perm-ban = Üyeleri yasakla
    .desc = Kendinden alttaki üyeleri yasaklar. Yasaklanan üye yazamaz ve geri dönemez.
roles-perm-manage-messages = Mesajları yönet
    .desc = Kendinden alttaki üyelerin mesajlarını gizler.
roles-perm-pin = Mesajları sabitle
    .desc = Mesajları herkesin görmesi için kanala sabitler.
roles-perm-manage-threads = Alt başlıkları yönet
    .desc = Gönderileri kilitler, her gönderinin başlığını ve etiketlerini düzenler.
roles-perm-timeout = Üyeleri geçici sustur
    .desc = Kendinden alttaki üyeleri bir süreliğine susturur.
roles-perm-manage-nicknames = Takma adları yönet
    .desc = Kendinden alttaki üyelerin takma adlarını değiştirir.
roles-perm-view-channels = Kanalları gör
    .desc = Kanalları görür ve yazılanları okur.
roles-perm-view-channels-locks = Kapalıyken kanallar özel olur: onları yalnızca kanalın izin verdiği roller ve üyeler okuyabilir.
roles-perm-send = Mesaj gönder
    .desc = Kanallara mesaj yazar.
roles-perm-threads = Alt başlıklarda yaz
    .desc = Alt başlıklara yanıt yazar.
roles-perm-attach = Dosya ekle
    .desc = Görsel, video ve dosya paylaşır.
roles-perm-react = Tepki ekle
    .desc = Mesajlara tepki verir.
roles-perm-history = Mesaj geçmişini oku
    .desc = Bir kanalı görmeye başlamadan önce yazılanları okur.
roles-perm-connect = Bağlan
    .desc = Aramalara katılır.
roles-perm-speak = Konuş
    .desc = Aramalarda konuşur.
roles-perm-video = Video
    .desc = Aramalarda kamerasını veya ekranını paylaşır.
roles-perm-priority = Öncelikli konuşmacı
    .desc = Konuşurken diğerlerinin sesini kısar.
roles-perm-mute = Üyelerin mikrofonunu kapat
    .desc = Aramalarda kendinden alttaki üyelerin mikrofonunu kapatır.
roles-perm-deafen = Üyeleri sağırlaştır
    .desc = Aramalarda kendinden alttaki üyeleri sağırlaştırır.
roles-perm-move = Üyeleri taşı
    .desc = Kendinden alttaki üyeleri bir aramadan diğerine taşır.
roles-perm-mention-everyone = @everyone etiketle
    .desc = Herkese aynı anda bildirim gönderir, istediği rolü etiketler.
roles-perm-change-nickname = Takma adı değiştir
    .desc = Bu toplulukta görünecek adını seçer.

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
roles-owner = Kurucu
roles-none = Henüz rol yok. Üyelere izin vermek için bir rol oluştur.
roles-unnamed = Adsız rol
roles-held = { $count ->
    [one] { $count } üye
   *[other] { $count } üye
}
roles-held-everyone = tüm üyeler
roles-upgrade-title = Yeni roller hazır
roles-upgrade-text = @everyone, kanal ve ses izinleri, silinebilen roller. Tüm roller aktarılır, özel kanalları kimlerin okuyabildiği de değişmez.
roles-upgrade = Yeni rollere geç
roles-create = Rol oluştur
roles-lede = Üyeler, sahip oldukları tüm rollerin izinlerini alır. Bir rol yalnızca altındaki rolleri yönetebilir, yani sıra önemlidir: Düzenlemek için sürükle.
roles-count = { $max ->
    [one] { $count } / { $max } rol
   *[other] { $count } / { $max } rol
}

## One role's pages

roles-back = Tüm roller
roles-everyone-lede = Hiç rolü olmasa bile her üyenin sahip olduğu izinler. Roller buna izin ekler, hiçbirini geri almaz.
roles-custom-colour = Özel renk
roles-preview-unnamed = yeni rol
roles-new = Yeni rol
roles-read-only = Bu rol seninkiyle aynı seviyede veya daha üstte. Görebilirsin ama değiştiremezsin.
roles-name = Rol adı
roles-colour = Rol rengi
roles-display-separately = Üyeleri ayrı göster
    .desc = Bu roldeki üyeler, üye listesinde rolün adı altında ayrı listelenir.
roles-mentionable = Bu rolü herkes etiketleyebilsin
    .desc = Kapalıyken yalnızca @everyone etiketleyebilen üyeler bu role bildirim gönderebilir.
roles-access = Erişim
roles-access-every-channel = Tüm kanallar
roles-access-only = Yalnızca #{ $channel }
roles-access-hint = Özel bir kanala bağlı rol, o kanalın erişim listesidir: Kanalı yalnızca bu role sahip olanlar okuyabilir. Rol oluşturulduktan sonra bu değiştirilemez.
roles-access-scoped = Yalnızca #{ $channel }. Kanalı bu role sahip olanlar okuyabilir.
roles-access-everywhere = Tüm kanallar.
roles-permissions-lede = Yalnızca kendinde olan izinleri açabilirsin.
roles-all-hold = Bu rol zaten herkeste var.
roles-no-matches = Eşleşme yok.
roles-cancel = İptal
roles-adding = Ekleniyor...
roles-add = Ekle
roles-add-count = Ekle ({ $count })
roles-nobody = Henüz kimsede bu rol yok.
roles-remove = Rolden çıkar
roles-members = Üyeler
roles-add-members = Üye ekle
roles-delete = Rolü sil

## Deleting a role, and switching a community to the new roles

roles-new-name = yeni rol
roles-this-role = bu rol
roles-delete-title = Rolü sil
roles-delete-text = { $holders ->
    [0] { $name } rolü silinsin mi? Bu geri alınamaz.
    [one] { $name } rolü silinsin mi? Bu role sahip üye izinlerini kaybeder. Bu geri alınamaz.
   *[other] { $name } rolü silinsin mi? Bu role sahip { $holders } üye izinlerini kaybeder. Bu geri alınamaz.
}
roles-switch-title = Yeni rollere geç
roles-switch-text = @everyone, kanal izinleri ve rol silme gelir. Tüm roller aktarılır. Eski bir Vector sürümü kullanan üyelerde geçişten önceki roller kalır; güncelleyene kadar sonraki değişiklikleri görmezler.
roles-switch = Geç
roles-name-required = Role bir ad ver
roles-change-failed = Roller değiştirilemedi
roles-holders-failed = Bu role kimlerin sahip olduğu değiştirilemedi
