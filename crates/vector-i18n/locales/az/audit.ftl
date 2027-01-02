### az: machine-drafted, awaiting review by native speakers.

audit-family-all = Bütün əməliyyatlar

audit-family-community = İcma

audit-family-roles = Rollar

audit-family-members = Üzvlər

audit-family-channels = Kanallar

audit-family-messages = Mesajlar

audit-family-voice = Səs

audit-someone = Kimsə

audit-deleted-role = silinmiş rol

audit-private-channel = gizli kanal

audit-unknown-category = kateqoriya

audit-permission-unknown = İcazə { $bit }

audit-community-create = { $actor } icmanı yaratdı

audit-community-update = { $actor } icmanı yenilədi

audit-roles-activate = { $actor } icmanı yeni rollara keçirdi

audit-everyone-update = { $actor } { $role } rolunun icazələrini dəyişdi

audit-role-create = { $actor } { $role } rolunu yaratdı

audit-role-update = { $actor } { $role } rolunu yenilədi

audit-role-delete = { $actor } { $role } rolunu sildi

audit-member-role-give = { $actor } { $member } adlı üzvə { $role } rolunu verdi

audit-member-role-take = { $actor } { $member } adlı üzvdən { $role } rolunu aldı

audit-member-roles-update = { $actor } { $member } adlı üzvün rollarını dəyişdi

audit-member-ban = { $actor } { $member } adlı üzvü banladı

audit-member-unban = { $actor } { $member } adlı üzvün banını götürdü

audit-banlist-update = { $actor } ban siyahısını yenilədi

audit-member-kick = { $actor } { $member } adlı üzvü çıxardı

audit-member-timeout = { $actor } { $member } adlı üzvə taymaut verdi

audit-member-timeout-until = { $actor } { $member } adlı üzvə taymaut verdi. Bitmə vaxtı: { $until }

audit-member-timeout-remove = { $actor } { $member } adlı üzvün taymautunu götürdü

audit-nick-set-own = { $actor } öz ləqəbini dəyişdi: { $nick }

audit-nick-set = { $actor } { $member } adlı üzvün ləqəbini dəyişdi: { $nick }

audit-nick-remove-own = { $actor } öz ləqəbini sildi

audit-nick-remove = { $actor } { $member } adlı üzvün ləqəbini sildi

audit-channel-create = { $actor } { $channel } kanalını yaratdı

audit-channel-create-private = { $actor } { $channel } gizli kanalını yaratdı

audit-channel-create-voice = { $actor } { $channel } səs kanalını yaratdı

audit-channel-create-private-voice = { $actor } { $channel } gizli səs kanalını yaratdı

audit-channel-update = { $actor } { $channel } kanalını yenilədi

audit-channel-delete = { $actor } { $channel } kanalını sildi

audit-category-create = { $actor } { $category } kateqoriyasını yaratdı

audit-category-update = { $actor } { $category } kateqoriyasını yenilədi

audit-category-delete = { $actor } { $category } kateqoriyasını sildi

audit-overwrite-create = { $actor } { $target } üçün icazələri təyin etdi. Yer: { $channel }

audit-overwrite-update = { $actor } { $target } üçün icazələri dəyişdi. Yer: { $channel }

audit-overwrite-delete = { $actor } { $target } üçün icazələri sıfırladı. Yer: { $channel }

audit-channel-sync = { $actor } { $channel } kanalını { $category } kateqoriyası ilə sinxronlaşdırdı

audit-channel-unsync = { $actor } { $channel } kanalının kateqoriya ilə sinxronlaşdırılmasını dayandırdı

audit-message-pin = { $actor } { $channel } kanalında mesaj sancaqladı. Müəllif: { $author }

audit-message-unpin = { $actor } { $channel } kanalında mesajı sancaqdan çıxardı. Müəllif: { $author }

audit-pins-update = { $actor } { $channel } kanalında sancaqlanmış mesajları dəyişdi

audit-message-delete = { $actor } { $channel } kanalında mesaj sildi. Müəllif: { $author }

audit-invite-create = { $count ->
    [one] { $actor } dəvət linki yaratdı
   *[other] { $actor } { $count } dəvət linki yaratdı
}

audit-invite-delete = { $count ->
    [one] { $actor } dəvət linkini ləğv etdi
   *[other] { $actor } { $count } dəvət linkini ləğv etdi
}

audit-keys-lockdown = { $actor } icmanı kilidlədi və açarlarını yenilədi

