### tr: machine-drafted, awaiting review by native speakers.

audit-family-all = Tüm eylemler
audit-family-community = Topluluk
audit-family-roles = Roller
audit-family-members = Üyeler
audit-family-channels = Kanallar
audit-family-messages = Mesajlar
audit-family-voice = Ses

audit-someone = Biri
audit-deleted-role = silinmiş bir rol
audit-private-channel = özel bir kanal
audit-unknown-category = bir kategori
audit-permission-unknown = İzin { $bit }

audit-community-create = { $actor } topluluğu oluşturdu
audit-community-update = { $actor } topluluğu güncelledi
audit-roles-activate = { $actor } topluluğu yeni rollere geçirdi
audit-everyone-update = { $actor }, { $role } rolünün izinlerini değiştirdi
audit-role-create = { $actor }, { $role } rolünü oluşturdu
audit-role-update = { $actor }, { $role } rolünü güncelledi
audit-role-delete = { $actor }, { $role } rolünü sildi
audit-member-role-give = { $actor }, { $member } adlı üyeye { $role } rolünü verdi
audit-member-role-take = { $actor }, { $member } adlı üyeden { $role } rolünü aldı
audit-member-roles-update = { $actor }, { $member } adlı üyenin rollerini değiştirdi
audit-member-ban = { $actor }, { $member } adlı üyeyi yasakladı
audit-member-unban = { $actor }, { $member } adlı üyenin yasağını kaldırdı
audit-banlist-update = { $actor } yasak listesini güncelledi
audit-member-kick = { $actor }, { $member } adlı üyeyi attı
audit-member-timeout = { $actor }, { $member } adlı üyeyi geçici olarak susturdu
audit-member-timeout-until = { $actor }, { $member } adlı üyeyi geçici olarak susturdu (bitiş: { $until })
audit-member-timeout-remove = { $actor }, { $member } adlı üyenin geçici susturmasını kaldırdı
audit-nick-set-own = { $actor } takma adını değiştirdi: { $nick }
audit-nick-set = { $actor }, { $member } adlı üyenin takma adını değiştirdi: { $nick }
audit-nick-remove-own = { $actor } takma adını kaldırdı
audit-nick-remove = { $actor }, { $member } adlı üyenin takma adını kaldırdı
audit-channel-create = { $actor }, { $channel } kanalını oluşturdu
audit-channel-create-private = { $actor }, { $channel } özel kanalını oluşturdu
audit-channel-create-voice = { $actor }, { $channel } ses kanalını oluşturdu
audit-channel-create-private-voice = { $actor }, { $channel } özel ses kanalını oluşturdu
audit-channel-update = { $actor }, { $channel } kanalını güncelledi
audit-channel-delete = { $actor }, { $channel } kanalını sildi
audit-category-create = { $actor }, { $category } kategorisini oluşturdu
audit-category-update = { $actor }, { $category } kategorisini güncelledi
audit-category-delete = { $actor }, { $category } kategorisini sildi
audit-overwrite-create = { $actor }, { $channel } kanalının izinlerini ayarladı: { $target }
audit-overwrite-update = { $actor }, { $channel } kanalının izinlerini değiştirdi: { $target }
audit-overwrite-delete = { $actor }, { $channel } kanalının izinlerini sıfırladı: { $target }
audit-channel-sync = { $actor }, { $channel } kanalını { $category } kategorisiyle eşitledi
audit-channel-unsync = { $actor }, { $channel } kanalının kategorisiyle eşitlemesini durdurdu
audit-message-pin = { $actor }, { $channel } kanalında { $author } adlı üyenin bir mesajını sabitledi
audit-message-unpin = { $actor }, { $channel } kanalında { $author } adlı üyenin bir mesajının sabitlemesini kaldırdı
audit-pins-update = { $actor }, { $channel } kanalında sabitlenen mesajları değiştirdi
audit-message-delete = { $actor }, { $channel } kanalında { $author } adlı üyenin bir mesajını sildi
audit-invite-create = { $count ->
    [one] { $actor } bir davet bağlantısı oluşturdu
   *[other] { $actor } { $count } davet bağlantısı oluşturdu
}
audit-invite-delete = { $count ->
    [one] { $actor } bir davet bağlantısını iptal etti
   *[other] { $actor } { $count } davet bağlantısını iptal etti
}
audit-keys-lockdown = { $actor } topluluğu kilitledi ve anahtarlarını yeniledi
audit-keys-rotate = { $actor } topluluğun anahtarlarını yeniledi
audit-voice-mute = { $actor }, { $channel } kanalında { $member } adlı üyenin mikrofonunu kapattı
audit-voice-unmute = { $actor }, { $channel } kanalında { $member } adlı üyenin mikrofonunu açtı
audit-voice-deafen = { $actor }, { $channel } kanalında { $member } adlı üyeyi sağırlaştırdı
audit-voice-undeafen = { $actor }, { $channel } kanalında { $member } adlı üyenin sağırlaştırmasını kaldırdı
audit-voice-move = { $actor }, { $member } adlı üyeyi { $channel } kanalına taşıdı
audit-voice-disconnect = { $actor }, { $member } adlı üyenin { $channel } kanalıyla bağlantısını kesti
audit-unknown = { $actor } bir değişiklik yaptı

