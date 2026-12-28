### az: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Yükləmə dayandı: { $server } { $seconds } saniyədir heç nə qəbul etmir (göndərilib: { $sent } / { $total } bayt)

core-upload-stalled-received-all-bytes = Yükləmə dayandı: { $server } bütün məlumatı aldı ({ $total } bayt), amma { $seconds } saniyə ərzində cavab vermədi

core-upload-request-failed = Yükləmə sorğusu alınmadı: { $error }

core-upload-no-upload-attempts-were = Yükləməyə heç cəhd edilmədi

core-upload-accepted-upload-but-blob = { $server } yükləməni qəbul etdi, amma faylı oradan götürmək olmur

core-upload-no-media-server-configured = Heç bir media serveri təyin edilməyib.

core-upload-accept-files = { $host } bu növ faylları qəbul etmir: { $kind }.

core-upload-refused-files-before = { $host } əvvəllər { $size } həcmində faylları qəbul etməyib.

core-upload-today-upload-allowance-used = { $host } serverində bugünkü yükləmə limitiniz ({ $limit }) bitib. İndiyədək yüklənib: { $used }. Limit UTC vaxtı ilə gecəyarısı yenilənir.

core-upload-today-s-upload-allowance-on-is = { $host } serverində bugünkü yükləmə limitiniz bitib. Limit UTC vaxtı ilə gecəyarısı yenilənir.

core-upload-storage-full-delete-some = { $host } serverindəki yeriniz dolub ({ $used } / { $limit }). Oradan bəzi faylları silin və ya başqa serverdən istifadə edin.

core-upload-storage-full = { $host } serverindəki yeriniz dolub.

core-upload-allows-files-up-account = { $host } serverində hesabınız üçün fayl həcmi limiti: { $limit }.

core-upload-accept-file-large = { $host } bu qədər böyük faylı qəbul etmir.

core-upload-accept-kind-file = { $host } bu növ faylı qəbul etmir.

core-upload-only-takes-uploads-from = { $host } yalnız tanıdığı Vector hesablarından fayl qəbul edir. { $detail }

core-upload-rate-limiting-try-again = { $host } sorğularınızı müvəqqəti məhdudlaşdırıb. { $seconds } saniyə sonra yenidən cəhd edin.

core-upload-is-rate-limiting-you-try-again = { $host } sorğularınızı müvəqqəti məhdudlaşdırıb. Bir azdan yenidən cəhd edin.

core-upload-out-space = { $host } serverində boş yer qalmayıb.

core-upload-blocked-file = { $host } bu faylı bloklayıb.

core-upload-vector-checking-time-relays = Vector vaxtı relelərinizlə tutuşdurur. Bir azdan yenidən cəhd edin.

core-upload-turn-decentralised-clock-settings = Ayarlarda “Mərkəzləşdirilməmiş saat” seçimini aktivləşdirin və ya cihazın saatını avtomatik yenilənməyə qoyun.

core-upload-rejected-upload-signature-timestamp = { $host } yükləmə imzasının vaxtını qəbul etmədi. Bu cihazın saatı səhv ola bilər.

core-upload-rejected-upload-authorization = { $host } yükləmə icazəsini qəbul etmədi ({ $detail }).

core-upload-hit-internal-error = { $host } serverində daxili xəta baş verdi.

core-upload-refused-vector-upload-signature = { $host } Vector-un yükləmə imzasını qəbul etmədi ({ $detail }).

core-upload-having-trouble-http = { $host } serverində problem var (HTTP { $status }).

core-upload-request-failed-short = Yükləmə sorğusu alınmadı

core-upload-cancelled = Yükləmə ləğv edildi

core-upload-stalled = Yükləmə dayandı

core-upload-stopped-accepting-file-mid = { $host } faylın qəbulunu yarımçıq dayandırdı.

core-upload-could-not-reached = { $host } serverinə qoşulmaq mümkün olmadı.

core-upload-altered-file-instead-storing = { $host } faylı olduğu kimi saxlamaq əvəzinə dəyişdirdi.

core-upload-no-media-server-is-configured-add = Heç bir media serveri təyin edilməyib. Ayarlar → Şəbəkə bölməsində əlavə edin.

core-upload-no-media-server-accepted = Heç bir media serveri faylı qəbul etmədi:

core-upload-i2p-only-media-servers = “Yalnız I2P” aktivdir, ona görə media serverləriniz söndürülüb.

core-upload-take-uploads-from-account = { $host } bu hesabdan fayl qəbul etmir.

core-upload-allows-files-up = { $host } serverində fayl həcmi limiti: { $bytes }.

core-upload-invalid-server-url = Server ünvanı yanlışdır: { $error }

core-upload-clock-slow = { $host } serverinə görə, bu cihazın saatı təxminən { $span } geri qalır. { $hint }

core-upload-clock-fast = { $host } serverinə görə, bu cihazın saatı təxminən { $span } irəlidədir. { $hint }

core-span-seconds = { $count ->
    [one] { $count } saniyə
   *[other] { $count } saniyə
}

core-span-minutes = { $count ->
    [one] { $count } dəqiqə
   *[other] { $count } dəqiqə
}

core-span-hours = { $count ->
    [one] { $count } saat
   *[other] { $count } saat
}

core-span-days = { $count ->
    [one] { $count } gün
   *[other] { $count } gün
}

core-media-server-url-cannot-empty = Ünvan boş ola bilməz

core-media-server-url-must-use-https = Ünvan https:// və ya http:// ilə başlamalıdır

core-media-server-url-must-include-host = Ünvanda serverin adı olmalıdır

core-media-server-invalid-url = Ünvan yanlışdır: { $error }

core-reaction-message-reached-reaction-limit = Bu mesaj reaksiya limitinə çatıb

core-reaction-used-all-new-reactions = Bu mesaja daha yeni reaksiya əlavə edə bilməzsiniz

core-call-calls-not-available = Zənglər əlçatan deyil

core-call-voice-available-platform-yet = Səsli rabitə bu platformada hələ yoxdur

core-call-not-available-platform = Bu platformada əlçatan deyil

core-call-not-valid-npub = npub düzgün deyil

core-call-leave-voice-channel-first = Əvvəlcə səs kanalından çıxın

core-call-already-call = Artıq zəngdəsiniz

core-call-no-incoming-call-accept = Qəbul ediləsi gələn zəng yoxdur

core-call-no-call = Zəng yoxdur

core-call-they-cannot-receive-video = Qarşı tərəf video qəbul edə bilmir

core-call-their-vector-cannot-play = Qarşı tərəfin Vector-u videonuzu göstərə bilmir. Daha yeni versiya bunu bacarır.

core-call-screen-recording-off-vector = Sistem ayarlarında Vector üçün ekranın yazılması söndürülüb

core-voice-not-call = Bu zəngdə deyilsiniz

core-voice-unavailable = Səsli rabitə əlçatan deyil: { $error }

core-voice-end-call-first = Əvvəlcə zəngi bitirin

core-voice-channel = Bu, səs kanalı deyil

core-voice-channel-key-hasn-arrived = Bu kanalın açarı hələ gəlməyib

core-voice-connect-channel = Bu kanala qoşula bilməzsiniz

core-voice-share-video-channel = Bu kanalda video paylaşa bilməzsiniz

core-voice-not-in-that-call = Həmin zəngdə deyilsiniz

core-voice-moderator-muted-call = Moderator bu zəngdə mikrofonunuzu söndürüb

core-voice-moderator-deafened-call = Moderator bu zəngdə səsinizi söndürüb

core-voice-video-ready-call-yet = Bu zəngdə video hələ hazır deyil

core-voice-they-share-video-here = Bu istifadəçi burada video paylaşa bilməz

core-voice-no-such-channel = Belə kanal yoxdur

core-preset-one-message = { $count ->
    [one] bir mesajda { $count } uyğunluq
   *[other] bir mesajda { $count } uyğunluq
}

core-preset-window = { $count ->
    [one] vaxt aralığında { $count } uyğunluq
   *[other] vaxt aralığında { $count } uyğunluq
}

core-preset-trips = İşə düşmə həddi: { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] Siyahıda { $count } söz var. * işarələri arasına almasanız, yalnız bütöv söz kimi axtarılır.
   *[other] Siyahıda { $count } söz var. * işarələri arasına almasanız, yalnız bütöv söz kimi axtarılır.
}

core-preset-link-domains = Link domenləri

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domen bloklanıb, alt domenləri də daxil olmaqla.
   *[other] { $count } domen bloklanıb, alt domenləri də daxil olmaqla.
}

core-preset-same-message-repeated = Eyni mesajın təkrarlanması