audit-keys-rotate = { $actor } icmanın açarlarını yenilədi

audit-voice-mute = { $actor } { $channel } kanalında { $member } adlı üzvün mikrofonunu söndürdü

audit-voice-unmute = { $actor } { $channel } kanalında { $member } adlı üzvün mikrofonunu açdı

audit-voice-deafen = { $actor } { $channel } kanalında { $member } adlı üzvün səsini söndürdü

audit-voice-undeafen = { $actor } { $channel } kanalında { $member } adlı üzvün səsini açdı

audit-voice-move = { $actor } { $member } adlı üzvü { $channel } kanalına köçürdü

audit-voice-disconnect = { $actor } { $member } adlı üzvü { $channel } kanalından ayırdı

audit-unknown = { $actor } dəyişiklik etdi

audit-view-chat = Mətn

audit-view-voice = Səs

audit-view-forum = Forum

audit-colour-none = yoxdur

audit-detail-rename = Ad: { $old } → { $new }

audit-detail-name = Ad: { $new }

audit-detail-description = Təsvir dəyişdirildi

audit-detail-description-removed = Təsvir silindi

audit-detail-topic = Mövzu: { $topic }

audit-detail-topic-removed = Mövzu silindi

audit-detail-icon-added = İkon əlavə edildi

audit-detail-icon-removed = İkon silindi

audit-detail-icon-changed = İkon dəyişdirildi

audit-detail-banner-added = Banner əlavə edildi

audit-detail-banner-removed = Banner silindi

audit-detail-banner-changed = Banner dəyişdirildi

audit-detail-landing = Yeni üzvlər { $channel } kanalından başlayır

audit-detail-landing-default = Yeni üzvlər standart kanaldan başlayır

audit-detail-system-off = Qoşulma və ayrılma mesajları söndürüldü

audit-detail-system = Qoşulma və ayrılma mesajları { $channel } kanalına göndərilir

audit-detail-system-default = Qoşulma və ayrılma mesajları standart kanala göndərilir

audit-detail-relay-added = Rele əlavə edildi: { $relay }

audit-detail-relay-removed = Rele silindi: { $relay }

audit-detail-voice-relay-added = Səs relesi əlavə edildi: { $relay }

audit-detail-voice-relay-removed = Səs relesi silindi: { $relay }

audit-detail-recolour = Rəng: { $old } → { $new }

audit-detail-colour = Rəng: { $new }

audit-detail-permissions = İcazələr: { $list }

audit-detail-granted = Verildi: { $list }

audit-detail-revoked = Geri alındı: { $list }

audit-detail-allowed = İcazə verildi: { $list }

audit-detail-unallowed = Artıq icazə verilmir: { $list }

audit-detail-denied = Qadağan edildi: { $list }

audit-detail-undenied = Qadağa götürüldü: { $list }

audit-detail-position = Siyahıda yeri dəyişdirildi

audit-detail-display = Üzvlər siyahısında ayrıca göstərilir

audit-detail-display-off = Artıq üzvlər siyahısında ayrıca göstərilmir

audit-detail-mentionable = Hər kəs qeyd edə bilər

audit-detail-mentionable-off = Artıq hər kəs qeyd edə bilmir

audit-detail-view = Növ: { $old } → { $new }

audit-detail-private = Gizli edildi

audit-detail-moved = { $category } kateqoriyasına köçürüldü

audit-detail-uncategorised = Kateqoriyasından çıxarıldı

audit-detail-role-added = Rol əlavə edildi: { $role }

audit-detail-role-removed = Rol götürüldü: { $role }

audit-detail-no-roles = Heç bir rolu yoxdur

audit-detail-roles = Rolları: { $roles }

audit-detail-renick = Ləqəb: { $old } → { $new }

audit-detail-nick-removed = Əvvəlki ləqəb: { $old }

audit-detail-no-bans = Heç kim banlanmayıb

audit-detail-bans = Banlanıb: { $members }

audit-detail-partial = İcmanın açarları yenilənəndə bundan əvvəlki qeydlər sıxlaşdırılıb, ona görə nəyin dəyişdirildiyi məlum deyil.

audit-just-now = İndicə

audit-minutes-ago = { $count ->
    [one] Bir dəqiqə əvvəl
   *[other] { $count } dəqiqə əvvəl
}

audit-today-at = Bu gün, { $time }

audit-yesterday-at = Dünən, { $time }
