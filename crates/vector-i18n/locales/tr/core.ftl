### tr: machine-drafted, awaiting review by native speakers.
core-upload-stalled-accepted-nothing-bytes = Yükleme takıldı: { $server } { $seconds } sn boyunca hiçbir şey kabul etmedi ({ $total } bayttan { $sent } bayt gönderildi)
core-upload-stalled-received-all-bytes = Yükleme takıldı: { $server } { $total } baytın tamamını aldı ama { $seconds } sn içinde yanıt vermedi
core-upload-request-failed = Yükleme isteği başarısız: { $error }
core-upload-no-upload-attempts-were = Hiç yükleme denenmedi
core-upload-accepted-upload-but-blob = { $server } yüklemeyi kabul etti ama blob alınamıyor
core-upload-no-media-server-configured = Yapılandırılmış medya sunucusu yok.
core-upload-accept-files = { $host } { $kind } dosyalarını kabul etmiyor.
core-upload-refused-files-before = { $host } daha önce { $size } ve üzeri dosyaları reddetti.
core-upload-today-upload-allowance-used = { $host } sunucusundaki bugünkü { $limit } yükleme hakkın doldu (şimdiye kadar { $used } yüklendi). UTC gece yarısı sıfırlanır.
core-upload-today-s-upload-allowance-on-is = { $host } sunucusundaki bugünkü yükleme hakkın doldu. UTC gece yarısı sıfırlanır.
core-upload-storage-full-delete-some = { $host } sunucusundaki depolama alanın dolu ({ $limit } içinden { $used }). Oradan bazı dosyaları sil veya başka bir sunucu kullan.
core-upload-storage-full = { $host } sunucusundaki depolama alanın dolu.
core-upload-allows-files-up-account = { $host } hesabın için en fazla { $limit } boyutunda dosyalara izin veriyor.
core-upload-accept-file-large = { $host } bu kadar büyük bir dosyayı kabul etmiyor.
core-upload-accept-kind-file = { $host } bu tür bir dosyayı kabul etmiyor.
core-upload-only-takes-uploads-from = { $host } yalnızca tanıdığı Vector hesaplarından yükleme kabul ediyor. { $detail }
core-upload-rate-limiting-try-again = { $host } seni hız sınırına aldı; { $seconds } sn sonra tekrar dene.
core-upload-is-rate-limiting-you-try-again = { $host } seni hız sınırına aldı; birazdan tekrar dene.
core-upload-out-space = { $host } sunucusunda yer kalmadı.
core-upload-blocked-file = { $host } bu dosyayı engelledi.
core-upload-vector-checking-time-relays = Vector saati rölelerinle denetliyor; birazdan tekrar dene.
core-upload-turn-decentralised-clock-settings = Ayarlar'dan Merkeziyetsiz Saat'i aç veya bu cihazın saatini otomatik güncellenecek şekilde ayarla.
core-upload-rejected-upload-signature-timestamp = { $host } yükleme imzasının zaman damgasını reddetti — bu cihazın saati yanlış olabilir.
core-upload-rejected-upload-authorization = { $host } yükleme yetkilendirmesini reddetti ({ $detail }).
core-upload-hit-internal-error = { $host } sunucusunda dahili bir hata oluştu.
core-upload-refused-vector-upload-signature = { $host } Vector'ın yükleme imzasını reddetti ({ $detail }).
core-upload-having-trouble-http = { $host } sunucusunda sorun var (HTTP { $status }).
core-upload-request-failed-short = Yükleme isteği başarısız
core-upload-cancelled = Yükleme iptal edildi
core-upload-stalled = Yükleme takıldı
core-upload-stopped-accepting-file-mid = { $host } dosyayı yarıda kabul etmeyi bıraktı.
core-upload-could-not-reached = { $host } sunucusuna ulaşılamadı.
core-upload-altered-file-instead-storing = { $host } dosyayı saklamak yerine değiştirdi.
core-upload-no-media-server-is-configured-add = Yapılandırılmış medya sunucusu yok. Ayarlar → Ağ bölümünden bir tane ekle.
core-upload-no-media-server-accepted = Hiçbir medya sunucusu dosyayı kabul etmedi:
core-upload-i2p-only-media-servers = Yalnızca I2P açık olduğu için medya sunucuların kapalı.
core-upload-take-uploads-from-account = { $host } bu hesaptan yükleme kabul etmiyor.
core-upload-allows-files-up = { $host } en fazla { $bytes } boyutunda dosyalara izin veriyor.
core-upload-invalid-server-url = Geçersiz sunucu URL'si: { $error }
core-upload-clock-slow = { $host }, bu cihazın saatinin yaklaşık { $span } geri kaldığını söylüyor. { $hint }
core-upload-clock-fast = { $host }, bu cihazın saatinin yaklaşık { $span } ileri gittiğini söylüyor. { $hint }
core-span-seconds = { $count ->
    [one] { $count } saniye
   *[other] { $count } saniye
}
core-span-minutes = { $count ->
    [one] { $count } dakika
   *[other] { $count } dakika
}
core-span-hours = { $count ->
    [one] { $count } saat
   *[other] { $count } saat
}
core-span-days = { $count ->
    [one] { $count } gün
   *[other] { $count } gün
}
core-media-server-url-cannot-empty = URL boş olamaz
core-media-server-url-must-use-https = URL https:// veya http:// kullanmalı
core-media-server-url-must-include-host = URL bir ana makine adı içermeli
core-media-server-invalid-url = Geçersiz URL: { $error }
core-reaction-message-reached-reaction-limit = Bu mesaj tepki sınırına ulaştı
core-reaction-used-all-new-reactions = Bu mesajdaki yeni tepki hakkının tamamını kullandın
core-call-calls-not-available = Aramalar kullanılamıyor
core-call-voice-available-platform-yet = Ses bu platformda henüz kullanılamıyor
core-call-not-available-platform = Bu platformda kullanılamıyor
core-call-not-valid-npub = Geçerli bir npub değil
core-call-leave-voice-channel-first = Önce ses kanalından ayrıl
core-call-already-call = Zaten bir aramadasın
core-call-no-incoming-call-accept = Kabul edilecek gelen arama yok
core-call-no-call = Arama yok
core-call-they-cannot-receive-video = Karşı taraf görüntü alamıyor
core-call-screen-recording-off-vector = Vector için Sistem Ayarları'nda ekran kaydı kapalı
core-voice-not-call = Bu aramada değilsin
core-voice-unavailable = Ses kullanılamıyor: { $error }
core-voice-end-call-first = Önce aramanı bitir
core-voice-channel = Bu bir ses kanalı değil
core-voice-channel-key-hasn-arrived = Bu kanalın anahtarı henüz ulaşmadı
core-voice-connect-channel = Bu kanala bağlanamazsın
core-voice-share-video-channel = Bu kanalda görüntü paylaşamazsın
core-voice-not-in-that-call = O aramada değilsin
core-voice-moderator-muted-call = Bir moderatör seni bu aramada sessize aldı
core-voice-moderator-deafened-call = Bir moderatör seni bu aramada sağırlaştırdı
core-voice-video-ready-call-yet = Görüntü bu aramada henüz hazır değil
core-voice-they-share-video-here = Burada görüntü paylaşamazlar
core-voice-no-such-channel = Böyle bir kanal yok
core-preset-one-message = { $count ->
    [one] tek mesajda { $count } eşleşme
   *[other] tek mesajda { $count } eşleşme
}
core-preset-window = { $count ->
    [one] zaman aralığında { $count } eşleşme
   *[other] zaman aralığında { $count } eşleşme
}
core-preset-trips = Eşik: { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] Listede { $count } sözcük var; * ile sarmalamazsan yalnızca tam sözcük olarak eşleşir.
   *[other] Listede { $count } sözcük var; * ile sarmalamazsan yalnızca tam sözcük olarak eşleşir.
}
core-preset-link-domains = Bağlantı alan adları
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } alan adı engelli, alt alan adları dahil.
   *[other] { $count } alan adı engelli, alt alan adları dahil.
}
core-preset-same-message-repeated = Tekrarlanan aynı mesaj
core-preset-one-account-posting-same = Tek bir hesap { $minutes ->
    [one] { $minutes } dakika
   *[other] { $minutes } dakika
} içinde aynı şeyi defalarca gönderiyor. Büyük/küçük harf, noktalama ve rakamlar yok sayılır; bunları değiştirmek işe yaramaz.
core-preset-one-account-posting-the-same-thing = Tek bir hesap aynı şeyi defalarca gönderiyor. Büyük/küçük harf, noktalama ve rakamlar yok sayılır; bunları değiştirmek işe yaramaz.
core-preset-posting-too-fast = Çok hızlı mesaj gönderme
core-preset-one-account-messages-counted = Tek bir hesabın mesajları, ne yazdıklarına bakılmaksızın herhangi bir { $seconds ->
    [one] { $seconds } saniyelik
   *[other] { $seconds } saniyelik
} aralıkta sayılır.
core-preset-mass-tagging = Toplu etiketleme
core-preset-how-many-distinct-people = Bir mesajın kaç FARKLI kişiyi andığı. Aynı kişiyi tekrar tekrar etiketlemek bir sayılır.
core-preset-many-accounts-one-line = Çok hesap, tek satır
core-preset-more-separate-accounts-posting = { $count } veya daha fazla ayrı hesap aynı anda aynı satırı gönderiyor. Bir baskının tipik görünümü.
core-preset-join-flood = Katılım seli
core-preset-more-joins-within-minutes = { $minutes ->
    [one] { $minutes } dakika
   *[other] { $minutes } dakika
} içinde { $count } veya daha fazla katılım.
core-preset-new-account = Yeni hesap
core-preset-joined-less-than-hours = { $hours ->
    [one] { $hours } saatten
   *[other] { $hours } saatten
} kısa süre önce katıldı.
core-preset-barely-posted = Neredeyse hiç mesaj atmamış
core-preset-posted-most = { $count ->
    [one] En fazla { $count } mesaj atmış.
   *[other] En fazla { $count } mesaj atmış.
}
core-preset-someone-posts-word-from = Biri listendeki bir sözcüğü yazıyor.
core-preset-words-catch = Yakalanacak sözcükler
core-preset-one-per-line-use = Satır başına bir tane. Daha uzun sözcüklerin içinde eşleşmek için *sözcük* kullan.
core-preset-someone-posts-link-domain = Biri listendeki bir alan adına bağlantı gönderiyor.
core-preset-domains-block = Engellenecek alan adları
core-preset-one-per-line-matches = Satır başına bir tane. Alan adını ve alt alan adlarını eşleştirir.
core-preset-one-account-posting-same-thing-over-over = Tek bir hesap yarım saat içinde aynı şeyi defalarca gönderiyor. Büyük/küçük harf, noktalama ve rakamlar yok sayılır; bunları değiştirmek işe yaramaz.
core-preset-one-message-naming-crowd = Kalabalığı anan tek bir mesaj. Farklı kişileri sayar; yani bir kişiyi yirmi kez etiketlemek tek kişidir — can sıkıcı ama baskın değil.
core-preset-one-account-posting-faster = Tek bir hesap, ne yazdığına bakılmaksızın bir insanın makul şekilde yazabileceğinden hızlı mesaj gönderiyor. Metnini her seferinde farklı görünecek kadar değiştiren spam göndericisini yakalar.
core-preset-over-how-many-seconds = Kaç saniye boyunca
core-preset-span-counts-within-10 = Sayımın yapıldığı süre. 10 ani bir patlamayı, 60 uzun süren bir seli yakalar.
core-preset-separate-accounts-posting-same = Ayrı hesaplar aynı anda aynı satırı gönderiyor. Bir baskının tipik görünümü.
core-preset-vector-defaults = Vector varsayılanları
core-preset-raid-detection-running-here = Baskın algılama burada zaten çalışıyor. Tüm kuralları okumak için aç veya kendi sürümünü kaydet.
core-preset-swarm-fresh-accounts-posting = Tek bir satır gönderen yeni hesap sürüsü
core-preset-built-anti-raid-policy = Yerleşik baskın karşıtı politika: baskınları önceden algılar ve hızlı müdahale için şüpheli listesiyle seni uyarır.
core-preset-what-these-rules-do = Bu kurallar ne yapar
core-preset-every-rule-runs-here = Burada çalışan her kural, sırasıyla.
core-preset-how-much-takes-trip = Bir kuralı tetiklemek için gereken miktar ve sonucun ne kadar güvenilir olduğu.
core-preset-scam-links = Dolandırıcılık bağlantıları
core-preset-blocks-link-shorteners-redirectors = Dolandırıcıların saklandığı bağlantı kısaltıcıları ve yönlendiricileri engeller.
core-preset-claim-airdrop-bit-ly = Airdrop'unu bit.ly/… adresinden al
core-preset-only-catches-shorteners-bundled = Yalnızca paketlenmiş listedeki kısaltıcıları ve eklediğin alan adlarını yakalar.
core-preset-also-block-these-domains = Şu alan adlarını da engelle
core-preset-one-per-line-bundled = Satır başına bir tane. Paketlenmiş kısaltıcı listesi her zaman dahildir.
core-preset-never-flag-these-domains = Bu alan adlarını asla işaretleme
core-preset-own-links-docs-anything = Kendi bağlantıların, belgelerin, güvendiğin her şey.
core-preset-no-spam = Spam yok
core-preset-same-message-over-over = Aynı mesaj, tek bir hesaptan veya birçok hesaptan defalarca.
core-preset-same-pitch-twelve-times = Aynı tanıtım, on iki kez
core-preset-counts-shapes-not-words = Sözcükleri değil kalıpları sayar: büyük/küçük harfi, noktalamayı veya rakamları değiştirmek spam göndericisine yardımcı olmaz.
core-preset-word-filter = Sözcük filtresi
core-preset-any-list-words-choose = Seçtiğin herhangi bir sözcük listesi, kanal bazında istisnalarla.
core-preset-spoilers-slurs-scam-phrase = Spoiler'lar, hakaretler veya bir dolandırıcılık ifadesi
core-preset-whole-words-default-filtering = Varsayılan olarak tam sözcükler: "art" filtrelenince "start" etkilenmez.
core-preset-allowed-these-channels = Şu kanallarda serbest
core-preset-filter-ignores-these-channels = Filtre bu kanalları tamamen yok sayar.
core-preset-mass-tagging-name = Toplu etiketleme
core-preset-one-message-names-crowd = Bir kişiyi değil, kalabalığı anan tek bir mesaj.
core-preset-post-tagging-twelve-people = Aynı anda on iki kişiyi etiketleyen bir gönderi
core-preset-counts-distinct-people-per = Mesaj başına farklı kişileri sayar: bir kişiyi yirmi kez anmak tek kişi sayılır, çünkü öyledir.
core-preset-announcement-channels-where-tagging = Herkesi etiketlemenin amaç olduğu duyuru kanalları.
core-preset-rate-limit = Hız sınırı
core-preset-too-many-messages-too = Tek bir hesaptan, ne yazdığına bakılmaksızın çok kısa sürede çok fazla mesaj.
core-preset-twelve-messages-ten-seconds = On saniyede on iki mesaj
core-preset-counts-messages-not-content = İçeriği değil mesajları sayar: hareketli bir kanalda hızlı yazan biri tetikleyebilir, bu yüzden etkinleştirmeden önce önizle.
core-preset-start-from-scratch = Sıfırdan başla
core-preset-empty-policy-name-add = Boş bir politika. Ona ad ver, istediğin kuralları ekle, bir şey çalışmadan önce önizle.
core-preset-whatever-community-actually-needs = Bu topluluğun gerçekten ihtiyaç duyduğu her şey
core-preset-policy-no-rules-catches = Kuralı olmayan bir politika hiçbir şey yakalamaz ve önizleme sana bunu söyler.
core-preset-policy-name = Politika adı
core-preset-what-will-see-list = Listede göreceğin ad.
core-preset-add-many-like-any = İstediğin kadar ekle. Her biri tek başına mahkûm edebilir.
core-preset-these-channels-ignored-entirely = Bu kanallar tamamen yok sayılır.
core-preset-new-policy = Yeni politika
core-preset-words = Sözcükler
core-preset-patterns = Kalıplar
core-preset-rules = Kurallar
core-preset-expressions = { $count ->
    [one] her mesajla eşleştirilen { $count } ifade
   *[other] her mesajla eşleştirilen { $count } ifade
}.
core-preset-hits = { $count ->
    [one] { $count } eşleşme
   *[other] { $count } eşleşme
}
core-preset-then = { $first }, ardından { $next }
core-policy-posted-same-message-other = Aynı mesajı { $count ->
    [one] { $count } başka üye
   *[other] { $count } başka üye
} ile birlikte gönderdi — “{ $quoted }”
core-policy-joined-burst = { $count } kişilik ani bir katılım dalgasıyla katıldı
core-policy-barely-posted = Neredeyse hiç mesaj atmamış
core-policy-repeated-one-message-times = Aynı mesajı { $count ->
    [one] bir kez
   *[other] { $count } kez
} tekrarladı
core-policy-posted-flagged-link = { $count ->
    [one] { $count } işaretli bağlantı
   *[other] { $count } işaretli bağlantı
} gönderdi
core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } işaretli bağlantı
   *[other] { $count } işaretli bağlantı
} gönderdi: { $domains }
core-policy-used-time = { $name } kullandı { $count ->
    [one] (bir kez)
   *[other] ({ $count } kez)
}
core-policy-matched-rule = Eşleşen kural: { $rule }
core-policy-long-standing-member = Eski üye
core-policy-sent-messages = { $seconds } sn içinde { $count ->
    [one] { $count } mesaj
   *[other] { $count } mesaj
} gönderdi
core-raid-community-owner = Topluluk sahibi
core-raid-holds-role = Bir rolü var
core-raid-posted-same-message-other = Aynı mesajı { $count ->
    [one] { $count } başka üye
   *[other] { $count } başka üye
} ile birlikte gönderdi
core-raid-joined-last-24h = Son 24 saatte katıldı
core-raid-never-posted = Hiç mesaj atmamış
core-raid-only-message = Yalnızca { $count ->
    [one] { $count } mesaj
   *[other] { $count } mesaj
}
core-raid-repeats-one-message = Tek bir mesajı tekrarlıyor
core-raid-long-standing-active-member = Eski, aktif üye
core-raid-varied-conversation-history = Çeşitli sohbet geçmişi
core-community-svg-supported-community-icons = SVG, topluluk simgeleri veya afişleri için desteklenmiyor
core-community-relay-stopped-answering = Röle yanıt vermeyi bıraktı
core-community-still-connecting-wait-moment = { $network } hâlâ bağlanıyor. Biraz bekleyip tekrar dene.
core-community-none-community-relays-reachable = Bu topluluğun hiçbir rölesine { $network } üzerinden ulaşılamıyor.
core-community-no-relay-accepted-event = Hiçbir röle olayı kabul etmedi
core-community-no-relay-accepted-the-event-within = { $seconds } sn içinde hiçbir röle olayı kabul etmedi
core-community-only-community-staff-hold = Bu topluluğun yazma anahtarı yalnızca topluluk yetkililerinde bulunur; bir yöneticiden terfi bildirimini yeniden göndermesini iste
core-community-already-invite-link-labeled = “{ $label }” etiketli bir davet bağlantın zaten var. Farklı bir etiket seç.
core-community-needs-permission = { $action } için { $permission } izni gerekir
core-community-category-needs-name = Kategorinin bir adı olmalı
core-community-holds-most-categories = Bir topluluk en fazla { $max } kategori içerebilir
core-community-no-room-another-category = Başka bir kategori için yer yok
core-community-no-room-between-those = Bu kategoriler arasında yer yok
core-community-no-room-between-those-channels = Bu kanallar arasında yer yok
core-community-category-sets-own-permissions = Bu kategori kendi izinlerini belirliyor, bu yüzden içindeki bir kanal üzerinde Rolleri Yönet izni gerekir
core-community-duplicate-private-channel-read = Okuyamadığın bir özel kanalı çoğaltamazsın
core-community-channel-permissions-set-above = Bu kanalın izinleri rollerinin üstünde ayarlanmış, bu yüzden yalnızca senden üstte biri çoğaltabilir
core-community-channel-made-but-not = Kanal oluşturuldu ama her şey ona kopyalanmadı: { $error }
core-community-no-room-order-these = Bunları sıralamak için yer yok
core-community-making-channel-private-needs = Bir kanalı özel yapmak için topluluğun yeni rollere geçmiş olması gerekir
core-community-only-edit-private-channel = Yalnızca okuyabildiğin bir özel kanalı düzenleyebilirsin
core-community-channel-public-every-member = Kanal herkese açık: her üye zaten okuyabilir
core-community-channel-is-public-every-member-already = Kanal herkese açık — her üye zaten okuyabilir
core-community-not-authorized-manage-channel = Bu kanalın erişimini yönetme yetkin yok
core-community-channel-no-permission-less = Kanalda verilecek izinsiz bir erişim rolü yok
core-community-channel-public-there-no = Kanal herkese açık — geri alınacak erişim yok
core-community-owner-supreme-cannot-removed = Sahip en üst yetkidedir ve kaldırılamaz
core-community-channel-access-role-not = Bu kanalın erişim rolü henüz işlenmedi — kontrol düzlemi sunduğunda tekrar dene
core-community-we-hold-no-key = Bu kanal için anahtarımız yok, bu yüzden döndüremeyiz
core-community-roster-read-whole-no = Üye listesi bütün olarak okunamadı, bu yüzden henüz hiçbir kanalın anahtarı döndürülmedi
core-community-the-roster-couldn-t-be-read = Üye listesi bütün olarak okunamadı, bu yüzden henüz hiçbir kanalın anahtarı döndürülmedi; sonraki takipte yeniden denenecek
core-community-too-many-invite-links = Eşitlenecek çok fazla davet bağlantısı var: önce bazılarını iptal et veya süresinin dolmasını bekle
core-community-private-channel-key-not = Bu özel kanalın anahtarı henüz ulaşmadı
core-community-copy-invite-list-read = Davet listenin bir kopyası okunamadı, bu yüzden üzerine yazılmadı: { $error }
core-community-channel-pins-sealed-under = Bu kanalın sabitlemeleri sahip olmadığın bir anahtarla mühürlü; sabitleme yapmak onları silerdi
core-community-channel-already-holds-pins = Bu kanalda zaten { $max } sabitleme var; önce birinin sabitlemesini kaldır
core-community-message-not-found-device = Mesaj bu cihazın geçmişinde bulunamadı
core-community-message-wrap-no-longer = Mesajın sargısı artık bu topluluğun röleleri tarafından sunulmuyor
core-community-message-from-key-epoch = Bu mesaj, bu cihazın artık sahip olmadığı bir anahtar dönemine ait
core-community-message-seal-form-cannot = Bu mesajın mühür biçimi sabitlenemez
core-community-message-proof-did-not = Bu mesajın kanıtı doğrulanamadı
core-community-message-from-root-epoch = Bu mesaj, bu cihazın artık sahip olmadığı bir kök dönemine ait
core-community-no-invite-list-found = İptal edilecek davet listesi bulunamadı
core-community-control-plane-read-whole = Kontrol Düzlemi bütün olarak okunamadı
core-community-invite-expired = Bu davetin süresi dolmuş
core-community-invite-link-been-revoked = Bu davet bağlantısı iptal edilmiş
core-community-invite-bundle-not-found = Davet paketi rölelerde bulunamadı
core-community-timed-out-here-until = Burada { $time } tarihine kadar zaman aşımındasın
core-community-not-authorized-kick-member = Bu üyeyi atma yetkin yok
core-community-only-time-out-members = Yalnızca Üyelere Zaman Aşımı Uygula iznin varsa altındaki üyelere zaman aşımı uygulayabilirsin
core-community-nickname-hold-line-breaks = Takma ad satır sonu veya denetim karakteri içeremez
core-community-nickname-most-characters = Takma ad en fazla { $max } karakter olabilir
core-community-change-nickname-here = Burada takma adını değiştiremezsin
core-community-only-change-nicknames-members = Yalnızca Takma Adları Yönet iznin varsa altındaki üyelerin takma adlarını değiştirebilirsin
core-community-do-not-outrank-member = Bu üyeden üst düzeyde değilsin
core-community-rescuing-stranded-members-requires = Mahsur kalan üyeleri kurtarmak için döndürme yetkisi (sahip veya BAN) gerekir
core-community-rescue-requires-split-community = Kurtarma için bölünmüş bir topluluk gerekir (kontrol anahtarı yok)
core-community-dissolved-accepts-no-new = Bu topluluk dağıtıldı — yeni moderasyon eylemi kabul etmiyor
core-community-hide-message-channel = Bu mesajı bu kanalda gizleyemezsin
core-community-only-owner-dissolve-community = Bir topluluğu yalnızca sahibi dağıtabilir
core-community-been-dissolved-cannot-founded = Bu topluluk dağıtıldı; yeniden kurulamaz
core-community-founding-requires-ban-permission = Yeniden kurmak için Üyeleri Yasakla izni ve kaldırılan her üyeden üst düzeyde olmak gerekir
core-community-control-plane-too-deep = Topluluğun kontrol düzlemi şu anda tamamen okunamayacak kadar derin; kimse geride kalmasın diye yeniden kurma durduruldu.
core-community-do-member = Bu üyeye bunu yapamazsın
core-community-move-them-voice-channel = Onları bir ses kanalına taşı
core-community-banned-from-community = Bu topluluktan yasaklandın
core-community-fragment-would-not-open = Bir parça açılmadı ve en yeni kopya olabilir — yazma reddedildi
core-community-no-relay-we-write = Yazdığımız hiçbir röle okumaya yanıt vermedi
core-community-hold-fragments-refusing-rewrite = { $total } parçadan { $count } tanesi elimizde — tamamen okumadığımız bir kümenin üzerine yazma reddedildi
core-community-tombstone-published-but-relays = Mezar taşı yayımlandı ama rölelerde yok
core-community-admin-rights-synced-device = Yönetici hakların bu cihazda henüz eşitlenmedi — topluluğu yeniden açıp tekrar dene
core-community-founded-mid-action-epoch = Topluluk işlem sırasında yeniden kuruldu (dönem { $old } -> { $new }); tekrar dene
core-community-hold-community-staff-write = Bu topluluğun yetkili yazma anahtarına sahip değilsin, bu yüzden henüz yetkili olarak terfi ettiremezsin
core-community-held-staff-write-key = Bu topluluğun elindeki yetkili yazma anahtarı bozuk; terfiden önce yeniden eşitle
core-community-only-community-owner-grant = @admin rolünü yalnızca topluluk sahibi verebilir
core-community-only-community-owner-revoke = @admin rolünü yalnızca topluluk sahibi geri alabilir
core-community-managing-roles-needs-manage = Rolleri yönetmek için Rolleri Yönet izni gerekir
core-community-role-current-state-could = Bu rolün mevcut durumu alınamadı; röleler kontrol düzlemini sunduğunda tekrar dene
core-community-holds-most-roles = Bir topluluk en fazla { $max } rol içerebilir
core-community-there-no-room-beneath = Rolünün altında yeni bir rol için yer yok; önce rolleri yeniden sırala
core-community-give-role-permissions-hold = Sahip olmadığın izinleri bir role veremezsin
core-community-only-edit-roles-beneath = Yalnızca kendi rolünün altındaki rolleri düzenleyebilirsin
core-community-role-channel-changed-once = Bir rolün kanalı oluşturulduktan sonra değiştirilemez
core-community-move-permissions-hold = "{ $role }" rolünü taşıyamazsın: sahip olmadığın izinleri var
core-community-still-uses-legacy-roster = Bu topluluk hâlâ eski üye listesini kullanıyor
core-community-roles-read-try-again = Topluluğun rolleri okunamadı; tekrar dene
core-community-no-room-left-bottom = En altta yer kalmadı; önce rolleri yeniden sırala
core-community-only-move-roles-beneath = Yalnızca kendi rolünün altındaki rolleri, yine kendi rolünün altındaki bir yere taşıyabilirsin
core-community-no-room-between-those-roles-move = Bu roller arasında yer yok; önce bir komşuyu taşı
core-community-moving-there-would-take = "{ $role }" rolünü oraya taşımak, onu veremeyeceğin üyelerden almak olur
core-community-only-delete-roles-beneath = Yalnızca kendi rolünün altındaki rolleri silebilirsin
core-community-give-everyone-permissions-hold = Sahip olmadığın izinleri herkese veremezsin
core-community-only-channel-permissions-set = Kanal bazında yalnızca kanal izinleri ayarlanabilir
core-community-no-such-channel-category = Böyle bir kanal veya kategori yok
core-community-owner-holds-every-permission = Sahip her yerde her izne sahiptir
core-community-only-set-permissions-hold = Yalnızca sahip olduğun izinleri, altındaki roller ve üyeler için ayarlayabilirsin
core-community-syncing-swaps-permissions-set = Eşitleme, ayarlayamayacağın izinleri değiştirir; ayarlayabilecek birine sor
core-community-change-who-see-private = Bu özel kanalı kimlerin görebileceğini değiştiremezsin: kendin de erişemiyorsun.
core-community-device-hold-channel-key = Bu cihaz o kanalın anahtarına sahip değil
core-community-active-signer-account = Etkin imzalayıcı bu hesap değil
core-community-roster-read-whole-no-key-delivered = Üye listesi bütün olarak okunamadı; hiçbir anahtar teslim edilmedi
core-community-only-owner-moves-community = Bir topluluğu yeni rollere yalnızca sahibi geçirebilir
core-community-already-uses-new-roles = Bu topluluk zaten yeni rolleri kullanıyor
core-community-moves-new-roles-most = Bir topluluk yeni rollere en fazla { $max } kanalla geçebilir
core-community-too-many-roles-carry = Aktarılacak çok fazla rol var
core-community-the-control-plane-couldn-t-be = Kontrol düzlemi bütün olarak okunamadı; hiçbir şey değiştirilmedi
core-community-member-holds-permissions-their = Bu üye sende olmayan izinlere sahip, bu yüzden kararları korunamaz; bu izinlere sahip birine sor
core-community-member-decided-more-than = Bu üye, tek bir kaydın tutabileceğinden fazlasına karar verdi; hiçbir şey değiştirilmedi
core-community-member-earlier-record-being = Bu üyenin önceki kaydı sunulmuyor; hiçbir şey değiştirilmedi, birazdan tekrar dene
core-community-only-owner-sets-owner = Sahibin rollerini yalnızca sahip belirler
core-community-owner-holds-roles-only = Sahip rolleri yalnızca yeni rollerde taşır
core-community-only-change-roles-members = Yalnızca altındaki üyelerin rollerini değiştirebilirsin
core-community-grant-beneath-own-role = "{ $role }" rolünü veremezsin: kendi rolünün altında değil
core-community-remove-beneath-own-role = "{ $role }" rolünü kaldıramazsın: kendi rolünün altında değil
core-community-member-holds-most-roles = Bir üye en fazla { $max } role sahip olabilir
core-community-give-opens-access-someone = { $what } veremezsin: erişimin olmayan { $channels } açar. Erişimi olan birinin vermesi gerekir veya önce sen erişim kazan.
core-community-member-current-grant-could = Bu üyenin mevcut yetkisi alınamadı; röleler kontrol düzlemini sunduğunda tekrar dene
core-community-editing-banlist-needs-ban = Yasak listesini düzenlemek için Üyeleri Yasakla izni gerekir
core-community-you-do-not-outrank-a-member = Bu yasağın hedeflediği bir üyeden üst düzeyde değilsin
core-community-private-channel-details-sealed = Bu özel kanalın ayrıntıları, bu cihazda olmayan bir anahtarla mühürlü
core-community-history-read-full-try = Bu topluluğun geçmişi tam okunamadı; birazdan tekrar dene
core-move-relay-address = { $address } bir röle adresi değil
core-move-community-needs-least-one = Bir topluluğun en az bir rölesi olmalı
core-move-community-lists-most-relays = Bir topluluk en fazla { $max } röle listeleyebilir
core-move-answer = { $relay } yanıt vermedi
core-move-account-changed-during-move = Taşıma sırasında hesap değişti
core-move-accept-which-concord-community = { $relay }, bir Concord topluluğunun ihtiyaç duyduğu { $what } türünü kabul etmiyor, bu yüzden hiçbir şey değiştirilmedi. Söylediği: { $error }
core-move-rate-limiting-check-relay = Kontrolü hız sınırına aldı; yük altında kabul ettiğini düşüren bir röle, yoğun olduğunda bu topluluğun gönderilerini kaybeder.
core-move-said-saved-test-but = { $relay } bir deneme { $what } kaydettiğini söyledi ama geri sunmuyor, bu yüzden hiçbir şey değiştirilmedi.{ $load }
core-move-only-reached-over-device = { $relay } yalnızca { $kind } üzerinden erişilebilir ve bu cihaz şu anda { $kind } kullanmıyor, bu yüzden kontrol edilemedi ve hiçbir şey değiştirilmedi.
core-move-checking = { $relay } kontrol ediliyor
core-move-checking-relays = { $count ->
    [one] { $count } röle kontrol ediliyor
   *[other] { $count } röle kontrol ediliyor
}
core-move-copying-message-history-far = Mesaj geçmişi kopyalanıyor (şimdiye kadar { $count })
core-move-refused-some-message-history = { $relay } mesaj geçmişinin bir kısmını reddetti ({ $error })
core-move-catching-up-anything-posted = Bu arada gönderilenler yakalanıyor
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } kanal geçmişi
   *[other] { $count } kanal geçmişi
} eski rölelerden bütün olarak okunamadı, bu yüzden yenilerinde bazı eski gönderiler eksik olabilir
core-move-reading-community-from-relays = Topluluk rölelerinden okunuyor
core-move-none-relays-could-read = Rölelerinin hiçbiri okunamadı
core-move-read-end = { $relay } sonuna kadar okunamadı
core-move-read-whole = Bütün olarak okunamadı
core-move-community-rules-read-full = Bu topluluğun kuralları tam okunamadı ({ $error }), bu yüzden hiçbir şey değiştirilmedi.
core-move-parts-community-history-read = Topluluk geçmişinin { $count ->
    [one] { $count } parçası
   *[other] { $count } parçası
} eski rölelerinden bütün olarak okunamadı
core-move-copying-community-structure = Topluluğun yapısı kopyalanıyor
core-move-accept-all-community-events = { $relay } topluluğun tüm olaylarını kabul etmedi, bu yüzden hiçbir şey değiştirilmedi. Söylediği: { $error }
core-move-confirming-holds = { $relay } sunucusunun bunu tuttuğu doğrulanıyor
core-move-accepted-community-events-but = { $relay } topluluğun olaylarını kabul etti ama hepsini geri sunmuyor, bu yüzden hiçbir şey değiştirilmedi.
core-move-announcing-move = Taşıma duyuruluyor
core-move-community-no-longer-held = Bu topluluk artık tutulmuyor
core-move-community-relays-changed-while = Bu taşıma sürerken topluluğun röleleri değişti, bu yüzden hiçbir şey duyurulmadı; tekrar dene
core-move-none-current-relays-took = Mevcut rölelerin hiçbiri duyuruyu almadı, bu yüzden üyeler taşımadan haberdar olamaz ve hiçbir şey değiştirilmedi ({ $error })
core-move-take-announcement = { $relay } duyuruyu almadı ({ $error })
core-move-updating-community-list = Topluluk listen güncelleniyor
core-channel-join-calls-channel = Bu kanaldaki aramalara katılamazsın
core-channel-only-channel-writers-post = Burada yalnızca bu kanalın yazarları mesaj gönderebilir