core-preset-one-account-posting-same = { $minutes ->
    [one] Bir hesab { $minutes } dəqiqə ərzində eyni şeyi dönə-dönə yazır. Böyük-kiçik hərf, durğu işarələri və rəqəmlər nəzərə alınmır, ona görə bunları dəyişmək kömək etmir.
   *[other] Bir hesab { $minutes } dəqiqə ərzində eyni şeyi dönə-dönə yazır. Böyük-kiçik hərf, durğu işarələri və rəqəmlər nəzərə alınmır, ona görə bunları dəyişmək kömək etmir.
}

core-preset-one-account-posting-the-same-thing = Bir hesab eyni şeyi dönə-dönə yazır. Böyük-kiçik hərf, durğu işarələri və rəqəmlər nəzərə alınmır, ona görə bunları dəyişmək kömək etmir.

core-preset-posting-too-fast = Çox sürətli yazmaq

core-preset-one-account-messages-counted = { $seconds ->
    [one] Bir hesabın istənilən { $seconds } saniyə ərzində yazdığı mesajların sayı. Nə yazdığının fərqi yoxdur.
   *[other] Bir hesabın istənilən { $seconds } saniyə ərzində yazdığı mesajların sayı. Nə yazdığının fərqi yoxdur.
}

core-preset-mass-tagging = Kütləvi qeyd etmə

core-preset-how-many-distinct-people = Bir mesajda neçə FƏRQLİ adamın qeyd edildiyi. Eyni adamı təkrar-təkrar qeyd etmək bir dəfə sayılır.

core-preset-many-accounts-one-line = Çoxlu hesab, eyni mətn

core-preset-more-separate-accounts-posting = Ən azı { $count } ayrı hesab eyni vaxtda eyni mətni yazır. Basqın məhz belə görünür.

core-preset-join-flood = Kütləvi qoşulma

core-preset-more-joins-within-minutes = { $minutes ->
    [one] { $minutes } dəqiqə ərzində qoşulanların sayı: { $count } və ya daha çox.
   *[other] { $minutes } dəqiqə ərzində qoşulanların sayı: { $count } və ya daha çox.
}

core-preset-new-account = Yeni hesab

core-preset-joined-less-than-hours = { $hours ->
    [one] Qoşulmasından { $hours } saat keçməyib.
   *[other] Qoşulmasından { $hours } saat keçməyib.
}

core-preset-barely-posted = Demək olar, heç yazmayıb

core-preset-posted-most = { $count ->
    [one] Ən çoxu { $count } mesaj yazıb.
   *[other] Ən çoxu { $count } mesaj yazıb.
}

core-preset-someone-posts-word-from = Kimsə siyahınızdakı sözlərdən birini yazır.

core-preset-words-catch = Axtarılan sözlər

core-preset-one-per-line-use = Hər sətirdə bir söz. Daha uzun sözlərin içində də axtarmaq üçün *söz* kimi yazın.

core-preset-someone-posts-link-domain = Kimsə siyahınızdakı domenə aparan link paylaşır.

core-preset-domains-block = Bloklanan domenlər

core-preset-one-per-line-matches = Hər sətirdə bir domen. Alt domenləri də əhatə edir.

core-preset-one-account-posting-same-thing-over-over = Bir hesab yarım saat ərzində eyni şeyi dönə-dönə yazır. Böyük-kiçik hərf, durğu işarələri və rəqəmlər nəzərə alınmır, ona görə bunları dəyişmək kömək etmir.

core-preset-one-message-naming-crowd = Bir mesajda çoxlu adam qeyd edilir. Fərqli adamlar sayılır: bir nəfəri iyirmi dəfə qeyd etmək bir adam deməkdir. Bezdiricidir, amma basqın deyil.

core-preset-one-account-posting-faster = Bir hesab insanın normal yaza biləcəyindən daha sürətli yazır, nə yazmasından asılı olmayaraq. Mətnini hər dəfə azca dəyişib fərqli göstərən spamçıları tutur.

core-preset-over-how-many-seconds = Neçə saniyə ərzində

core-preset-span-counts-within-10 = Sayılan vaxt aralığı. 10 qısa müddətli, 60 uzun müddətli axını tutur.

core-preset-separate-accounts-posting-same = Ayrı-ayrı hesablar eyni vaxtda eyni mətni yazır. Basqın məhz belə görünür.

core-preset-vector-defaults = Vector-un standart qaydası

core-preset-raid-detection-running-here = Basqınların aşkarlanması burada artıq işləyir. Bütün şərtləri oxumaq üçün açın və ya öz versiyanızı saxlayın.

core-preset-swarm-fresh-accounts-posting = Bir dəstə yeni hesab eyni mətni yazır

core-preset-built-anti-raid-policy = Basqına qarşı hazır qayda: basqınları qabaqcadan aşkarlayır və tez tədbir görməyiniz üçün şübhəlilərin siyahısı ilə sizi xəbərdar edir.

core-preset-what-these-rules-do = Bu şərtlər nə edir

core-preset-every-rule-runs-here = Burada işləyən bütün şərtlər, sırası ilə.

core-preset-how-much-takes-trip = Şərtin işə düşməsi üçün nə qədər uyğunluq lazımdır və nəticə nə dərəcədə etibarlıdır.

core-preset-scam-links = Fırıldaq linkləri

core-preset-blocks-link-shorteners-redirectors = Fırıldaqçıların arxasında gizləndiyi link qısaldanları və yönləndiriciləri bloklayır.

core-preset-claim-airdrop-bit-ly = Airdrop payınızı götürün: bit.ly/…

core-preset-only-catches-shorteners-bundled = Yalnız hazır siyahıdakı qısaldanları və əlavə etdiyiniz domenləri tutur.

core-preset-also-block-these-domains = Bu domenləri də blokla

core-preset-one-per-line-bundled = Hər sətirdə bir domen. Hazır qısaldan siyahısı həmişə daxildir.

core-preset-never-flag-these-domains = Bu domenlərə heç vaxt toxunma

core-preset-own-links-docs-anything = Öz linkləriniz, sənədləriniz, güvəndiyiniz hər şey.

core-preset-no-spam = Spama yox

core-preset-same-message-over-over = Bir və ya bir neçə hesabdan dönə-dönə gələn eyni mesaj.

core-preset-same-pitch-twelve-times = Eyni reklam, on iki dəfə

core-preset-counts-shapes-not-words = Sözlərə yox, quruluşa baxır: hərfləri, durğu işarələrini və ya rəqəmləri dəyişmək spamçıya kömək etmir.

core-preset-word-filter = Söz filtri

core-preset-any-list-words-choose = Seçdiyiniz istənilən sözlər. Ayrı-ayrı kanalları istisna edə bilərsiniz.

core-preset-spoilers-slurs-scam-phrase = Spoylerlər, təhqirlər və ya fırıldaqçı ifadələri

core-preset-whole-words-default-filtering = Standart halda bütöv sözlər axtarılır: “nar” filtri “narıncı” sözünə toxunmur.

core-preset-allowed-these-channels = Bu kanallarda icazəlidir

core-preset-filter-ignores-these-channels = Filtr bu kanallara ümumiyyətlə baxmır.

core-preset-mass-tagging-name = Kütləvi qeyd etmə

core-preset-one-message-names-crowd = Bir nəfəri yox, çoxlu adamı qeyd edən mesaj.

core-preset-post-tagging-twelve-people = Eyni anda on iki nəfəri qeyd edən mesaj

core-preset-counts-distinct-people-per = Hər mesajdakı fərqli adamları sayır: bir nəfəri iyirmi dəfə qeyd etmək bir adam sayılır, çünki elədir.

core-preset-announcement-channels-where-tagging = Hamını qeyd etməyin normal olduğu elan kanalları.

core-preset-rate-limit = Sürət limiti

core-preset-too-many-messages-too = Bir hesabdan qısa müddətdə həddən çox mesaj, nə yazılmasından asılı olmayaraq.

core-preset-twelve-messages-ten-seconds = On saniyədə on iki mesaj

core-preset-counts-messages-not-content = Məzmunu yox, mesajları sayır. Canlı kanalda sürətli yazan biri də bu həddi keçə bilər, ona görə aktivləşdirməzdən əvvəl önizləməyə baxın.

core-preset-start-from-scratch = Sıfırdan başla

core-preset-empty-policy-name-add = Boş qayda. Ad verin, istədiyiniz şərtləri əlavə edin, işə salmazdan əvvəl önizləməyə baxın.

core-preset-whatever-community-actually-needs = Bu icmaya həqiqətən nə lazımdırsa

core-preset-policy-no-rules-catches = Şərti olmayan qayda heç nə tutmur, önizləmə də bunu göstərəcək.

core-preset-policy-name = Qaydanın adı

core-preset-what-will-see-list = Siyahıda bu ad görünəcək.

core-preset-add-many-like-any = İstədiyiniz qədər əlavə edin. Hər biri təkbaşına kifayət edir.

