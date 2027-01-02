### az: machine-drafted, awaiting review by native speakers.

moderation-title = Moderasiya

moderation-unnamed = İcma

moderation-epoch = Açar dövrü: { $epoch }

moderation-close = Bağla

moderation-tab-members = Üzvlər

moderation-tab-policies = Qaydalar

moderation-search = Üzv axtar…

moderation-ago-unknown = naməlum

moderation-ago-seconds = { $count } san

moderation-ago-minutes = { $count } dəq

moderation-ago-hours = { $count } saat

moderation-ago-days = { $count } gün

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } il

moderation-raid = { $count ->
    [one] Basqın: { $count } şübhəli hesab.
   *[other] Basqın: { $count } şübhəli hesab.
}

moderation-raid-cohort = { $count } hesab “{ $sample }” yazıb.

moderation-raid-burst = { $count } hesab { $span } ərzində bir-birinin ardınca qoşulub.

moderation-raid-unticked = Onların işarəsi əvvəlcədən götürülüb, yəni çıxarılacaqlar məhz onlardır.

moderation-publishing = Dərc edilir. Bitənə qədər bunu bağlamayın.

moderation-stat-members = Üzvlər

moderation-stat-trusted = Etibarlı

moderation-stat-staff = Komanda

moderation-stat-flagged = Şübhəli

moderation-filter-all = Hamı

moderation-filter-removing = Çıxarılır

moderation-filter-staying = Qalır

moderation-kept-note = Əvvəlcədən hamı qalır. Kiminsə işarəsini götürsəniz, açarlar növbəti dəfə yenilənəndə girişi kəsiləcək.

moderation-no-match = Uyğun üzv yoxdur.

moderation-protected = Qorunur

moderation-badge-owner = Sahib

moderation-badge-you = Siz

moderation-badge-staff = Komanda

moderation-badge-regular = Daimi üzv

moderation-badge-check = Yoxlanmalı

moderation-meta-here = üzvlük: <b>{ $age }</b>

moderation-meta-age-unknown = üzvlük müddəti naməlum

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> mesaj
   *[other] <b>{ $count }</b> mesaj
}

moderation-meta-distinct = <b>{ $count }</b> fərqli

moderation-meta-via = dəvət: { $label }

moderation-staying = <b>{ $count }</b> nəfər qalır

moderation-removing = <b>{ $count }</b> nəfər çıxarılır

moderation-banlist = ban siyahısı { $count }/{ $max }

moderation-revoke = { $count ->
    [one] { $count } dəvəti ləğv et
   *[other] { $count } dəvəti ləğv et
}

moderation-no-invites = Dəvət linki yoxdur

moderation-remove-rotate = { $count } nəfəri çıxar və açarları yenilə

moderation-rotate = Açarları yenilə

moderation-ban-rotate-count = { $count } nəfəri banla və açarları yenilə

moderation-ban-rotate = Banla və açarları yenilə

moderation-banlist-full = { $room ->
    [one] Ban siyahısı ən çoxu { $max } nəfərlikdir, cəmi { $room } yer qalıb. Bunun əvəzinə açarları yeniləyin: orada məhdudiyyət yoxdur.
   *[other] Ban siyahısı ən çoxu { $max } nəfərlikdir, cəmi { $room } yer qalıb. Bunun əvəzinə açarları yeniləyin: orada məhdudiyyət yoxdur.
}

moderation-revoke-title = Bütün dəvət linklərini ləğv et

moderation-revoke-text = { $count ->
    [one] Açıq dəvət linki ləğv edilsin? Bu linklə daha heç kim qoşula bilməyəcək. Mövcud üzvlərə təsir etmir.
   *[other] Bütün açıq dəvət linkləri ({ $count }) ləğv edilsin? Bu linklərlə daha heç kim qoşula bilməyəcək. Mövcud üzvlərə təsir etmir.
}

moderation-remove-title = Üzvləri çıxar və açarları yenilə