core-crypto-account-changed-before-write = Hesap bu yazmadan önce değişti; anahtarının kilidi artık açık değil
core-crypto-decryption-failed-wrong-key = Şifre çözme başarısız (yanlış anahtar veya bozuk veri)
core-crypto-account-key-derivation-from = Bu hesabın anahtar türetimi daha yeni bir Vector'dan; kilidi açmak için güncelle
core-crypto-account-key-derivation-record = Bu hesabın anahtar türetme kaydı hasarlı
core-crypto-account-encryption-changed-while = Bu hesabın şifrelemesi kilit açılırken değişti; PIN'ini tekrar gir
core-crypto-incorrect-password = Yanlış parola
core-crypto-encryption-failed = Şifreleme başarısız: { $error }
core-crypto-file-too-large-encrypt = Dosya tek ek olarak şifrelenemeyecek kadar büyük (64 GiB üzeri)
core-crypto-refusing-download-name-outside = İndirme klasörünün dışındaki bir indirme adı reddediliyor
core-crypto-file-changed-while-being = Dosya gönderilirken değişti. Göndermek için tekrar ekle.

core-delete-account-changed-before-deletion = Silme işlemi imzalanmadan önce hesap değişti

core-emoji-pack-not-found-any = Paket hiçbir rölede bulunamadı
core-emoji-equip-most-packs-remove = En fazla { $max } paket kullanabilirsin. Başka eklemek için birini kaldır.
core-emoji-pack-hold-most-emojis = Bir paket en fazla { $max } emoji içerebilir.
core-emoji-cannot-delete-pack-own = Sahibi olmadığın bir paket silinemez
core-emoji-account-swapped-during-reorder = Yeniden sıralama sırasında hesap değişti, iptal edildi