core-preset-these-channels-ignored-entirely = Bu kanallar tamamilə nəzərdən kənarda qalır.

core-preset-new-policy = Yeni qayda

core-preset-words = Sözlər

core-preset-patterns = Şablonlar

core-preset-rules = Şərtlər

core-preset-expressions = { $count ->
    [one] Hər mesaj { $count } ifadə ilə yoxlanılır.
   *[other] Hər mesaj { $count } ifadə ilə yoxlanılır.
}

core-preset-hits = { $count ->
    [one] { $count } uyğunluq
   *[other] { $count } uyğunluq
}

core-preset-then = { $first }, sonra { $next }

core-policy-posted-same-message-other = { $count ->
    [one] Daha { $count } üzvlə eyni mesajı yazıb — “{ $quoted }”
   *[other] Daha { $count } üzvlə eyni mesajı yazıb — “{ $quoted }”
}

core-policy-joined-burst = Kütləvi qoşulma zamanı gəlib ({ $count } nəfər)

core-policy-barely-posted = Demək olar, heç yazmayıb

core-policy-repeated-one-message-times = { $count ->
    [one] Bir mesajı { $count } dəfə təkrarlayıb
   *[other] Bir mesajı { $count } dəfə təkrarlayıb
}

core-policy-posted-flagged-link = { $count ->
    [one] { $count } şübhəli link paylaşıb
   *[other] { $count } şübhəli link paylaşıb
}

core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } şübhəli link paylaşıb: { $domains }
   *[other] { $count } şübhəli link paylaşıb: { $domains }
}

core-policy-used-time = { $count ->
    [one] İşlədib: { $name } ({ $count } dəfə)
   *[other] İşlədib: { $name } ({ $count } dəfə)
}

core-policy-matched-rule = Uyğun gələn şərt: { $rule }

core-policy-long-standing-member = Köhnə üzv

core-policy-sent-messages = { $count ->
    [one] { $seconds } saniyəyə { $count } mesaj göndərib
   *[other] { $seconds } saniyəyə { $count } mesaj göndərib
}

core-raid-community-owner = İcmanın sahibi

core-raid-holds-role = Rolu var

core-raid-posted-same-message-other = { $count ->
    [one] Daha { $count } üzvlə eyni mesajı yazıb
   *[other] Daha { $count } üzvlə eyni mesajı yazıb
}

core-raid-joined-last-24h = Son 24 saatda qoşulub

core-raid-never-posted = Heç vaxt yazmayıb

core-raid-only-message = { $count ->
    [one] Cəmi { $count } mesaj
   *[other] Cəmi { $count } mesaj
}

core-raid-repeats-one-message = Eyni mesajı təkrarlayır

core-raid-long-standing-active-member = Köhnə və fəal üzv

core-raid-varied-conversation-history = Müxtəlif söhbətlərdə iştirak edib

core-community-svg-supported-community-icons = İcma ikonu və banneri üçün SVG dəstəklənmir

core-community-relay-stopped-answering = Rele cavab verməyi dayandırdı

core-community-still-connecting-wait-moment = { $network } hələ qoşulur. Bir az gözləyib yenidən cəhd edin.

core-community-none-community-relays-reachable = Bu icmanın relelərindən heç birinə { $network } üzərindən çatmaq olmur.

core-community-no-relay-accepted-event = Heç bir rele dəyişikliyi qəbul etmədi

core-community-no-relay-accepted-the-event-within = { $seconds } saniyə ərzində heç bir rele dəyişikliyi qəbul etmədi

core-community-only-community-staff-hold = Bu icmanın yazma açarı yalnız icma komandasındadır. Admindən xahiş edin ki, sizi yenidən təyin etsin

core-community-already-invite-link-labeled = “{ $label }” adlı dəvət linkiniz artıq var. Başqa ad seçin.

core-community-needs-permission = { $action }: bunun üçün “{ $permission }” icazəsi lazımdır

core-community-category-needs-name = Kateqoriyanın adı olmalıdır

core-community-holds-most-categories = Bir icmada ən çoxu { $max } kateqoriya ola bilər

core-community-no-room-another-category = Yeni kateqoriya üçün yer yoxdur

core-community-no-room-between-those = Bu kateqoriyaların arasında yer yoxdur

core-community-no-room-between-those-channels = Bu kanalların arasında yer yoxdur

core-community-category-sets-own-permissions = Bu kateqoriyanın öz icazələri var, ona görə orada kanal yerləşdirmək üçün “Rolları idarə etmək” icazəniz olmalıdır

core-community-duplicate-private-channel-read = Oxuya bilmədiyiniz gizli kanalın surətini çıxara bilməzsiniz

core-community-channel-permissions-set-above = Bu kanalda rollarınızdan yuxarı səviyyədə təyin edilmiş icazələr var, ona görə onun surətini yalnız sizdən yuxarı rolu olan biri çıxara bilər

core-community-channel-made-but-not = Kanal yaradıldı, amma hər şey köçürülmədi: { $error }

core-community-no-room-order-these = Bunları sıralamaq üçün yer yoxdur

core-community-making-channel-private-needs = Kanalı gizli etmək üçün icma yeni rollara keçməlidir

core-community-only-edit-private-channel = Yalnız oxuya bildiyiniz gizli kanalı redaktə edə bilərsiniz
core-community-turn-view-channel-back = Bu kanalı açıq etməzdən əvvəl “Kanala baxmaq” icazəsini hamı üçün yenidən yandırın

core-community-channel-public-every-member = Kanal açıqdır, bütün üzvlər onsuz da oxuyur

core-community-channel-is-public-every-member-already = Kanal açıqdır, bütün üzvlər onsuz da oxuyur

core-community-not-authorized-manage-channel = Bu kanala girişi idarə etmək icazəniz yoxdur

core-community-channel-no-permission-less = Bu kanalda yalnız giriş verən, başqa icazəsi olmayan rol yoxdur

core-community-channel-public-there-no = Kanal açıqdır, geri alınası giriş yoxdur

core-community-owner-supreme-cannot-removed = İcmanın sahibi ən yüksək səlahiyyətə malikdir və çıxarıla bilməz

core-community-channel-access-role-not = Bu kanalın giriş rolu hələ hazır deyil. Relelər icmanın idarəetmə məlumatlarını verəndə yenidən cəhd edin

core-community-we-hold-no-key = Bu kanalın açarı sizdə yoxdur, ona görə onu yeniləmək olmur

core-community-roster-read-whole-no = Rol məlumatları tam oxunmadı, ona görə hələ heç bir kanalın açarı yenilənmədi

core-community-the-roster-couldn-t-be-read = Rol məlumatları tam oxunmadı, ona görə hələ heç bir kanalın açarı yenilənmədi. Növbəti sinxronlaşdırmada yenidən cəhd ediləcək

core-community-too-many-invite-links = Sinxronlaşdırmaq üçün dəvət linkləri həddən çoxdur. Əvvəlcə bəzilərini ləğv edin və ya vaxtlarının bitməsini gözləyin

core-community-private-channel-key-not = Bu gizli kanalın açarı hələ gəlməyib

core-community-copy-invite-list-read = Dəvət siyahınızın bir nüsxəsi oxunmadı, ona görə üzərinə yazılmır: { $error }

core-community-channel-pins-sealed-under = Bu kanalın sancaqlanmış mesajları sizdə olmayan açarla şifrələnib. Yeni mesaj sancaqlasanız, onlar silinər

core-community-channel-already-holds-pins = Bu kanalda artıq { $max } sancaqlanmış mesaj var. Əvvəlcə birini sancaqdan çıxarın
core-dm-already-holds-pins = Bu çatda artıq { $max } sancaqlanmış mesaj var. Əvvəlcə birini sancaqdan çıxarın.

core-community-message-not-found-device = Mesaj bu cihazın tarixçəsində tapılmadı

core-community-message-wrap-no-longer = Bu mesaj artıq icmanın relelərində yoxdur

core-community-message-from-key-epoch = Bu mesaj artıq bu cihazda olmayan köhnə kanal açarı ilə şifrələnib

core-community-message-seal-form-cannot = Bu mesajın şifrələnmə növü sancaqlamağa imkan vermir

core-community-message-proof-did-not = Bu mesajın həqiqiliyi təsdiqlənmədi

core-community-message-from-root-epoch = Bu mesaj artıq bu cihazda olmayan köhnə icma açarı ilə şifrələnib

core-community-no-invite-list-found = Ləğv ediləsi dəvət siyahısı tapılmadı

core-community-control-plane-read-whole = İcmanın idarəetmə məlumatları tam oxunmadı

core-community-invite-expired = Bu dəvətin vaxtı bitib

core-community-invite-link-been-revoked = Bu dəvət linki ləğv edilib

core-community-invite-bundle-not-found = Dəvət relelərdə tapılmadı