moderation-remove-text = { $count ->
    [one] { $count } üzv icmadan çıxarılsın və yalnız qalan { $kept } nəfərə çatacaq yeni açarlar yaradılsın? Çıxarılan şəxs hamının üzvlər siyahısından silinəcək və girişini itirəcək, amma banlanmayacaq.
   *[other] { $count } üzv icmadan çıxarılsın və yalnız qalan { $kept } nəfərə çatacaq yeni açarlar yaradılsın? Çıxarılanlar hamının üzvlər siyahısından silinəcək və girişlərini itirəcək, amma banlanmayacaq.
}

moderation-remove-slow = Hər üzv üçün ayrıca çıxarma dərc edilir, ona görə { $count } üzvü çıxarmaq bir az vaxt aparacaq.

moderation-rotate-title = Açarları yenilə

moderation-rotate-text = İcmada hazırda olan hər kəs üçün yeni açarlar yaradın. Dəvət linki kənara sızıbsa, amma bütün üzvlər həqiqidirsə, bundan istifadə edin.

moderation-links-live = { $count ->
    [one] { $count } dəvət linki hələ aktivdir. Bu link kimdə varsa, bundan dərhal sonra yenidən qoşula bilər. Əvvəlcə onu ləğv edin.
   *[other] { $count } dəvət linki hələ aktivdir. Bu linklər kimdə varsa, bundan dərhal sonra yenidən qoşula bilər. Əvvəlcə onları ləğv edin.
}

moderation-ban-title = Banla və açarları yenilə

moderation-ban-text = { $count ->
    [one] { $count } üzv banlansın və açarlar onsuz yenilənsin? O, ban siyahısına əlavə ediləcək, bütün rollarını itirəcək və banı götürülənə qədər yenidən qoşula bilməyəcək.
   *[other] { $count } üzv banlansın və açarlar onlarsız yenilənsin? Onlar ban siyahısına əlavə ediləcək, bütün rollarını itirəcək və banları götürülənə qədər yenidən qoşula bilməyəcək.
}

moderation-revoking = Dəvət linkləri ləğv edilir…

moderation-revoked = { $count ->
    [one] { $count } dəvət linki ləğv edildi
   *[other] { $count } dəvət linki ləğv edildi
}

moderation-revoked-some = Ləğv edildi: { $count }, alınmadı: { $failed }

moderation-revoke-failed = Ləğv etmək mümkün olmadı

moderation-banning = { $count } nəfər banlanır…

moderation-removing-progress = Çıxarılır: { $done }/{ $total }

moderation-removing-percent = { $percent }% — bitənə qədər bunu bağlamayın.

moderation-rotating = Açarlar yenilənir…

moderation-banned = { $count } nəfər banlandı, açarlar yeniləndi.

moderation-removed = { $count } nəfər çıxarıldı, açarlar yeniləndi.

moderation-removed-refused = { $count } nəfər çıxarıldı, açarlar yeniləndi. Rədd edilənlər: { $refused }.

moderation-rotated = Açarlar yeniləndi.

moderation-ban-failed = Banlamaq mümkün olmadı

moderation-ban-unrotated = Banlandı, amma açarlar YENİLƏNMƏDİ

moderation-ban-unrotated-text = { $count ->
    [one] { $count } hesab banlanıb və yaza bilmir. Amma hazırkı açar hələ ondadır və açarlar yenilənənə qədər mesajları OXUYA bilər. Tamamlamaq üçün “Açarları yenilə” seçin.
   *[other] { $count } hesab banlanıb və yaza bilmir. Amma hazırkı açar hələ onlardadır və açarlar yenilənənə qədər mesajları OXUYA bilərlər. Tamamlamaq üçün “Açarları yenilə” seçin.
}

moderation-remove-failed = Çıxarmanı tamamlamaq mümkün olmadı

moderation-no-data = Moderasiya məlumatı yoxdur.