core-send-too-large-send-once = Gönderilemeyecek kadar büyük: şifrelendikten sonra { $size }, rölelerin kabul sınırı en fazla 64 KB
core-send-read-file = Dosya okunamadı: { $error }
core-send-upload-failed = Yükleme başarısız:
core-send-upload-failed-error = Yükleme başarısız: { $error }
core-send-no-relay-accepted-message = Hiçbir röle mesajı kabul etmedi.
core-send-failed-send-dm-after = Doğrudan mesaj { $max } denemeden sonra gönderilemedi (hiçbir röle hediye paketini kabul etmedi)
core-send-invalid-npub = Geçersiz npub: { $error }

core-i2p-service-port-i2p-sam = { $port } portundaki hizmet bir I2P SAM köprüsü değil.
core-i2p-sam-port = SAM { $version }, port { $port }
core-i2p-not-answering = Yanıt vermiyor
core-i2p-building = Kuruluyor… { $seconds } sn
core-i2p-off-i2p-only = Kapalı (Yalnızca I2P)
core-i2p-no-outproxy-answering = Yanıt veren çıkış vekili yok
core-i2p-through = { $name } üzerinden
core-i2p-not-used-yet = Henüz kullanılmadı
core-i2p-reach-i2p-router-127 = 127.0.0.1:{ $port } adresindeki I2P yönlendiricine ulaşılamıyor.
core-i2p-router-open-session = Yönlendiricin oturum açamadı: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P oturumu koptu. Yeniden bağlanılıyor.
core-i2p-refused-port = { $port } portu reddedildi ({ $code })
core-i2p-busy = Meşgul ({ $code })
core-i2p-router-closed-session = Yönlendirici oturumu kapattı
core-i2p-router-closed-connection = Yönlendirici bağlantıyı kapattı
core-i2p-no-router-answered-port = { $port } portunda hiçbir yönlendirici yanıt vermedi
core-i2p-found-router-sam = Bir yönlendirici bulundu. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Bu portta hiçbir yönlendirici yanıt vermedi.
core-i2p-port-sam-bridge = Bu port bir SAM köprüsü değil.
core-i2p-router-asks-sam-username = Yönlendiricin bir SAM kullanıcı adı ve parolası istiyor.
core-i2p-router-turned-down-sam = Yönlendiricin SAM kullanıcı adını veya parolasını reddetti.
core-i2p-router-sam-too-old = Yönlendiricinin SAM sürümü çok eski. Vector 3.2 veya daha yenisini gerektiriyor.
core-i2p-router-speaks-sam-vector = Yönlendiricin SAM { $version } kullanıyor. Vector 3.2 veya daha yenisini gerektiriyor.
core-i2p-looking = Aranıyor…
core-i2p-tunnels = Tüneller
core-i2p-ready = Hazır
core-i2p-waiting = Bekleniyor…