core-community-timed-out-here-until = Burada sizə taymaut verilib. Bitmə vaxtı: { $time }

core-community-not-authorized-kick-member = Bu üzvü çıxarmaq icazəniz yoxdur

core-community-only-time-out-members = Yalnız sizdən aşağı rolu olan üzvlərə taymaut verə bilərsiniz. Bunun üçün “Üzvlərə taymaut vermək” icazəsi lazımdır

core-community-nickname-hold-line-breaks = Ləqəbdə sətir keçidi və idarəetmə simvolları ola bilməz

core-community-nickname-most-characters = Ləqəb ən çoxu { $max } simvol ola bilər

core-community-change-nickname-here = Burada ləqəbinizi dəyişə bilməzsiniz

core-community-only-change-nicknames-members = Yalnız sizdən aşağı rolu olan üzvlərin ləqəbini dəyişə bilərsiniz. Bunun üçün “Ləqəbləri idarə etmək” icazəsi lazımdır

core-community-do-not-outrank-member = Rolunuz bu üzvün rolundan yuxarı deyil

core-community-rescuing-stranded-members-requires = Kənarda qalmış üzvləri geri qaytarmaq üçün açarları yeniləmək səlahiyyəti lazımdır (icmanın sahibi və ya “Üzvləri banlamaq” icazəsi)

core-community-rescue-requires-split-community = Üzvləri yalnız parçalanmış icmada geri qaytarmaq olar (idarəetmə açarı yoxdur)

core-community-dissolved-accepts-no-new = Bu icma ləğv edilib və yeni moderasiya əməliyyatlarını qəbul etmir

core-community-hide-message-channel = Bu kanalda həmin mesajı gizlədə bilməzsiniz

core-community-hide-system-channel = Bu kanalda sistem mesajlarını gizlədə bilməzsiniz

core-community-only-owner-dissolve-community = İcmanı yalnız sahibi ləğv edə bilər

core-community-been-dissolved-cannot-founded = Bu icma ləğv edilib, onu yenidən qurmaq olmaz

core-community-founding-requires-ban-permission = Yenidən qurmaq üçün “Üzvləri banlamaq” icazəsi lazımdır və rolunuz çıxarılan bütün üzvlərin rolundan yuxarı olmalıdır

core-community-control-plane-too-deep = İcmanın idarəetmə məlumatları hazırda tam oxunmaq üçün çox böyükdür. Heç bir üzv kənarda qalmasın deyə yenidənqurma dayandırıldı.

core-community-do-member = Bu üzvlə bunu edə bilməzsiniz

core-community-move-them-voice-channel = Səs kanalına köçür

core-community-banned-from-community = Bu icmada banlanmısınız

core-community-fragment-would-not-open = Məlumatın bir hissəsi açılmadı və bu, ən yeni nüsxə ola bilər, ona görə heç nə yazılmadı

core-community-no-relay-we-write = Yazdığımız relelərdən heç biri oxuma sorğusuna cavab vermədi

core-community-hold-fragments-refusing-rewrite = Məlumatın yalnız bir hissəsi var ({ $count } / { $total }). Tam oxunmamış məlumatın üzərinə yazılmır

core-community-tombstone-published-but-relays = İcmanın ləğvi barədə qeyd göndərildi, amma relelərdə görünmür

core-community-admin-rights-synced-device = Admin hüquqlarınız bu cihazda hələ sinxronlaşmayıb. İcmanı yenidən açıb təkrar cəhd edin

core-community-founded-mid-action-epoch = Əməliyyat zamanı icma yenidən quruldu (açar dövrü: { $old } -> { $new }). Yenidən cəhd edin

core-community-hold-community-staff-write = Bu icmanın komanda açarı sizdə yoxdur, ona görə hələ heç kimi komandaya təyin edə bilməzsiniz

core-community-held-staff-write-key = Bu icmanın sizdəki komanda açarı zədələnib. Kimisə komandaya təyin etməzdən əvvəl yenidən sinxronlaşdırın

core-community-only-community-owner-grant = @admin rolunu yalnız icmanın sahibi verə bilər

core-community-only-community-owner-revoke = @admin rolunu yalnız icmanın sahibi geri ala bilər

core-community-managing-roles-needs-manage = Rolları idarə etmək üçün “Rolları idarə etmək” icazəsi lazımdır

core-community-role-current-state-could = Bu rolun hazırkı vəziyyətini almaq mümkün olmadı. Relelər icmanın idarəetmə məlumatlarını verəndə yenidən cəhd edin

core-community-holds-most-roles = Bir icmada ən çoxu { $max } rol ola bilər

core-community-there-no-room-beneath = Rolunuzdan aşağıda yeni rol üçün yer yoxdur. Əvvəlcə rolların sırasını dəyişin

core-community-give-role-permissions-hold = Özünüzdə olmayan icazələri rola verə bilməzsiniz

core-community-only-edit-roles-beneath = Yalnız öz rolunuzdan aşağıdakı rolları redaktə edə bilərsiniz

core-community-role-channel-changed-once = Rol yaradıldıqdan sonra onun kanalını dəyişmək olmur

core-community-move-permissions-hold = “{ $role }” rolunun yerini dəyişə bilməzsiniz: onda sizdə olmayan icazələr var

core-community-still-uses-legacy-roster = Bu icma hələ köhnə rol sistemindən istifadə edir

core-community-roles-read-try-again = İcmanın rolları oxunmadı. Yenidən cəhd edin

core-community-no-room-left-bottom = Aşağıda yer qalmayıb. Əvvəlcə rolların sırasını dəyişin

core-community-only-move-roles-beneath = Yalnız öz rolunuzdan aşağıdakı rolların yerini dəyişə və onları yalnız rolunuzdan aşağıya keçirə bilərsiniz

core-community-no-room-between-those-roles-move = Bu rolların arasında yer yoxdur. Əvvəlcə qonşu rolun yerini dəyişin

core-community-moving-there-would-take = “{ $role }” rolunu ora keçirsəniz, onu geri verə bilməyəcəyiniz üzvlər itirəcək

core-community-only-delete-roles-beneath = Yalnız öz rolunuzdan aşağıdakı rolları silə bilərsiniz

core-community-give-everyone-permissions-hold = Özünüzdə olmayan icazələri hamıya verə bilməzsiniz

core-community-only-channel-permissions-set = Kanal üzrə yalnız kanal icazələrini təyin etmək olar

core-community-no-such-channel-category = Belə kanal və ya kateqoriya yoxdur

core-community-owner-holds-every-permission = İcma sahibinin hər yerdə bütün icazələri var

core-community-only-set-permissions-hold = Yalnız özünüzdə olan icazələri təyin edə bilərsiniz və yalnız sizdən aşağıdakı rollar və üzvlər üçün

core-community-syncing-swaps-permissions-set = Sinxronlaşdırma sizin təyin edə bilmədiyiniz icazələri dəyişir. Bunu edə bilən birindən xahiş edin

core-community-change-who-see-private = Bu gizli kanalı kimin görə biləcəyini dəyişə bilməzsiniz: özünüzün ona girişi yoxdur.

core-community-device-hold-channel-key = Bu cihazda həmin kanalın açarı yoxdur

core-community-active-signer-account = Aktiv imzalayıcı bu hesaba aid deyil

core-community-roster-read-whole-no-key-delivered = Rol məlumatları tam oxunmadı, heç bir açar göndərilmədi

core-community-only-owner-moves-community = İcmanı yeni rollara yalnız sahibi keçirə bilər

core-community-already-uses-new-roles = Bu icma artıq yeni rollardan istifadə edir

core-community-moves-new-roles-most = Yeni rollara keçmək üçün icmada ən çoxu { $max } kanal ola bilər

core-community-too-many-roles-carry = Köçürmək üçün rollar həddən çoxdur

core-community-the-control-plane-couldn-t-be = İcmanın idarəetmə məlumatları tam oxunmadı, heç nə dəyişdirilmədi

core-community-member-holds-permissions-their = Bu üzvdə sizdə olmayan icazələr var, ona görə onun qərarlarını saxlamaq olmur. Həmin icazələri olan birindən xahiş edin

core-community-member-decided-more-than = Bu üzvün qərarları bir qeydə sığmayacaq qədər çoxdur, heç nə dəyişdirilmədi

core-community-member-earlier-record-being = Relelər bu üzvün əvvəlki qeydini vermir, heç nə dəyişdirilmədi. Bir azdan yenidən cəhd edin

core-community-only-owner-sets-owner = İcma sahibinin rollarını yalnız özü təyin edə bilər

core-community-owner-holds-roles-only = İcma sahibinin yalnız yeni rol sistemində rolu ola bilər

core-community-only-change-roles-members = Yalnız sizdən aşağı rolu olan üzvlərin rollarını dəyişə bilərsiniz

