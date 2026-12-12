### tr: machine-drafted, awaiting review by native speakers.

audit-family-all = Tüm Eylemler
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
audit-everyone-update = { $actor } şunun yapabileceklerini değiştirdi: { $role }
audit-role-create = { $actor } şu rolü oluşturdu: { $role }
audit-role-update = { $actor } şu rolü güncelledi: { $role }
audit-role-delete = { $actor } şu rolü sildi: { $role }
audit-member-role-give = { $actor }, { $member } üyesine şu rolü verdi: { $role }
audit-member-role-take = { $actor }, { $member } üyesinden şu rolü aldı: { $role }
audit-member-roles-update = { $actor } şu üyenin rollerini değiştirdi: { $member }
audit-member-ban = { $actor } şu üyeyi yasakladı: { $member }
audit-member-unban = { $actor } şu üyenin yasağını kaldırdı: { $member }
audit-banlist-update = { $actor } yasak listesini güncelledi
audit-member-kick = { $actor } şu üyeyi attı: { $member }
audit-member-timeout = { $actor } şu üyeye zaman aşımı verdi: { $member }
audit-member-timeout-until = { $actor } şu üyeye zaman aşımı verdi: { $member } (bitiş: { $until })
audit-member-timeout-remove = { $actor } şu üyenin zaman aşımını kaldırdı: { $member }
audit-nick-set-own = { $actor } takma adını şu yaptı: { $nick }
audit-nick-set = { $actor } { $member } için takma adı şu yaptı: { $nick }
audit-nick-remove-own = { $actor } takma adını kaldırdı
audit-nick-remove = { $actor } şu üyenin takma adını kaldırdı: { $member }
audit-channel-create = { $actor } şu kanalı oluşturdu: { $channel }
audit-channel-create-private = { $actor } şu özel kanalı oluşturdu: { $channel }
audit-channel-create-voice = { $actor } şu ses kanalını oluşturdu: { $channel }
audit-channel-create-private-voice = { $actor } şu özel ses kanalını oluşturdu: { $channel }
audit-channel-update = { $actor } şu kanalı güncelledi: { $channel }
audit-channel-delete = { $actor } şu kanalı sildi: { $channel }
audit-category-create = { $actor } şu kategoriyi oluşturdu: { $category }
audit-category-update = { $actor } şu kategoriyi güncelledi: { $category }
audit-category-delete = { $actor } şu kategoriyi sildi: { $category }
audit-overwrite-create = { $actor } { $channel } içinde { $target } için izinleri ayarladı
audit-overwrite-update = { $actor } { $channel } içinde { $target } için izinleri değiştirdi
audit-overwrite-delete = { $actor } { $channel } içinde { $target } için izinleri temizledi
audit-channel-sync = { $actor } { $channel } kanalını { $category } ile eşitledi
audit-channel-unsync = { $actor } { $channel } kanalının kategorisiyle eşitlemesini kaldırdı
audit-message-pin = { $actor } { $channel } içinde { $author } kişisinin bir mesajını sabitledi
audit-message-unpin = { $actor } { $channel } içinde { $author } kişisinin bir mesajının sabitlemesini kaldırdı
audit-pins-update = { $actor } { $channel } içindeki sabitlenenleri değiştirdi
audit-message-delete = { $actor } { $channel } içinde { $author } kişisinin bir mesajını sildi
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
audit-voice-mute = { $actor } { $channel } içinde { $member } üyesini sessize aldı
audit-voice-unmute = { $actor } { $channel } içinde { $member } üyesinin sesini açtı
audit-voice-deafen = { $actor } { $channel } içinde { $member } üyesini sağırlaştırdı
audit-voice-undeafen = { $actor } { $channel } içinde { $member } üyesinin sağırlaştırmasını kaldırdı
audit-voice-move = { $actor } { $member } üyesini { $channel } kanalına taşıdı
audit-voice-disconnect = { $actor } { $member } üyesinin { $channel } bağlantısını kesti
audit-unknown = { $actor } bir değişiklik yaptı

audit-view-chat = Metin
audit-view-voice = Ses
audit-view-forum = Forum
audit-colour-none = yok
audit-detail-rename = Ad: { $old } → { $new }
audit-detail-name = Ad: { $new }
audit-detail-description = Açıklamayı değiştirdi
audit-detail-description-removed = Açıklamayı kaldırdı
audit-detail-topic = Konu: { $topic }
audit-detail-topic-removed = Konuyu kaldırdı
audit-detail-icon-added = Simge ekledi
audit-detail-icon-removed = Simgeyi kaldırdı
audit-detail-icon-changed = Simgeyi değiştirdi
audit-detail-banner-added = Afiş ekledi
audit-detail-banner-removed = Afişi kaldırdı
audit-detail-banner-changed = Afişi değiştirdi
audit-detail-landing = Yeni üyeler şurada başlar: { $channel }
audit-detail-landing-default = Yeni üyeler varsayılan kanalda başlar
audit-detail-system-off = Katılma ve ayrılma mesajlarını kapattı
audit-detail-system = Katılma ve ayrılma mesajları şuraya gider: { $channel }
audit-detail-system-default = Katılma ve ayrılma mesajları varsayılan kanala gider
audit-detail-relay-added = Röle ekledi: { $relay }
audit-detail-relay-removed = Röleyi kaldırdı: { $relay }
audit-detail-voice-relay-added = Ses rölesi ekledi: { $relay }
audit-detail-voice-relay-removed = Ses rölesini kaldırdı: { $relay }
audit-detail-recolour = Renk: { $old } → { $new }
audit-detail-colour = Renk: { $new }
audit-detail-permissions = İzinler: { $list }
audit-detail-granted = Verilen: { $list }
audit-detail-revoked = Geri alınan: { $list }
audit-detail-allowed = İzin verilen: { $list }
audit-detail-unallowed = Artık izin verilmeyen: { $list }
audit-detail-denied = Reddedilen: { $list }
audit-detail-undenied = Artık reddedilmeyen: { $list }
audit-detail-position = Listedeki yerini değiştirdi
audit-detail-display = Üye listesinde ayrı gösterilir
audit-detail-display-off = Üye listesinde artık ayrı gösterilmez
audit-detail-mentionable = Herkes etiketleyebilir
audit-detail-mentionable-off = Artık herkes tarafından etiketlenemez
audit-detail-view = Tür: { $old } → { $new }
audit-detail-private = Özel yaptı
audit-detail-moved = Şuraya taşındı: { $category }
audit-detail-uncategorised = Kategorisinden çıkarıldı
audit-detail-role-added = Eklendi: { $role }
audit-detail-role-removed = Kaldırıldı: { $role }
audit-detail-no-roles = Hiç rolü yok
audit-detail-roles = Rolleri: { $roles }
audit-detail-renick = Takma ad: { $old } → { $new }
audit-detail-nick-removed = Eskiden: { $old }
audit-detail-no-bans = Kimse yasaklı değil
audit-detail-bans = Yasaklılar: { $members }
audit-detail-partial = Bundan öncesi, topluluğun anahtarları yenilendiğinde sıkıştırıldı; bu yüzden neyi değiştirdiği bilinmiyor.

audit-just-now = Az önce
audit-minutes-ago = { $count ->
    [one] Bir dakika önce
   *[other] { $count } dakika önce
}
audit-today-at = Bugün { $time }
audit-yesterday-at = Dün { $time }