core-image-svg-images-supported-use = SVG görseller desteklenmiyor; PNG, JPEG, GIF veya WebP kullan
core-image-not-image-vector-read = Vector'ın okuyabileceği bir görsel değil (PNG, JPEG, GIF veya WebP)
core-image-read-strip-metadata = Bu { $format } dosyası üst verisi temizlenemeyecek şekilde okunamadı
core-image-x-too-many-pixels = Bu görsel { $width }x{ $height }: yeniden kodlanamayacak kadar çok piksel var
core-image-brought-under-kb = Bu görselin boyutu { $size } KB altına indirilemiyor
core-image-gif-declares-x-canvas = Bu GIF { $width }x{ $height } boyutunda bir tuval bildiriyor; en fazla 4096x4096 olabilir

core-inbox-i2p-only-their-inbox = Yalnızca I2P açık, bu yüzden gelen kutusu rölelerine ulaşılamıyor.
core-inbox-their-inbox-relays-only = Gelen kutusu rölelerine yalnızca { $network } üzerinden ulaşılabiliyor.
core-inbox-none-their-inbox-relays = Gelen kutusu rölelerinin hiçbirine bu ağdan ulaşılamıyor.
core-inbox-i2p-only-vector-find = Yalnızca I2P açık, bu yüzden Vector gelen kutusu rölelerini bulamıyor.
core-inbox-vector-find-their-inbox = Vector gelen kutusu rölelerini bu ağda bulamıyor.