core-community-grant-beneath-own-role = “{ $role }” rolunu verə bilməzsiniz: o, sizin rolunuzdan aşağı deyil

core-community-remove-beneath-own-role = “{ $role }” rolunu geri ala bilməzsiniz: o, sizin rolunuzdan aşağı deyil

core-community-member-holds-most-roles = Bir üzvün ən çoxu { $max } rolu ola bilər

core-community-give-opens-access-someone = Bunu verə bilməzsiniz: { $what }. Üzv sizin girişiniz olmayan yerə giriş əldə edər: { $channels }. Bunu girişi olan biri etməlidir və ya əvvəlcə özünüz giriş almalısınız.

core-community-member-current-grant-could = Bu üzvün hazırkı rollarını almaq mümkün olmadı. Relelər icmanın idarəetmə məlumatlarını verəndə yenidən cəhd edin

core-community-editing-banlist-needs-ban = Ban siyahısını dəyişmək üçün “Üzvləri banlamaq” icazəsi lazımdır

core-community-you-do-not-outrank-a-member = Banlamaq istədiyiniz üzvlərdən birinin rolu sizinkindən aşağı deyil

core-community-private-channel-details-sealed = Bu gizli kanalın məlumatları bu cihazda olmayan açarla şifrələnib

core-community-history-read-full-try = Bu icmanın tarixçəsi tam oxunmadı. Bir azdan yenidən cəhd edin

core-move-relay-address = Bu, rele ünvanı deyil: { $address }

core-move-community-needs-least-one = İcmanın ən azı bir relesi olmalıdır

core-move-community-lists-most-relays = Bir icmada ən çoxu { $max } rele göstərilə bilər

core-move-answer = { $relay } cavab vermədi

core-move-account-changed-during-move = Köçürmə zamanı hesab dəyişdi

core-move-accept-which-concord-community = { $relay } Concord icmasına lazım olan bir şeyi qəbul etmir: { $what }. Ona görə heç nə dəyişdirilmədi. Relenin cavabı: { $error }

core-move-rate-limiting-check-relay = Yoxlama zamanı rele sorğuları məhdudlaşdırırdı. Yüklənəndə qəbul etdiyini itirən rele sıx vaxtlarda bu icmanın mesajlarını da itirər.

core-move-said-saved-test-but = { $relay } sınaq məlumatını saxladığını bildirdi, amma onu geri vermir: { $what }. Ona görə heç nə dəyişdirilmədi.{ $load }

core-move-only-reached-over-device = { $relay } relesinə yalnız { $kind } üzərindən çatmaq olur, bu cihazda isə { $kind } hazırda işləmir. Ona görə rele yoxlanmadı və heç nə dəyişdirilmədi.

core-move-checking = Yoxlanılır: { $relay }

core-move-checking-relays = { $count ->
    [one] { $count } rele yoxlanılır
   *[other] { $count } rele yoxlanılır
}

core-move-copying-message-history-far = Mesaj tarixçəsi köçürülür (indiyədək { $count })

core-move-refused-some-message-history = { $relay } mesaj tarixçəsinin bir hissəsini qəbul etmədi ({ $error })

core-move-catching-up-anything-posted = Bu arada yazılanlar köçürülür

core-move-channel-histories-read-whole = { $count ->
    [one] { $count } kanalın tarixçəsi köhnə relelərdən tam oxunmadı, ona görə bəzi köhnə mesajlar yeni relelərdə olmaya bilər
   *[other] { $count } kanalın tarixçəsi köhnə relelərdən tam oxunmadı, ona görə bəzi köhnə mesajlar yeni relelərdə olmaya bilər
}

core-move-reading-community-from-relays = İcma öz relelərindən oxunur

core-move-none-relays-could-read = Relelərindən heç birini oxumaq mümkün olmadı

core-move-read-end = { $relay } axıra qədər oxunmadı

core-move-read-whole = Tam oxumaq mümkün olmadı

core-move-community-rules-read-full = Bu icmanın qaydaları tam oxunmadı ({ $error }), ona görə heç nə dəyişdirilmədi.

core-move-parts-community-history-read = { $count ->
    [one] İcma tarixçəsinin { $count } hissəsi köhnə relelərdən tam oxunmadı
   *[other] İcma tarixçəsinin { $count } hissəsi köhnə relelərdən tam oxunmadı
}

core-move-copying-community-structure = İcmanın strukturu köçürülür

core-move-accept-all-community-events = { $relay } icmanın bütün məlumatlarını qəbul etmədi, ona görə heç nə dəyişdirilmədi. Relenin cavabı: { $error }

core-move-confirming-holds = Məlumatların saxlandığı yoxlanılır: { $relay }

core-move-accepted-community-events-but = { $relay } icmanın məlumatlarını qəbul etdi, amma hamısını geri vermir. Ona görə heç nə dəyişdirilmədi.

core-move-announcing-move = Köçürmə elan edilir

core-move-community-no-longer-held = Bu icma artıq bu cihazda yoxdur

core-move-community-relays-changed-while = Köçürmə gedərkən icmanın releləri dəyişdi, ona görə heç nə elan edilmədi. Yenidən cəhd edin

core-move-none-current-relays-took = Hazırkı relelərdən heç biri elanı qəbul etmədi. Üzvlər köçürmədən xəbər tuta bilməzdi, ona görə heç nə dəyişdirilmədi ({ $error })

core-move-take-announcement = { $relay } elanı qəbul etmədi ({ $error })

core-move-updating-community-list = İcma siyahınız yenilənir

core-channel-join-calls-channel = Bu kanalda zənglərə qoşula bilməzsiniz

core-channel-only-channel-writers-post = Burada yalnız bu kanalda yazmaq icazəsi olanlar yaza bilər

core-crypto-account-changed-before-write = Yazma başlamazdan əvvəl hesab dəyişdi və açarı yenidən kilidləndi

core-crypto-decryption-failed-wrong-key = Şifrəni açmaq mümkün olmadı (açar səhvdir və ya məlumat zədələnib)

core-crypto-account-key-derivation-from = Bu hesabın açarı Vector-un daha yeni versiyası ilə qorunub. Kilidini açmaq üçün Vector-u yeniləyin

core-crypto-account-key-derivation-record = Bu hesabın açar məlumatları zədələnib

core-crypto-account-encryption-changed-while = Kilid açılarkən bu hesabın şifrələməsi dəyişdi. PIN kodunuzu yenidən daxil edin

core-crypto-incorrect-password = Parol səhvdir

core-crypto-encryption-failed = Şifrələmə alınmadı: { $error }

core-crypto-file-too-large-encrypt = Fayl bir qoşma kimi şifrələnmək üçün çox böyükdür (64 GiB-dan çox)

core-crypto-refusing-download-name-outside = Endirilən faylın adı endirmələr qovluğundan kənara aparır, ona görə qəbul edilmədi

core-crypto-file-changed-while-being = Fayl göndərilərkən dəyişdi. Göndərmək üçün onu yenidən əlavə edin.

core-delete-account-changed-before-deletion = Silmə imzalanmazdan əvvəl hesab dəyişdi

core-emoji-pack-not-found-any = Paket heç bir reledə tapılmadı

core-emoji-equip-most-packs-remove = Ən çoxu { $max } paket istifadə edə bilərsiniz. Yenisini əlavə etmək üçün birini çıxarın.

core-emoji-pack-hold-most-emojis = Bir paketdə ən çoxu { $max } emoji ola bilər.

core-emoji-cannot-delete-pack-own = Sizə aid olmayan paketi silə bilməzsiniz

core-emoji-account-swapped-during-reorder = Sıra dəyişdirilərkən hesab dəyişdi, əməliyyat dayandırıldı

core-send-too-large-send-once = Göndərmək üçün çox böyükdür: şifrələnmiş həcmi { $size }, relelər isə ən çoxu 64 KB qəbul edir

core-send-read-file = Faylı oxumaq mümkün olmadı: { $error }

core-send-upload-failed = Yükləmək mümkün olmadı:

core-send-upload-failed-error = Yükləmək mümkün olmadı: { $error }

core-send-no-relay-accepted-message = Heç bir rele mesajı qəbul etmədi.

core-send-failed-send-dm-after = Şəxsi mesaj { $max } cəhddən sonra da göndərilmədi (heç bir rele qəbul etmədi)

core-send-invalid-npub = npub düzgün deyil: { $error }

core-i2p-service-port-i2p-sam = { $port } portundakı xidmət I2P SAM körpüsü deyil.

core-i2p-sam-port = SAM { $version }, port { $port }

core-i2p-not-answering = Cavab vermir

core-i2p-building = Qurulur… { $seconds } san

core-i2p-off-i2p-only = Söndürülüb (“Yalnız I2P”)

core-i2p-no-outproxy-answering = Heç bir çıxış proksisi cavab vermir

core-i2p-through = { $name } üzərindən