audit-view-chat = Yazılı
audit-view-voice = Ses
audit-view-forum = Forum
audit-colour-none = yok
audit-detail-rename = Ad: { $old } → { $new }
audit-detail-name = Ad: { $new }
audit-detail-description = Açıklama değişti
audit-detail-description-removed = Açıklama kaldırıldı
audit-detail-topic = Konu: { $topic }
audit-detail-topic-removed = Konu kaldırıldı
audit-detail-icon-added = Simge eklendi
audit-detail-icon-removed = Simge kaldırıldı
audit-detail-icon-changed = Simge değişti
audit-detail-banner-added = Afiş eklendi
audit-detail-banner-removed = Afiş kaldırıldı
audit-detail-banner-changed = Afiş değişti
audit-detail-landing = Yeni üyelerin ilk gördüğü kanal: { $channel }
audit-detail-landing-default = Yeni üyeler ilk olarak varsayılan kanalı görür
audit-detail-system-off = Katılma ve ayrılma mesajları kapatıldı
audit-detail-system = Katılma ve ayrılma mesajlarının kanalı: { $channel }
audit-detail-system-default = Katılma ve ayrılma mesajları varsayılan kanala gider
audit-detail-relay-added = Röle eklendi: { $relay }
audit-detail-relay-removed = Röle kaldırıldı: { $relay }
audit-detail-voice-relay-added = Ses rölesi eklendi: { $relay }
audit-detail-voice-relay-removed = Ses rölesi kaldırıldı: { $relay }
audit-detail-recolour = Renk: { $old } → { $new }
audit-detail-colour = Renk: { $new }
audit-detail-permissions = İzinler: { $list }
audit-detail-granted = Verilen izinler: { $list }
audit-detail-revoked = Geri alınan izinler: { $list }
audit-detail-allowed = İzin verilen: { $list }
audit-detail-unallowed = Artık açıkça izin verilmeyen: { $list }
audit-detail-denied = Engellenen: { $list }
audit-detail-undenied = Artık engellenmeyen: { $list }
audit-detail-position = Listedeki yeri değişti
audit-detail-display = Üye listesinde ayrı gösterilir
audit-detail-display-off = Üye listesinde artık ayrı gösterilmez
audit-detail-mentionable = Herkes etiketleyebilir
audit-detail-mentionable-off = Artık herkes etiketleyemez
audit-detail-view = Tür: { $old } → { $new }
audit-detail-private = Özel yapıldı
audit-detail-moved = Yeni kategorisi: { $category }
audit-detail-uncategorised = Kategorisinden çıkarıldı
audit-detail-role-added = Eklendi: { $role }
audit-detail-role-removed = Kaldırıldı: { $role }
audit-detail-no-roles = Hiç rolü yok
audit-detail-roles = Rolleri: { $roles }
audit-detail-renick = Takma ad: { $old } → { $new }
audit-detail-nick-removed = Önceki: { $old }
audit-detail-no-bans = Yasaklı kimse yok
audit-detail-bans = Yasaklılar: { $members }
audit-detail-partial = Topluluğun anahtarları yenilenirken daha eski kayıtlar özetlendi. Bu yüzden burada neyin değiştiği bilinmiyor.

audit-just-now = Az önce
audit-minutes-ago = { $count ->
    [one] Bir dakika önce
   *[other] { $count } dakika önce
}
audit-today-at = Bugün { $time }
audit-yesterday-at = Dün { $time }