core-app-dms-no-per-message = Doğrudan mesajlarda mesaj başına süre sınırı yok
core-app-only-own-author-withdraw = Bir tepkiyi yalnızca kendi yazarı geri çekebilir
core-app-empty-image-file = Boş görsel dosyası
core-app-no-blossom-servers-configured = Yapılandırılmış Blossom sunucusu yok
core-app-not-vector-invite-link = Bir Vector davet bağlantısı değil
core-app-community-been-dissolved-invite = Bu topluluk dağıtıldı; davet kaldırıldı
core-app-npub-hex-pubkey = { $bot } bir npub veya hex açık anahtar değil
core-app-empty-file = Boş dosya
core-app-community-been-dissolved = Bu topluluk dağıtıldı
core-app-reacted-message-not-found = Tepki verilen mesaj bulunamadı
core-app-message-not-found-already = Mesaj bulunamadı (zaten silinmiş olabilir)
core-app-no-such-channel-community = Bu toplulukta böyle bir kanal yok
core-app-private-channel-no-key = Bu özel kanalın henüz anahtarı yok (yeniden anahtarlama bekleniyor)
core-app-moderation-tools-require-concord = Moderasyon araçları Concord v2 topluluğu gerektirir
core-app-policies-require-concord-v2 = Politikalar Concord v2 topluluğu gerektirir
core-app-policy-exceeds-maximum-document = Politika en büyük belge boyutunu aşıyor
core-app-none-relays-answered = Rölelerinin hiçbiri yanıt vermedi
core-app-founding-requires-concord-v2 = Yeniden kurma Concord v2 topluluğu gerektirir
core-app-kicking-requires-concord-v2 = Atma Concord v2 topluluğu gerektirir
core-app-pins-only-available-concord = Sabitlemeler yalnızca Concord v2 topluluklarında kullanılabilir
core-app-message-not-pinned = Bu mesaj sabitlenmemiş
core-app-pin-carries-no-attachment = Bu sabitlemede ek yok
core-app-roles-need-concord-v2 = Roller Concord v2 topluluğu gerektirir
core-app-new-roles-channel-access = Yeni rollerde kanal erişimi kanalın kendisinden ayarlanır
core-app-needs-concord-v2-community = Bunun için Concord v2 topluluğu gerekir
core-app-rescuing-requires-concord-v2 = Kurtarma Concord v2 topluluğu gerektirir
core-app-community-image-url-refused = Topluluk görseli adresi reddedildi: { $error }
core-app-community-image-too-large = Topluluk görseli çok büyük
core-app-community-image-failed-integrity = Topluluk görseli bütünlük denetiminden geçemedi
core-app-relay-address = { $relay } bir röle adresi değil
core-app-voice-relay-https-address = { $relay }: sesli röle bir https:// adresidir
core-app-most-voice-relays = En fazla { $max } sesli röle
core-app-join-leave-messages-go = Katılma ve ayrılma mesajları bir sohbet kanalına gider
core-app-new-members-start-public = Yeni üyeler herkese açık bir metin veya forum kanalında başlar
core-app-send-uncompressed-share = { $error }; olduğu gibi paylaşmak için sıkıştırmadan gönder
core-app-invalid-nsec = Geçersiz nsec: { $error }