core-i2p-not-used-yet = Hələ istifadə olunmayıb

core-i2p-reach-i2p-router-127 = I2P ruterinizə qoşulmaq olmur: 127.0.0.1:{ $port }.

core-i2p-router-open-session = Ruteriniz sessiya aça bilmədi: { $error }

core-i2p-lost-i2p-session-reconnecting = I2P sessiyası kəsildi. Yenidən qoşulur.

core-i2p-refused-port = { $port } portu rədd edildi ({ $code })

core-i2p-busy = Məşğuldur ({ $code })

core-i2p-router-closed-session = Ruter sessiyanı bağladı

core-i2p-router-closed-connection = Ruter bağlantını kəsdi

core-i2p-no-router-answered-port = { $port } portunda heç bir ruter cavab vermədi

core-i2p-found-router-sam = Ruter tapıldı. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Bu portda heç bir ruter cavab vermədi.

core-i2p-port-sam-bridge = Bu portda SAM körpüsü yoxdur.

core-i2p-router-asks-sam-username = Ruteriniz SAM istifadəçi adı və parolu istəyir.

core-i2p-router-turned-down-sam = Ruteriniz SAM istifadəçi adını və ya parolunu qəbul etmədi.

core-i2p-router-sam-too-old = Ruterinizin SAM versiyası çox köhnədir. Vector üçün 3.2 və ya daha yenisi lazımdır.

core-i2p-router-speaks-sam-vector = Ruterinizin SAM versiyası: { $version }. Vector üçün 3.2 və ya daha yenisi lazımdır.

core-i2p-looking = Axtarılır…

core-i2p-tunnels = Tunellər

core-i2p-ready = Hazırdır

core-i2p-waiting = Gözləyir…

core-image-svg-images-supported-use = SVG şəkillər dəstəklənmir. PNG, JPEG, GIF və ya WebP istifadə edin

core-image-not-image-vector-read = Vector bu şəkli oxuya bilmir (PNG, JPEG, GIF və ya WebP olmalıdır)

core-image-read-strip-metadata = Şəkil oxunmadı, ona görə metaməlumatlarını silmək mümkün olmadı ({ $format })

core-image-x-too-many-pixels = Şəklin ölçüsü { $width }x{ $height }: yenidən kodlaşdırmaq üçün piksel sayı həddən çoxdur

core-image-brought-under-kb = Bu şəkli { $size } KB həcminə qədər kiçiltmək olmur

core-image-gif-declares-x-canvas = Bu GIF-in ölçüsü { $width }x{ $height }. Ən çoxu 4096x4096 ola bilər

core-inbox-i2p-only-their-inbox = “Yalnız I2P” aktivdir, ona görə qarşı tərəfin gələnlər releləri söndürülüb.

core-inbox-their-inbox-relays-only = Qarşı tərəfin gələnlər relelərinə yalnız { $network } üzərindən çatmaq olur.

core-inbox-none-their-inbox-relays = Bu şəbəkədə qarşı tərəfin gələnlər relelərindən heç birinə çatmaq olmur.

core-inbox-i2p-only-vector-find = “Yalnız I2P” aktivdir, ona görə Vector qarşı tərəfin gələnlər relelərini tapa bilmir.

core-inbox-vector-find-their-inbox = Vector bu şəbəkədə qarşı tərəfin gələnlər relelərini tapa bilmir.

core-app-dms-no-per-message = Şəxsi söhbətlərdə ayrı-ayrı mesajlara silinmə vaxtı qoymaq olmur

core-app-only-own-author-withdraw = Reaksiyanı yalnız onu bildirən geri götürə bilər

core-app-empty-image-file = Şəkil faylı boşdur

core-app-no-blossom-servers-configured = Heç bir Blossom serveri təyin edilməyib

core-app-not-vector-invite-link = Bu, Vector dəvət linki deyil

core-app-community-been-dissolved-invite = Bu icma ləğv edilib, dəvət silindi

core-app-npub-hex-pubkey = Bu, npub və ya hex açıq açarı deyil: { $bot }

core-app-empty-file = Fayl boşdur

core-app-community-been-dissolved = Bu icma ləğv edilib

core-app-reacted-message-not-found = Reaksiya bildirilən mesaj tapılmadı

core-app-message-not-found-already = Mesaj tapılmadı (bəlkə artıq silinib?)

core-app-no-such-channel-community = Bu icmada belə kanal yoxdur

core-app-private-channel-no-key = Bu gizli kanalın hələ açarı yoxdur (yeni açar gözlənilir)

core-app-moderation-tools-require-concord = Moderasiya alətləri yalnız Concord v2 icmalarında işləyir

core-app-policies-require-concord-v2 = Qaydalar yalnız Concord v2 icmalarında işləyir

core-app-policy-exceeds-maximum-document = Qayda icazə verilən həcmdən böyükdür

core-app-none-relays-answered = Relelərinizdən heç biri cavab vermədi

core-app-founding-requires-concord-v2 = Yalnız Concord v2 icmasını yenidən qurmaq olar

core-app-kicking-requires-concord-v2 = Üzvləri yalnız Concord v2 icmalarından çıxarmaq olar

core-app-pins-only-available-concord = Mesajları yalnız Concord v2 icmalarında sancaqlamaq olar

core-app-message-not-pinned = Bu mesaj sancaqlanmayıb

core-app-pin-carries-no-attachment = Bu sancaqlanmış mesajda qoşma yoxdur

core-app-roles-need-concord-v2 = Rollar yalnız Concord v2 icmalarında var

core-app-new-roles-channel-access = Yeni rol sistemində kanala giriş kanalın özündə təyin edilir

core-app-needs-concord-v2-community = Bunun üçün Concord v2 icması lazımdır

core-app-rescuing-requires-concord-v2 = Üzvləri yalnız Concord v2 icmalarında geri qaytarmaq olar

core-app-community-image-url-refused = İcma şəklinin ünvanı qəbul edilmədi: { $error }

core-app-community-image-too-large = İcma şəkli çox böyükdür

core-app-community-image-failed-integrity = İcma şəkli bütövlük yoxlamasından keçmədi

core-app-relay-address = Bu, rele ünvanı deyil: { $relay }

core-app-voice-relay-https-address = { $relay }: səs relesinin ünvanı https:// ilə başlamalıdır

core-app-most-voice-relays = Ən çoxu { $max } səs relesi ola bilər

core-app-join-leave-messages-go = Qoşulma və ayrılma mesajları yalnız söhbət kanalına göndərilə bilər

core-app-new-members-start-public = Yeni üzvlər açıq mətn və ya forum kanalından başlamalıdır

core-app-send-uncompressed-share = { $error }. Olduğu kimi paylaşmaq üçün sıxmadan göndərin

core-app-invalid-nsec = nsec düzgün deyil: { $error }

core-media-file-changed-while-being = Fayl köçürülərkən dəyişdi

core-media-keep-file = Faylı saxlamaq mümkün olmadı: { $error }

core-net-only-http-urls-allowed = Yalnız HTTP(S) ünvanlarına icazə verilir

core-net-private-internal-ip-addresses = Məxfi və daxili IP ünvanlarına icazə verilmir

core-net-local-hostnames-not-allowed = Lokal server adlarına icazə verilmir

core-net-vector-open-local-proxy = Vector lokal proksisini aça bilmədi.

core-net-network-changed = Şəbəkə dəyişdi.

core-embed-not-post-article-video = Bu, post, məqalə və ya video linki deyil

core-embed-not-found-any-relay = Heç bir reledə tapılmadı

core-embed-repost-say-what-reposted = Bu repostda nəyin paylaşıldığı göstərilməyib

core-embed-reposted-post-wasn-found = Repost edilən post tapılmadı

core-embed-unsupported-nostr-event-kind = Dəstəklənməyən Nostr hadisəsi (növ { $kind })

core-notify-sent-message = Mesaj göndərib

core-notify-sent-you-a-message = Sizə mesaj göndərib

core-notify-new-message = Yeni mesaj

core-notify-received-message = Yeni mesajınız var

core-pins-pin-up-chats-unpin = Ən çoxu { $max } söhbət sancaqlaya bilərsiniz. Əvvəlcə birini sancaqdan çıxarın

core-pins-chat-not-pinned = Bu söhbət sancaqlanmayıb

core-profile-relays-one-vector-read = Vector relelərdəki profilinizi oxuya bilmədi, ona görə olduğu kimi saxlandı

core-profile-find-profile-relays = Profiliniz relelərinizdə tapılmadı

core-profile-read-profile-from-relays = Profilinizi relelərinizdən oxumaq mümkün olmadı

core-rail-arranged-newer-version-vector = Bu icma paneli Vector-un daha yeni versiyasında düzülüb

core-rail-holds-most-folders = İcma panelində ən çoxu { $max } qovluq ola bilər

core-rail-no-such-folder = Belə qovluq yoxdur

core-rail-no-such-row = Belə sətir yoxdur

core-rail-no-such-community = Belə icma yoxdur

core-download-file-exceeds-maximum-download = Fayl endirmə üçün icazə verilən həcmdən böyükdür

core-download-cancelled = Endirmə ləğv edildi

core-download-failed-prepare-download = Endirməni hazırlamaq mümkün olmadı

core-download-failed-save-download = Endirilən faylı saxlamaq mümkün olmadı

core-expiry-message-already-expired = Bu mesajın vaxtı artıq bitib

core-signer-network-changed-try-again = Şəbəkə dəyişdi. Yenidən cəhd edin.

core-signer-connected-yet = İmzalayıcınız hələ qoşulmayıb.

core-signer-invalid-bunker-url = bunker ünvanı yanlışdır: { $error }

core-start-pinned = Bunu sancaqlamaq olmur

core-start-pins-were-arranged-newer = Sancaqladıqlarınız Vector-un daha yeni versiyasında düzülüb. Dəyişmək üçün Vector-u yeniləyin

core-start-holds-up-pins = Əsas menyuda ən çoxu { $max } sancaq ola bilər

core-sync-archive-full-chats = Arxiv doludur ({ $max } söhbət)

core-sync-still-syncing-settings-try = Ayarlarınız hələ sinxronlaşdırılır, bir azdan yenidən cəhd edin

core-sync-list-full-would-no = Siyahı doludur: daha çox əlavə etsəniz, sinxronlaşmaq üçün həddən böyük olar

core-tor-exit-timed-out-reaching = Tor çıxış nöqtəsi bu serverə vaxtında qoşula bilmədi.

core-tor-timed-out-building-path = Tor marşrutu vaxtında qura bilmədi. Yenidən cəhd edin.

core-tor-server-refused-connection-from = Bu server Tor-dan gələn bağlantını rədd etdi.

core-tor-no-tor-exit-allows = Heç bir Tor çıxış nöqtəsi bu porta icazə vermir.

core-tor-exit-find-server = Tor çıxış nöqtəsi bu serveri tapmadı.

core-tor-exit-reach-server = Tor çıxış nöqtəsi bu serverə qoşula bilmədi.

core-tor-server-closed-connection = Bu server bağlantını kəsdi.

core-tor-relays-busy-try-again = Tor releləri məşğuldur. Yenidən cəhd edin.

core-tor-onion-service-found = Bu onion xidməti tapılmır.

core-tor-onion-service-online-right = Bu onion xidməti hazırda onlayn deyil.

core-tor-reach-onion-service = Bu onion xidmətinə qoşulmaq mümkün olmadı.

core-tor-onion-service-answered-incorrectly = Bu onion xidməti səhv cavab verdi.

core-tor-onion-service-needs-key = Bu onion xidməti Vector-da olmayan açar tələb edir.

core-tor-onion-address-valid = Bu onion ünvanı düzgün deyil.

core-tor-reach-server = Tor bu serverə qoşula bilmədi.

core-tor-needs-data-directories = Tor üçün məlumat qovluqları lazımdır.

core-tor-timed-out-after = Tor { $seconds } saniyə ərzində cavab vermədi.

core-tor-closed-connection = Tor bağlantını kəsdi.

core-tor-program-port-tor = Bu portdakı proqram Tor deyil.

core-tor-refused-vector-connection = Tor Vector-un bağlantısını rədd etdi.

core-tor-answered-incorrectly = Tor səhv cavab verdi.

core-tor-exit-policy-refused-connection = Tor-un çıxış qaydaları bu bağlantıya icazə vermədi.

core-tor-exit-reach-server-network = Tor çıxış nöqtəsi bu serverin şəbəkəsinə çata bilmədi.

core-tor-onion-service-descriptor-invalid = Bu onion xidmətinin təsvir məlumatı yanlışdır.

core-tor-waiting-tor-port-open = { $port } portunda Tor gözlənilir. Tor Browser-i açın və ya tor proqramını işə salın.

core-tor-waiting-tor-open-tor = Tor gözlənilir. Tor Browser-i açın və ya tor proqramını işə salın.

core-tor-vector-built-without-tor = Vector bu versiyada `tor` funksiyası olmadan yığılıb.

core-tor-install-via-brew-install = Quraşdırmaq üçün: `brew install obfs4proxy`.

core-tor-install-via-apt-install = Quraşdırmaq üçün: `apt install obfs4proxy` (və ya distributivinizin paket meneceri).

core-tor-download-obfs4proxy-exe-from = `obfs4proxy.exe` faylını torproject.org saytından endirib PATH-a əlavə edin.

core-tor-obfs4-supported-android-yet = Obfs4 Android-də hələ dəstəklənmir.

core-tor-install-obfs4proxy-platform-add = Platformanız üçün `obfs4proxy` quraşdırıb PATH-a əlavə edin.

core-tor-obfs4-bridges-configured-but = Obfs4 körpüləri qurulub, amma `obfs4proxy` (və ya `lyrebird`) tapılmadı. { $hint }

core-tor-not-running = Tor işləmir

core-transfer-code-look-right-number = Kod düzgün görünmür. O, bir rəqəm və üç sözdən ibarətdir, məsələn, 7-orbit-lemon-stage.

core-transfer-one-code-words-check = “{ $word }” kod sözləri arasında yoxdur. Yazılışını yoxlayın.

core-transfer-account-no-key-device = Bu cihazda hesabın köçürüləsi açarı yoxdur

core-transfer-newer-transfer-replaced-one = Bu köçürməni daha yenisi əvəz etdi

core-transfer-no-transfer-running = Hazırda köçürmə getmir

core-transfer-codes-match-check-code = Kodlar uyğun gəlmədi. Kodu yoxlayıb yenidən cəhd edin.

core-transfer-another-device-tried-use = Başqa bir cihaz bu koddan istifadə etməyə çalışdı, ona görə köçürmə dayandırıldı. Yeni kodla yenidən başlayın.

core-transfer-both-devices-signed-new = Hər iki cihazda hesaba daxil olunub. Yeni cihazın giriş ekranında “Başqa cihazla daxil ol” seçin.

core-transfer-neither-device-signed-signed = Heç bir cihazda hesaba daxil olunmayıb. Hesabınız olan cihazda Ayarları açıb “Başqa cihazda daxil ol” seçin.

core-transfer-other-device-running-different = O biri cihazda Vector-un başqa versiyası işləyir. Hər ikisini yeniləyib təkrar cəhd edin.

core-transfer-declined-other-device = Köçürmə o biri cihazınızda rədd edildi.

core-transfer-account-arrive-intact-nothing = Hesab tam gəlib çatmadı, ona görə heç nə saxlanmadı. Yenidən cəhd edin.

core-transfer-number-entered-wrong-too = Rəqəm həddən çox səhv daxil edildi. Yenidən başlayın.

core-transfer-something-went-wrong-between = Cihazlar arasında nəsə səhv getdi. Yenidən cəhd edin.

core-transfer-both-devices-same-side = Hər iki cihaz köçürmənin eyni tərəfindədir. Birində hesaba daxil olunmalı, o biri isə yeni olmalıdır.

core-transfer-the-number-was-entered-wrong-too = O biri cihazınızda rəqəm həddən çox səhv daxil edildi. Yenidən başlayın.

core-transfer-other-device-stopped-waiting = O biri cihazınız gözləməyi dayandırdı. Yenidən başlayın.

core-transfer-cancelled-other-device = Köçürmə o biri cihazınızda ləğv edildi.

core-transfer-lost-connection-relays-check = Relelərlə bağlantı kəsildi. İnternet bağlantınızı və cihazın saatının düzgün olduğunu yoxlayın.

core-transfer-nothing-happened-while-transfer = Bir müddət heç nə baş vermədi, ona görə köçürmə dayandırıldı. Hazır olanda yenidən başlayın.

core-transfer-code-expired-start-again = Kodun vaxtı bitdi. Yeni kod almaq üçün yenidən başlayın.

core-transfer-reach-relays-check-connection = Relelərə qoşulmaq mümkün olmadı. Bağlantınızı yoxlayıb yenidən cəhd edin.

core-network-valid-server-address = Bu server ünvanı düzgün deyil.

core-network-enter-b32-i2p-address = { "." }b32.i2p ünvanı daxil edin.

core-network-enter-onion-address = { "." }onion ünvanı daxil edin.

core-network-addresses-supported-yet = { $kind } ünvanları hələ dəstəklənmir.

core-network-already-running = Artıq bir şəbəkə işləyir.

core-network-add-up-8-outproxies = Ən çoxu 8 çıxış proksisi əlavə edə bilərsiniz.

core-network-enter-name-up-32 = Ən çoxu 32 simvolluq ad daxil edin.