core-media-file-changed-while-being = Dosya içe taşınırken değişti
core-media-keep-file = Dosya saklanamadı: { $error }

core-net-only-http-urls-allowed = Yalnızca HTTP(S) adreslerine izin verilir
core-net-private-internal-ip-addresses = Özel/dahili IP adreslerine izin verilmez
core-net-local-hostnames-not-allowed = Yerel ana bilgisayar adlarına izin verilmez
core-net-vector-open-local-proxy = Vector yerel vekilini açamadı.
core-net-network-changed = Ağ değişti.

core-embed-not-post-article-video = Bir gönderi, makale veya video bağlantısı değil
core-embed-not-found-any-relay = Hiçbir rölede bulunamadı
core-embed-repost-say-what-reposted = Bu yeniden paylaşım neyi paylaştığını belirtmiyor
core-embed-reposted-post-wasn-found = Yeniden paylaşılan gönderi bulunamadı
core-embed-unsupported-nostr-event-kind = Desteklenmeyen Nostr olayı (tür { $kind })

core-notify-sent-message = Bir mesaj gönderdi
core-notify-sent-you-a-message = Sana bir mesaj gönderdi
core-notify-new-message = Yeni mesaj
core-notify-received-message = Bir mesaj aldın

core-pins-pin-up-chats-unpin = En fazla { $max } sohbet sabitleyebilirsin; önce birinin sabitlemesini kaldır
core-pins-chat-not-pinned = Bu sohbet sabitlenmemiş