core-network-enter-b32-i2p-i2p = { "." }b32.i2p və ya .i2p ünvanı daxil edin.

core-network-outproxy-already-list = Bu çıxış proksisi artıq siyahıdadır.

core-network-keep-one-outproxy-turn = Ən azı bir çıxış proksisi aktiv qalsın və ya “Yalnız I2P” seçimini aktivləşdirin.

core-network-save-applies-until-vector = Bunu saxlamaq mümkün olmadı. Vector yenidən başlayana qədər qüvvədə olacaq.


core-network-vector-still-connecting = Vector hələ qoşulur.

core-network-still-connecting = { $network } hələ qoşulur.

core-network-cant-reach-tor = Tor-a qoşulmaq olmur: 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Bu I2P adı ruterinizin ünvan kitabçasında yoxdur. Onun .b32.i2p ünvanından istifadə edin.

core-network-i2p-address-online-right = Bu I2P ünvanı hazırda onlayn deyil.

core-network-outproxy-reach-server = { $name } çıxış proksisi bu serverə qoşula bilmədi.

core-network-no-outproxy-here-allows = Buradakı çıxış proksilərindən heç biri { $port } portuna icazə vermir.

core-network-timed-out = Gözləmə vaxtı bitdi.

core-network-use-wss-ws-i2p = wss:// istifadə edin. .i2p və .onion ünvanları üçün ws:// də olar.

core-network-relay-url-must-include = Rele ünvanında serverin adı olmalıdır

core-network-server-only-reachable-over = Bu serverə yalnız { $network } üzərindən çatmaq olur.

core-network-vector-reach-addresses-yet = Vector hələ { $network } ünvanlarına qoşula bilmir.

core-network-i2p-only-server-off = “Yalnız I2P” aktivdir, ona görə bu server söndürülüb.

core-network-i2p-reach-bare-ip = I2P birbaşa IP ünvanına qoşula bilmir.

core-network-local-addresses-reachable-over = I2P üzərindən lokal ünvanlara çatmaq olmur.

core-network-blocked = Bloklandı: { $detail }

core-network-inside = { $network } daxilində

core-network-through-onion-address = Öz onion ünvanı üzərindən
core-network-through-i2p-address = Öz I2P ünvanı üzərindən

core-network-through-tor = Tor üzərindən

core-network-through-outproxy = { $name } çıxış proksisi üzərindən

core-network-through-an-outproxy = Çıxış proksisi üzərindən

core-network-build-include = Bu versiyada { $network } dəstəyi yoxdur.

core-network-look-up-i2p-only = “Yalnız I2P” rejimində bunu axtarmaq olmur.

core-network-relay-no-onion-address = Bu relenin məlumatlarında onion ünvanı göstərilməyib.
core-network-relay-no-i2p-address = Bu relenin məlumatlarında I2P ünvanı göstərilməyib.

core-network-relay-onion-address = Bu relenin məlumatlarında onion ünvanı göstərilib.
core-network-relay-i2p-address = Bu relenin məlumatlarında I2P ünvanı göstərilib.

core-network-checked-serves = Yoxlanıldı. Bu ünvan { $host } serverinə aiddir.

core-network-address-serve-vector-use = Bu ünvan { $host } serverinə aid deyil. Vector ondan istifadə etməyəcək.

core-network-connect-check-address = Bu ünvanı yoxlamaq üçün { $network } şəbəkəsinə qoşulun.

core-network-server-no-onion-address = Bu serverin hələ onion ünvanı yoxdur.
core-network-server-no-i2p-address = Bu serverin hələ I2P ünvanı yoxdur.

core-network-cancelled = Ləğv edildi.

core-wallpaper-image-too-large-mb = Şəkil çox böyükdür ({ $size } MB). Divar kağızı ən çoxu { $max } MB ola bilər.

core-wallpaper-wallpapers-must-image-files = Divar kağızı şəkil faylı olmalıdır.

core-wallpaper-svg-too-complex-use = Bu SVG divar kağızı üçün çox mürəkkəbdir.

core-wallpaper-no-wallpaper-preview-publish = Göndəriləsi divar kağızı yoxdur. Əvvəlcə şəkil seçin.

core-wallpaper-upload-failed = Divar kağızını yükləmək mümkün olmadı: { $error }

core-wallpaper-send-wallpaper-check-relays = Divar kağızı göndərilmədi. Kontaktınızla ortaq relelərinizin əlçatan olduğunu yoxlayıb yenidən cəhd edin. ({ $error })

core-wallpaper-download-failed = Divar kağızını endirmək mümkün olmadı: { $error }

core-wallpaper-remove-wallpaper-check-relays = Divar kağızını silmək mümkün olmadı. Kontaktınızla ortaq relelərinizin əlçatan olduğunu yoxlayıb yenidən cəhd edin. ({ $error })

core-permission-read-clipboard = Buferi oxumaq

core-permission-write-clipboard = Buferə yazmaq

core-permission-autoplay-media = Medianı avtomatik oxutmaq

core-permission-screen-capture = Ekranı çəkmək

core-permission-midi-devices = MIDI cihazları

core-permission-keep-screen = Ekranı sönməyə qoymamaq

core-permission-speaker-selection = Dinamik seçimi

core-permission-light-sensor = İşıq sensoru

core-permission-access-microphone-voice-chat = Səsli söhbət və ya səsyazma üçün mikrofonunuzdan istifadə etmək

core-permission-access-camera-video-calls = Video zəng və ya foto üçün kameranızdan istifadə etmək

core-permission-access-device-location = Cihazınızın məkanını görmək

core-permission-read-text-from-clipboard = Mübadilə buferinizdəki mətni oxumaq

core-permission-copy-text-clipboard = Mətni mübadilə buferinizə kopyalamaq

core-permission-enter-fullscreen-mode = Tam ekran rejiminə keçmək

core-permission-automatically-play-audio-video = Audio və videonu avtomatik oxutmaq

core-permission-capture-screen-window = Ekranınızı və ya pəncərəni çəkmək

core-permission-connect-midi-instruments-controllers = MIDI alətlərinə və kontrollerlərinə qoşulmaq

core-permission-play-video-floating-window = Videonu üzən pəncərədə göstərmək

core-permission-prevent-screen-from-sleeping = Ekranınızın sönməsinin qarşısını almaq

core-permission-choose-which-speaker-use = Səsin hansı dinamikdən gələcəyini seçmək

core-permission-detect-device-acceleration-movement = Cihazın sürətlənməsini və hərəkətini izləmək

core-permission-detect-device-rotation-orientation = Cihazın fırlanmasını və istiqamətini izləmək

core-permission-access-compass-magnetic-field = Kompas və maqnit sahəsi məlumatlarını görmək

core-permission-detect-ambient-light-levels = Ətrafdakı işığın səviyyəsini ölçmək

core-permission-connect-bluetooth-devices = Bluetooth cihazlarına qoşulmaq

core-permission-camera = Kamera

core-permission-location = Məkan

core-permission-fullscreen = Tam ekran

core-permission-accelerometer = Akselerometr

core-permission-gyroscope = Giroskop

core-permission-magnetometer = Maqnitometr

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Dərc olunmuş tətbiqin ID-si dəyişmir

core-miniapp-only-publisher-edit-listing = Bu tətbiqin məlumatlarını yalnız onu dərc edən redaktə edə bilər

core-miniapp-realtime-unavailable = Real vaxt rejimi əlçatan deyil: { $error }

core-miniapp-not-community-channel = Bu, icma kanalı deyil

core-miniapp-invalid-mini-app = Mini tətbiq yanlışdır: { $error }

core-miniapp-invalid-manifest-too-large = Manifest yanlışdır: həddən böyükdür

core-miniapp-invalid-manifest = Manifest yanlışdır: { $error }

core-search-prepare-failed = Axtarış sorğusunu hazırlamaq mümkün olmadı: { $error }

core-search-query-failed = Axtarış alınmadı: { $error }
core-signer-not-answering = İmzalayıcınız cavab vermir. Onun açıq və onlayn olduğunu yoxlayın.
core-signer-undecided = İmzalayıcınız vaxtında cavab almadı. Sorğunu orada təsdiqləyin, sonra yenidən cəhd edin.
core-signer-relays-unreachable = İmzalayıcınızın relelərindən heç birinə qoşulmaq mümkün olmadı. Bağlantınızı yoxlayın.
core-signer-declined = İmzalayıcınız bunu rədd etdi.
core-signer-dismissed = İmzalayıcınız cavab verməmiş bağlandı.
core-signer-needs-foreground = İmzalayıcınız təsdiqinizi gözləyir. Vector-u açıb yenidən cəhd edin.
core-signer-missing = İmzalayıcı tətbiqiniz artıq quraşdırılmayıb. Onu yenidən quraşdırıb təkrar cəhd edin.