core-profile-relays-one-vector-read = Rölelerindeki profilin Vector'ın okuyabileceği türden değil, bu yüzden olduğu gibi bırakıldı
core-profile-find-profile-relays = Profilin rölelerinde bulunamadı
core-profile-read-profile-from-relays = Profilin rölelerinden okunamadı

core-rail-arranged-newer-version-vector = Bu şerit Vector'ın daha yeni bir sürümüyle düzenlenmiş
core-rail-holds-most-folders = Bir şerit en fazla { $max } klasör alabilir
core-rail-no-such-folder = Böyle bir klasör yok
core-rail-no-such-row = Böyle bir satır yok
core-rail-no-such-community = Böyle bir topluluk yok

core-download-file-exceeds-maximum-download = Dosya en büyük indirme boyutunu aşıyor
core-download-cancelled = İndirme iptal edildi
core-download-failed-prepare-download = İndirme hazırlanamadı
core-download-failed-save-download = İndirme kaydedilemedi

core-expiry-message-already-expired = Bu mesajın süresi zaten doldu

core-signer-network-changed-try-again = Ağ değişti. Tekrar dene.
core-signer-connected-yet = İmzalayıcın henüz bağlı değil.
core-signer-invalid-bunker-url = Geçersiz bunker adresi: { $error }

core-start-pinned = Bu sabitlenemez
core-start-pins-were-arranged-newer = Sabitlemelerin daha yeni bir Vector ile düzenlenmiş; değiştirmek için güncelle
core-start-holds-up-pins = Başlangıç en fazla { $max } sabitleme alır

core-sync-archive-full-chats = Arşiv dolu (en fazla { $max } sohbet)
core-sync-still-syncing-settings-try = Ayarların hâlâ eşitleniyor, birazdan tekrar dene
core-sync-list-full-would-no = Bu liste dolu: artık tek bir olaya sığmaz

core-tor-exit-timed-out-reaching = Tor çıkışı bu sunucuya ulaşırken zaman aşımına uğradı.
core-tor-timed-out-building-path = Tor yol kurarken zaman aşımına uğradı. Tekrar dene.
core-tor-server-refused-connection-from = Bu sunucu Tor'dan gelen bağlantıyı reddetti.
core-tor-no-tor-exit-allows = Hiçbir Tor çıkışı bu porta izin vermiyor.
core-tor-exit-find-server = Tor çıkışı bu sunucuyu bulamadı.
core-tor-exit-reach-server = Tor çıkışı bu sunucuya ulaşamadı.
core-tor-server-closed-connection = Bu sunucu bağlantıyı kapattı.
core-tor-relays-busy-try-again = Tor röleleri meşgul. Tekrar dene.
core-tor-onion-service-found = Bu onion hizmeti bulunamıyor.
core-tor-onion-service-online-right = Bu onion hizmeti şu an çevrimiçi değil.
core-tor-reach-onion-service = Bu onion hizmetine ulaşılamadı.
core-tor-onion-service-answered-incorrectly = Bu onion hizmeti hatalı yanıt verdi.
core-tor-onion-service-needs-key = Bu onion hizmeti, Vector'da olmayan bir anahtar gerektiriyor.
core-tor-onion-address-valid = Bu onion adresi geçerli değil.
core-tor-reach-server = Tor bu sunucuya ulaşamadı.
core-tor-needs-data-directories = Tor'un veri klasörlerine ihtiyacı var.
core-tor-timed-out-after = Tor { $seconds } sn sonra zaman aşımına uğradı.
core-tor-closed-connection = Tor bağlantıyı kapattı.
core-tor-program-port-tor = Bu porttaki program Tor değil.
core-tor-refused-vector-connection = Tor, Vector'ın bağlantısını reddetti.
core-tor-answered-incorrectly = Tor hatalı yanıt verdi.
core-tor-exit-policy-refused-connection = Tor'un çıkış politikası bu bağlantıyı reddetti.
core-tor-exit-reach-server-network = Tor çıkışı bu sunucunun ağına ulaşamadı.
core-tor-onion-service-descriptor-invalid = Bu onion hizmetinin tanımlayıcısı geçersiz.
core-tor-waiting-tor-port-open = { $port } portunda Tor bekleniyor. Tor Browser'ı aç veya tor'u başlat.
core-tor-waiting-tor-open-tor = Tor bekleniyor. Tor Browser'ı aç veya tor'u başlat.
core-tor-vector-built-without-tor = Vector `tor` özelliği olmadan derlendi.
core-tor-install-via-brew-install = `brew install obfs4proxy` ile kur.
core-tor-install-via-apt-install = `apt install obfs4proxy` ile (veya dağıtımının paket yöneticisiyle) kur.
core-tor-download-obfs4proxy-exe-from = `obfs4proxy.exe` dosyasını torproject.org'dan indir ve PATH'e ekle.
core-tor-obfs4-supported-android-yet = Obfs4 henüz Android'de desteklenmiyor.
core-tor-install-obfs4proxy-platform-add = Platformun için `obfs4proxy` kur ve PATH'e ekle.
core-tor-obfs4-bridges-configured-but = Obfs4 köprüleri yapılandırıldı ama `obfs4proxy` (veya `lyrebird`) bulunamadı. { $hint }
core-tor-not-running = Tor çalışmıyor

core-transfer-code-look-right-number = Bu kod doğru görünmüyor. Bir sayı ve üç kelimeden oluşur, örneğin 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" kod kelimelerinden biri değil. Yazımını kontrol et.
core-transfer-account-no-key-device = Bu hesabın bu cihazda taşınacak bir anahtarı yok
core-transfer-newer-transfer-replaced-one = Daha yeni bir aktarım bunun yerini aldı
core-transfer-no-transfer-running = Çalışan bir aktarım yok
core-transfer-codes-match-check-code = Kodlar eşleşmedi. Kodu kontrol edip tekrar dene.
core-transfer-another-device-tried-use = Başka bir cihaz bu kodu kullanmaya çalıştı, bu yüzden aktarım durdu. Yeni bir kodla baştan başla.
core-transfer-both-devices-signed-new = İki cihazda da oturum açık. Yeni cihazda, giriş ekranında Başka bir cihazla giriş yap'ı seç.
core-transfer-neither-device-signed-signed = Hiçbir cihazda oturum açık değil. Oturum açık olan cihazında Ayarlar'ı aç ve Başka bir cihazda giriş yap'ı seç.
core-transfer-other-device-running-different = Diğer cihaz Vector'ın farklı bir sürümünü çalıştırıyor. İkisini de güncelleyip tekrar dene.
core-transfer-declined-other-device = Aktarım diğer cihazında reddedildi.
core-transfer-account-arrive-intact-nothing = Hesap bozulmadan ulaşmadı, bu yüzden hiçbir şey kaydedilmedi. Tekrar dene.
core-transfer-number-entered-wrong-too = Sayı çok fazla kez yanlış girildi. Baştan başla.
core-transfer-something-went-wrong-between = Cihazlar arasında bir şeyler ters gitti. Tekrar dene.
core-transfer-both-devices-same-side = İki cihaz da aktarımın aynı tarafında. Biri oturum açık, diğeri yeni olmalı.
core-transfer-the-number-was-entered-wrong-too = Sayı diğer cihazında çok fazla kez yanlış girildi. Baştan başla.
core-transfer-other-device-stopped-waiting = Diğer cihazın beklemeyi bıraktı. Baştan başla.
core-transfer-cancelled-other-device = Aktarım diğer cihazında iptal edildi.
core-transfer-lost-connection-relays-check = Rölelerle bağlantı koptu. Bağlantını ve cihazın saatinin doğru olduğunu kontrol et.
core-transfer-nothing-happened-while-transfer = Bir süredir hiçbir şey olmadı, bu yüzden aktarım durdu. Hazır olduğunda baştan başla.
core-transfer-code-expired-start-again = Kodun süresi doldu. Yeni bir kod için baştan başla.
core-transfer-reach-relays-check-connection = Rölelere ulaşılamadı. Bağlantını kontrol edip tekrar dene.

core-network-valid-server-address = Bu geçerli bir sunucu adresi değil.
core-network-enter-b32-i2p-address = Bir .b32.i2p adresi gir.
core-network-enter-onion-address = Bir .onion adresi gir.
core-network-addresses-supported-yet = { $kind } adresleri henüz desteklenmiyor.
core-network-already-running = Bir ağ zaten çalışıyor.
core-network-add-up-8-outproxies = En fazla 8 çıkış vekili ekleyebilirsin.
core-network-enter-name-up-32 = En fazla 32 karakterlik bir ad gir.
core-network-enter-b32-i2p-i2p = Bir .b32.i2p veya .i2p adresi gir.
core-network-outproxy-already-list = Bu çıkış vekili zaten listede.
core-network-keep-one-outproxy-turn = Bir çıkış vekilini açık tut veya Yalnızca I2P'yi aç.
core-network-save-applies-until-vector = Bu kaydedilemedi. Vector yeniden başlayana kadar geçerli olur.
core-network-i2p-address = I2P adresi
core-network-vector-still-connecting = Vector hâlâ bağlanıyor.
core-network-still-connecting = { $network } hâlâ bağlanıyor.
core-network-cant-reach-tor = 127.0.0.1:{ $port } adresindeki Tor'a ulaşılamıyor.
core-network-i2p-name-router-address = Bu I2P adı yönlendiricinin adres defterinde yok. Onun .b32.i2p adresini kullan.
core-network-i2p-address-online-right = Bu I2P adresi şu an çevrimiçi değil.
core-network-outproxy-reach-server = { $name } çıkış vekili bu sunucuya ulaşamadı.
core-network-no-outproxy-here-allows = Buradaki hiçbir çıkış vekili { $port } portuna izin vermiyor.
core-network-timed-out = Zaman aşımı.
core-network-use-wss-ws-i2p = wss:// kullan; .i2p veya .onion adresi için ws:// kullan.
core-network-relay-url-must-include = Röle adresi bir ana bilgisayar içermeli
core-network-server-only-reachable-over = Bu sunucuya yalnızca { $network } üzerinden ulaşılabiliyor.
core-network-vector-reach-addresses-yet = Vector henüz { $network } adreslerine ulaşamıyor.
core-network-i2p-only-server-off = Yalnızca I2P açık, bu yüzden bu sunucu kapalı.
core-network-i2p-reach-bare-ip = I2P çıplak bir IP adresine ulaşamaz.
core-network-local-addresses-reachable-over = Yerel adreslere I2P üzerinden ulaşılamaz.
core-network-blocked = Engellendi: { $detail }
core-network-inside = { $network } içinde
core-network-through = { $address } üzerinden
core-network-through-tor = Tor üzerinden
core-network-through-outproxy = { $name } çıkış vekili üzerinden
core-network-through-an-outproxy = Bir çıkış vekili üzerinden
core-network-build-include = Bu sürüm { $network } içermiyor.
core-network-look-up-i2p-only = Yalnızca I2P modunda aranamaz.
core-network-relay-list = Bu röle bir { $noun } belirtmiyor.
core-network-relay-lists = Bu röle bir { $noun } belirtiyor.
core-network-checked-serves = Denetlendi. { $host } sunuyor.
core-network-address-serve-vector-use = Bu adres { $host } sunmuyor. Vector bunu kullanmayacak.
core-network-connect-check-address = Bu adresi denetlemek için { $network } ağına bağlan.
core-network-server-no-yet = Bu sunucunun henüz { $address } yok.
core-network-cancelled = İptal edildi.

core-wallpaper-image-too-large-mb = Görsel çok büyük ({ $size } MB). Duvar kâğıtları en fazla { $max } MB olabilir.
core-wallpaper-wallpapers-must-image-files = Duvar kâğıtları görsel dosyası olmalı.
core-wallpaper-svg-too-complex-use = Bu SVG duvar kâğıdı olarak kullanılamayacak kadar karmaşık.
core-wallpaper-no-wallpaper-preview-publish = Yayımlanacak duvar kâğıdı önizlemesi yok. Önce bir görsel seç.
core-wallpaper-upload-failed = Duvar kâğıdı yüklenemedi: { $error }
core-wallpaper-send-wallpaper-check-relays = Duvar kâğıdı gönderilemedi. Senin ve kişinin ortak rölelerine ulaşılabildiğini kontrol edip tekrar dene. ({ $error })
core-wallpaper-download-failed = Duvar kâğıdı indirilemedi: { $error }
core-wallpaper-remove-wallpaper-check-relays = Duvar kâğıdı kaldırılamadı. Senin ve kişinin ortak rölelerine ulaşılabildiğini kontrol edip tekrar dene. ({ $error })

core-permission-read-clipboard = Panoyu Oku
core-permission-write-clipboard = Panoya Yaz
core-permission-autoplay-media = Otomatik Oynatma
core-permission-screen-capture = Ekran Yakalama
core-permission-midi-devices = MIDI Cihazları
core-permission-keep-screen = Ekranı Açık Tut
core-permission-speaker-selection = Hoparlör Seçimi
core-permission-light-sensor = Işık Sensörü
core-permission-access-microphone-voice-chat = Sesli sohbet veya kayıt için mikrofonuna eriş
core-permission-access-camera-video-calls = Görüntülü aramalar veya fotoğraflar için kameranı kullan
core-permission-access-device-location = Cihazının konumuna eriş
core-permission-read-text-from-clipboard = Panondaki metni oku
core-permission-copy-text-clipboard = Panona metin kopyala
core-permission-enter-fullscreen-mode = Tam ekran moduna geç
core-permission-automatically-play-audio-video = Ses ve videoyu otomatik oynat
core-permission-capture-screen-window = Ekranını veya pencereni yakala
core-permission-connect-midi-instruments-controllers = MIDI enstrümanlarına ve denetleyicilerine bağlan
core-permission-play-video-floating-window = Videoyu yüzen pencerede oynat
core-permission-prevent-screen-from-sleeping = Ekranının uykuya geçmesini engelle
core-permission-choose-which-speaker-use = Ses için hangi hoparlörün kullanılacağını seç
core-permission-detect-device-acceleration-movement = Cihazın ivmesini ve hareketini algıla
core-permission-detect-device-rotation-orientation = Cihazın dönüşünü ve yönünü algıla
core-permission-access-compass-magnetic-field = Pusula ve manyetik alan verilerine eriş
core-permission-detect-ambient-light-levels = Ortam ışığı düzeyini algıla
core-permission-connect-bluetooth-devices = Bluetooth cihazlarına bağlan
core-permission-camera = Kamera
core-permission-location = Konum
core-permission-fullscreen = Tam Ekran
core-permission-accelerometer = İvmeölçer
core-permission-gyroscope = Jiroskop
core-permission-magnetometer = Manyetometre
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Bir listeleme uygulama kimliğini korur
core-miniapp-only-publisher-edit-listing = Bu listelemeyi yalnızca yayımcısı düzenleyebilir
core-miniapp-realtime-unavailable = Gerçek zamanlı kullanılamıyor: { $error }
core-miniapp-not-community-channel = Bir topluluk kanalı değil
core-miniapp-invalid-mini-app = Geçersiz Mini Uygulama: { $error }
core-miniapp-invalid-manifest-too-large = Geçersiz manifest: çok büyük
core-miniapp-invalid-manifest = Geçersiz manifest: { $error }
core-search-prepare-failed = Arama sorgusu hazırlanamadı: { $error }
core-search-query-failed = Arama sorgusu çalıştırılamadı: { $error }
