### tr: machine-drafted, awaiting review by native speakers.
core-upload-stalled-accepted-nothing-bytes = Yükleme takıldı: { $server } sunucusu { $seconds } saniyedir veri almıyor ({ $total } baytın { $sent } baytı gönderildi)
core-upload-stalled-received-all-bytes = Yükleme takıldı: { $server } sunucusu { $total } baytın tamamını aldı ama { $seconds } saniye içinde yanıt vermedi
core-upload-request-failed = Yükleme isteği gönderilemedi: { $error }
core-upload-no-upload-attempts-were = Yükleme hiç denenmedi
core-upload-accepted-upload-but-blob = { $server } sunucusu dosyayı aldı ama geri vermiyor
core-upload-no-media-server-configured = Ayarlı medya sunucusu yok.
core-upload-accept-files = { $host } sunucusu { $kind } dosyalarını kabul etmiyor.
core-upload-refused-files-before = { $host } sunucusu daha önce { $size } boyutundaki dosyaları reddetti.
core-upload-today-upload-allowance-used = { $host } sunucusundaki bugünkü { $limit } yükleme hakkın doldu (şimdiye kadar { $used } yükledin). Hakkın UTC ile gece yarısı yenilenir.
core-upload-today-s-upload-allowance-on-is = { $host } sunucusundaki bugünkü yükleme hakkın doldu. Hakkın UTC ile gece yarısı yenilenir.
core-upload-storage-full-delete-some = { $host } sunucusundaki alanın doldu ({ $used } / { $limit }). Oradan dosya sil veya başka bir sunucu kullan.
core-upload-storage-full = { $host } sunucusundaki alanın doldu.
core-upload-allows-files-up-account = { $host } sunucusu, hesabın için en fazla { $limit } boyutunda dosyalara izin veriyor.
core-upload-accept-file-large = { $host } sunucusu bu kadar büyük dosyaları kabul etmiyor.
core-upload-accept-kind-file = { $host } sunucusu bu dosya türünü kabul etmiyor.
core-upload-only-takes-uploads-from = { $host } sunucusu yalnızca tanıdığı Vector hesaplarından dosya kabul ediyor. { $detail }
core-upload-rate-limiting-try-again = { $host } sunucusuna çok hızlı istek gönderdin. { $seconds } saniye sonra tekrar dene.
core-upload-is-rate-limiting-you-try-again = { $host } sunucusuna çok hızlı istek gönderdin. Birazdan tekrar dene.
core-upload-out-space = { $host } sunucusunda yer kalmadı.
core-upload-blocked-file = { $host } sunucusu bu dosyayı engellemiş.
core-upload-vector-checking-time-relays = Vector saati rölelerinden doğruluyor. Birazdan tekrar dene.
core-upload-turn-decentralised-clock-settings = Ayarlar'dan “Merkeziyetsiz saat” seçeneğini aç veya bu cihazın saatini otomatik güncellenecek şekilde ayarla.
core-upload-rejected-upload-signature-timestamp = { $host } sunucusu yükleme imzasının saatini reddetti. Bu cihazın saati yanlış olabilir.
core-upload-rejected-upload-authorization = { $host } sunucusu yükleme iznini reddetti ({ $detail }).
core-upload-hit-internal-error = { $host } sunucusunda bir iç hata oluştu.
core-upload-refused-vector-upload-signature = { $host } sunucusu Vector'ın yükleme imzasını reddetti ({ $detail }).
core-upload-having-trouble-http = { $host } sunucusunda sorun var (HTTP { $status }).
core-upload-request-failed-short = Yükleme isteği gönderilemedi
core-upload-cancelled = Yükleme iptal edildi
core-upload-stalled = Yükleme takıldı
core-upload-stopped-accepting-file-mid = { $host } sunucusu dosyayı yarıda bıraktı.
core-upload-could-not-reached = { $host } sunucusuna ulaşılamadı.
core-upload-altered-file-instead-storing = { $host } sunucusu dosyayı olduğu gibi saklamadı, değiştirdi.
core-upload-no-media-server-is-configured-add = Ayarlı medya sunucusu yok. Ayarlar → Ağ bölümünden ekleyebilirsin.
core-upload-no-media-server-accepted = Hiçbir medya sunucusu dosyayı kabul etmedi:
core-upload-i2p-only-media-servers = “Yalnızca I2P” açık, bu yüzden medya sunucuların kapalı.
core-upload-take-uploads-from-account = { $host } sunucusu bu hesaptan dosya kabul etmiyor.
core-upload-allows-files-up = { $host } sunucusu en fazla { $bytes } boyutunda dosyalara izin veriyor.
core-upload-invalid-server-url = Geçersiz sunucu adresi: { $error }
core-upload-clock-slow = { $host } sunucusuna göre bu cihazın saati yaklaşık { $span } geri. { $hint }
core-upload-clock-fast = { $host } sunucusuna göre bu cihazın saati yaklaşık { $span } ileri. { $hint }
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
core-media-server-url-cannot-empty = Adres boş olamaz
core-media-server-url-must-use-https = Adres https:// veya http:// ile başlamalı
core-media-server-url-must-include-host = Adreste bir sunucu adı olmalı
core-media-server-invalid-url = Geçersiz adres: { $error }
core-reaction-message-reached-reaction-limit = Bu mesaj daha fazla tepki alamaz
core-reaction-used-all-new-reactions = Bu mesaja ekleyebileceğin yeni tepki kalmadı
core-call-calls-not-available = Aramalar kullanılamıyor
core-call-voice-available-platform-yet = Ses kanalları bu platformda henüz kullanılamıyor
core-call-not-available-platform = Bu platformda kullanılamıyor
core-call-not-valid-npub = Geçerli bir npub değil
core-call-leave-voice-channel-first = Önce ses kanalından ayrıl
core-call-already-call = Zaten bir aramadasın
core-call-no-incoming-call-accept = Cevaplanacak bir arama yok
core-call-no-call = Arama yok
core-call-they-cannot-receive-video = Karşı taraf görüntü alamıyor
core-call-their-vector-cannot-play = Karşı tarafın Vector sürümü videonu oynatamıyor. Daha yeni bir sürüm oynatabilir.
core-call-screen-recording-off-vector = Sistem ayarlarında Vector'ın ekran kaydı izni kapalı
core-voice-not-call = Bu aramada değilsin
core-voice-unavailable = Ses kullanılamıyor: { $error }
core-voice-end-call-first = Önce aramanı bitir
core-voice-channel = Bu bir ses kanalı değil
core-voice-channel-key-hasn-arrived = Bu kanalın anahtarı henüz ulaşmadı
core-voice-connect-channel = Bu kanala bağlanamazsın
core-voice-share-video-channel = Bu kanalda görüntü paylaşamazsın
core-voice-not-in-that-call = O aramada değilsin
core-voice-moderator-muted-call = Bir moderatör bu aramada mikrofonunu kapattı
core-voice-moderator-deafened-call = Bir moderatör seni bu aramada sağırlaştırdı
core-voice-video-ready-call-yet = Bu aramada görüntü henüz hazır değil
core-voice-they-share-video-here = Karşı taraf burada görüntü paylaşamaz
core-voice-no-such-channel = Böyle bir kanal yok
core-preset-one-message = { $count ->
    [one] tek mesajda { $count } kez
   *[other] tek mesajda { $count } kez
}
core-preset-window = { $count ->
    [one] bu süre içinde { $count } kez
   *[other] bu süre içinde { $count } kez
}
core-preset-trips = Eşik: { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] Listede { $count } sözcük var. Araya * koymadıkça yalnızca tam sözcükler yakalanır.
   *[other] Listede { $count } sözcük var. Araya * koymadıkça yalnızca tam sözcükler yakalanır.
}
core-preset-link-domains = Bağlantı alan adları
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } alan adı engellendi, alt alan adları dahil.
   *[other] { $count } alan adı engellendi, alt alan adları dahil.
}
core-preset-same-message-repeated = Aynı mesajın tekrarı
core-preset-one-account-posting-same = Bir hesap { $minutes ->
    [one] { $minutes } dakika
   *[other] { $minutes } dakika
} içinde aynı şeyi tekrar tekrar gönderdiğinde. Büyük/küçük harf, noktalama ve rakamlar sayılmaz; bunları değiştirmek işe yaramaz.
core-preset-one-account-posting-the-same-thing = Bir hesap aynı şeyi tekrar tekrar gönderdiğinde. Büyük/küçük harf, noktalama ve rakamlar sayılmaz; bunları değiştirmek işe yaramaz.
core-preset-posting-too-fast = Çok hızlı mesaj atma
core-preset-one-account-messages-counted = Bir hesabın { $seconds ->
    [one] { $seconds } saniye
   *[other] { $seconds } saniye
} içinde attığı mesajların sayısı. İçeriği fark etmez.
core-preset-mass-tagging = Toplu etiketleme
core-preset-how-many-distinct-people = Bir mesajda kaç FARKLI kişinin etiketlendiği. Aynı kişiyi defalarca etiketlemek bir sayılır.
core-preset-many-accounts-one-line = Çok hesap, tek mesaj
core-preset-more-separate-accounts-posting = { $count } veya daha fazla farklı hesap aynı anda aynı mesajı gönderiyor. Tipik bir baskın.
core-preset-join-flood = Toplu katılım
core-preset-more-joins-within-minutes = { $minutes ->
    [one] { $minutes } dakika
   *[other] { $minutes } dakika
} içinde { $count } veya daha fazla kişi katıldığında.
core-preset-new-account = Yeni hesap
core-preset-joined-less-than-hours = Katılalı { $hours ->
    [one] { $hours } saat
   *[other] { $hours } saat
} bile olmadı.
core-preset-barely-posted = Neredeyse hiç yazmamış
core-preset-posted-most = { $count ->
    [one] En fazla { $count } mesaj yazmış.
   *[other] En fazla { $count } mesaj yazmış.
}
core-preset-someone-posts-word-from = Biri listendeki bir sözcüğü yazdığında.
core-preset-words-catch = Yakalanacak sözcükler
core-preset-one-per-line-use = Her satıra bir tane. Daha uzun sözcüklerin içinde de yakalamak için *sözcük* biçiminde yaz.
core-preset-someone-posts-link-domain = Biri listendeki bir alan adının bağlantısını paylaştığında.
core-preset-domains-block = Engellenecek alan adları
core-preset-one-per-line-matches = Her satıra bir tane. Alt alan adları da engellenir.
core-preset-one-account-posting-same-thing-over-over = Bir hesap yarım saat içinde aynı şeyi tekrar tekrar gönderdiğinde. Büyük/küçük harf, noktalama ve rakamlar sayılmaz; bunları değiştirmek işe yaramaz.
core-preset-one-message-naming-crowd = Tek mesajda bir sürü kişinin etiketlenmesi. Farklı kişiler sayılır: bir kişiyi yirmi kez etiketlemek can sıkıcıdır ama baskın değildir.
core-preset-one-account-posting-faster = Bir hesap, bir insanın yazabileceğinden daha hızlı mesaj attığında; ne yazdığı fark etmez. Metni her seferinde azıcık değiştiren spam'cileri yakalar.
core-preset-over-how-many-seconds = Kaç saniyede
core-preset-span-counts-within-10 = Mesajların sayıldığı süre. 10 ani bir yağmuru, 60 uzun süren bir akını yakalar.
core-preset-separate-accounts-posting-same = Farklı hesaplar aynı anda aynı mesajı gönderiyor. Tipik bir baskın.
core-preset-vector-defaults = Vector varsayılanları
core-preset-raid-detection-running-here = Baskın koruması burada zaten çalışıyor. Açıp tüm kuralları okuyabilir veya kendi sürümünü kaydedebilirsin.
core-preset-swarm-fresh-accounts-posting = Aynı mesajı atan bir sürü yeni hesap
core-preset-built-anti-raid-policy = Yerleşik baskın koruması: Baskınları erkenden fark eder ve hemen müdahale edebilmen için sana şüphelilerin listesini verir.
core-preset-what-these-rules-do = Bu kurallar ne yapıyor?
core-preset-every-rule-runs-here = Burada çalışan tüm kurallar, sırasıyla.
core-preset-how-much-takes-trip = Bir kuralın devreye girmesi için ne kadar gerektiği ve sonucun ne kadar kesin olduğu.
core-preset-scam-links = Dolandırıcılık bağlantıları
core-preset-blocks-link-shorteners-redirectors = Dolandırıcıların arkasına saklandığı kısa bağlantıları ve yönlendirmeleri engeller.
core-preset-claim-airdrop-bit-ly = Airdrop'unu almak için: bit.ly/…
core-preset-only-catches-shorteners-bundled = Yalnızca hazır listedeki bağlantı kısaltıcıları ve eklediğin alan adlarını yakalar.
core-preset-also-block-these-domains = Şu alan adlarını da engelle
core-preset-one-per-line-bundled = Her satıra bir tane. Hazır bağlantı kısaltıcı listesi her zaman geçerlidir.
core-preset-never-flag-these-domains = Bu alan adlarını asla işaretleme
core-preset-own-links-docs-anything = Kendi sitelerin, belgelerin, güvendiğin her şey.
core-preset-no-spam = Spam'e hayır
core-preset-same-message-over-over = Aynı mesaj, tek bir hesaptan veya birçok hesaptan defalarca.
core-preset-same-pitch-twelve-times = Aynı reklam, on iki kez
core-preset-counts-shapes-not-words = Sözcükleri değil kalıbı sayar: harfleri, noktalamayı veya rakamları değiştirmek spam'cinin işine yaramaz.
core-preset-word-filter = Sözcük filtresi
core-preset-any-list-words-choose = Kendi seçtiğin sözcükler; istediğin kanalları hariç tutabilirsin.
core-preset-spoilers-slurs-scam-phrase = Spoiler'lar, hakaretler veya bir dolandırıcı cümlesi
core-preset-whole-words-default-filtering = Normalde tam sözcükleri yakalar: “kar” sözcüğünü filtrelersen “karpuz” etkilenmez.
core-preset-allowed-these-channels = Bu kanallarda serbest
core-preset-filter-ignores-these-channels = Filtre bu kanallara hiç bakmaz.
core-preset-mass-tagging-name = Toplu etiketleme
core-preset-one-message-names-crowd = Bir kişiyi değil, bir sürü kişiyi birden etiketleyen mesaj.
core-preset-post-tagging-twelve-people = On iki kişiyi birden etiketleyen bir mesaj
core-preset-counts-distinct-people-per = Mesaj başına farklı kişileri sayar: bir kişiyi yirmi kez etiketlemek, bir kişi sayılır.
core-preset-announcement-channels-where-tagging = Herkesin etiketlenmesinin normal olduğu duyuru kanalları.
core-preset-rate-limit = Hız sınırı
core-preset-too-many-messages-too = Bir hesabın çok kısa sürede çok fazla mesaj atması; ne yazdığı fark etmez.
core-preset-twelve-messages-ten-seconds = On saniyede on iki mesaj
core-preset-counts-messages-not-content = İçeriği değil mesaj sayısını ölçer. Hareketli bir kanalda hızlı yazan biri de takılabilir, açmadan önce önizle.
core-preset-start-from-scratch = Sıfırdan başla
core-preset-empty-policy-name-add = Boş bir politika. Ad ver, istediğin kuralları ekle, çalıştırmadan önce önizle.
core-preset-whatever-community-actually-needs = Bu topluluğun gerçekten neye ihtiyacı varsa
core-preset-policy-no-rules-catches = Kuralsız bir politika hiçbir şey yakalamaz; önizlemede de bunu görürsün.
core-preset-policy-name = Politika adı
core-preset-what-will-see-list = Listede göreceğin ad.
core-preset-add-many-like-any = İstediğin kadar ekle. Tek birine takılmak yeter.
core-preset-these-channels-ignored-entirely = Bu kanallara hiç bakılmaz.
core-preset-new-policy = Yeni politika
core-preset-words = Sözcükler
core-preset-patterns = Kalıplar
core-preset-rules = Kurallar
core-preset-expressions = { $count ->
    [one] Her mesajda { $count } kalıp aranır.
   *[other] Her mesajda { $count } kalıp aranır.
}
core-preset-hits = { $count ->
    [one] { $count } kez
   *[other] { $count } kez
}
core-preset-then = { $first }, ardından { $next }
core-policy-posted-same-message-other = { $count ->
    [one] { $count } üyeyle
   *[other] { $count } üyeyle
} aynı mesajı gönderdi: “{ $quoted }”
core-policy-joined-burst = { $count } kişilik toplu bir katılımla geldi
core-policy-barely-posted = Neredeyse hiç yazmamış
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
core-policy-used-time = Kullandığı söz: { $name } { $count ->
    [one] (bir kez)
   *[other] ({ $count } kez)
}
core-policy-matched-rule = Takıldığı kural: { $rule }
core-policy-long-standing-member = Eski üye
core-policy-sent-messages = { $seconds } saniyede { $count ->
    [one] { $count } mesaj
   *[other] { $count } mesaj
} gönderdi
core-raid-community-owner = Topluluk kurucusu
core-raid-holds-role = Bir rolü var
core-raid-posted-same-message-other = { $count ->
    [one] { $count } üyeyle
   *[other] { $count } üyeyle
} aynı mesajı gönderdi
core-raid-joined-last-24h = Son 24 saatte katıldı
core-raid-never-posted = Hiç yazmamış
core-raid-only-message = Yalnızca { $count ->
    [one] { $count } mesaj
   *[other] { $count } mesaj
}
core-raid-repeats-one-message = Tek bir mesajı tekrarlıyor
core-raid-long-standing-active-member = Eski, aktif üye
core-raid-varied-conversation-history = Farklı farklı şeyler yazmış
core-community-svg-supported-community-icons = SVG, topluluk simgeleri veya afişleri için desteklenmiyor
core-community-relay-stopped-answering = Röle yanıt vermeyi bıraktı
core-community-still-connecting-wait-moment = { $network } hâlâ bağlanıyor. Biraz bekleyip tekrar dene.
core-community-none-community-relays-reachable = Bu topluluğun hiçbir rölesine { $network } üzerinden ulaşılamıyor.
core-community-no-relay-accepted-event = Hiçbir röle bunu kabul etmedi
core-community-no-relay-accepted-the-event-within = Hiçbir röle { $seconds } saniye içinde kabul etmedi
core-community-only-community-staff-hold = Bu topluluğun yazma anahtarı yalnızca yetkililerde var. Bir yöneticiden sana rolünü yeniden vermesini iste
core-community-already-invite-link-labeled = “{ $label }” etiketli bir davet bağlantın zaten var. Başka bir etiket seç.
core-community-needs-permission = Bunun için “{ $permission }” izni gerekir: { $action }
core-community-category-needs-name = Kategoriye bir ad ver
core-community-holds-most-categories = Bir toplulukta en fazla { $max } kategori olabilir
core-community-no-room-another-category = Yeni kategori için yer kalmadı
core-community-no-room-between-those = Bu iki kategorinin arasına başka bir şey sığmıyor
core-community-no-room-between-those-channels = Bu iki kanalın arasına başka bir şey sığmıyor
core-community-category-sets-own-permissions = Bu kategorinin kendi izinleri var. İçinde kanal açmak için oradaki “Rolleri yönet” izni gerekir
core-community-duplicate-private-channel-read = Okuyamadığın özel bir kanalı çoğaltamazsın
core-community-channel-permissions-set-above = Bu kanalın izinlerini senden üstteki biri ayarlamış; yalnızca senden üstte biri çoğaltabilir
core-community-channel-made-but-not = Kanal oluşturuldu ama her şey kopyalanamadı: { $error }
core-community-no-room-order-these = Bunları sıralayacak yer kalmadı
core-community-making-channel-private-needs = Bir kanalı özel yapmak için topluluğun yeni rollere geçmiş olması gerekir
core-community-only-edit-private-channel = Özel bir kanalı düzenlemek için o kanalı okuyabiliyor olmalısın
core-community-turn-view-channel-back = Bu kanalı herkese açık yapmadan önce “Kanalı görüntüle” iznini herkes için yeniden aç
core-community-channel-public-every-member = Kanal herkese açık: tüm üyeler zaten okuyabiliyor
core-community-channel-is-public-every-member-already = Kanal herkese açık: tüm üyeler zaten okuyabiliyor
core-community-not-authorized-manage-channel = Bu kanala kimin erişeceğini yönetme iznin yok
core-community-channel-no-permission-less = Bu kanalın verilebilecek bir erişim rolü yok
core-community-channel-public-there-no = Kanal herkese açık, geri alınacak bir erişim yok
core-community-owner-supreme-cannot-removed = Kurucu topluluktan çıkarılamaz
core-community-channel-access-role-not = Bu kanalın erişim rolü henüz yüklenmedi. Birazdan tekrar dene
core-community-we-hold-no-key = Bu kanalın anahtarı bu cihazda yok, bu yüzden yenilenemiyor
core-community-roster-read-whole-no = Üye listesi eksiksiz okunamadı, bu yüzden henüz hiçbir kanalın anahtarı yenilenmedi
core-community-the-roster-couldn-t-be-read = Üye listesi eksiksiz okunamadı, bu yüzden henüz hiçbir kanalın anahtarı yenilenmedi. Bir sonraki eşitlemede yeniden denenecek
core-community-too-many-invite-links = Eşitlenecek çok fazla davet bağlantısı var. Önce birkaçını iptal et veya süresinin dolmasını bekle
core-community-private-channel-key-not = Bu özel kanalın anahtarı henüz gelmedi
core-community-copy-invite-list-read = Davet listenin bir kopyası okunamadı, bu yüzden üzerine yazılmadı: { $error }
core-community-channel-pins-sealed-under = Bu kanaldaki sabitlenen mesajlar sende olmayan bir anahtarla korunuyor. Yeni bir mesaj sabitlersen onlar silinir
core-community-channel-already-holds-pins = Bu kanalda zaten { $max } sabitlenen mesaj var. Önce birini kaldır
core-dm-already-holds-pins = Bu sohbette zaten { $max } sabitlenen mesaj var. Önce birini kaldır.
core-community-message-not-found-device = Mesaj bu cihazın geçmişinde bulunamadı
core-community-message-wrap-no-longer = Bu topluluğun rölelerinde bu mesaj artık yok
core-community-message-from-key-epoch = Bu mesaj eski bir anahtarla şifrelenmiş ve o anahtar artık bu cihazda yok
core-community-message-seal-form-cannot = Bu mesaj, imzalanma biçimi yüzünden sabitlenemiyor
core-community-message-proof-did-not = Bu mesajın gerçekliği doğrulanamadı
core-community-message-from-root-epoch = Bu mesaj eski bir topluluk anahtarıyla şifrelenmiş ve o anahtar artık bu cihazda yok
core-community-no-invite-list-found = İptal edilecek davet bulunamadı
core-community-control-plane-read-whole = Topluluk kayıtları eksiksiz okunamadı
core-community-invite-expired = Bu davetin süresi dolmuş
core-community-invite-link-been-revoked = Bu davet bağlantısı iptal edilmiş
core-community-invite-bundle-not-found = Davet, rölelerde bulunamadı
core-community-timed-out-here-until = Burada geçici olarak susturuldun (bitiş: { $time })
core-community-not-authorized-kick-member = Bu üyeyi atma iznin yok
core-community-only-time-out-members = “Üyeleri geçici sustur” izniyle yalnızca kendinden alttaki üyeleri susturabilirsin
core-community-nickname-hold-line-breaks = Takma adda satır sonu veya özel denetim karakterleri olamaz
core-community-nickname-most-characters = Takma ad en fazla { $max } karakter olabilir
core-community-change-nickname-here = Burada takma adını değiştiremezsin
core-community-only-change-nicknames-members = “Takma adları yönet” izniyle yalnızca kendinden alttaki üyelerin takma adını değiştirebilirsin
core-community-do-not-outrank-member = Bu üye senden aşağıda değil
core-community-rescuing-stranded-members-requires = Erişimi kopan üyeleri geri getirmek için topluluğun kurucusu olman veya “Üyeleri yasakla” iznine sahip olman gerekir
core-community-rescue-requires-split-community = Geri getirme yalnızca ikiye bölünmüş topluluklarda yapılabilir
core-community-dissolved-accepts-no-new = Bu topluluk kapatıldı, artık moderasyon işlemi yapılamaz
core-community-hide-message-channel = Bu mesajı bu kanalda gizleyemezsin
core-community-hide-system-channel = Bu kanalda sistem mesajlarını gizleyemezsin
core-community-only-owner-dissolve-community = Bir topluluğu yalnızca kurucusu kapatabilir
core-community-been-dissolved-cannot-founded = Bu topluluk kapatıldı, yeniden kurulamaz
core-community-founding-requires-ban-permission = Anahtarları yenilemek için “Üyeleri yasakla” izni gerekir ve çıkarılan herkes senden aşağıda olmalı
core-community-control-plane-too-deep = Topluluğun kayıtları şu anda eksiksiz okunamayacak kadar uzun. Kimse geride kalmasın diye anahtar yenileme durduruldu.
core-community-do-member = Bu üyeye bunu yapamazsın
core-community-move-them-voice-channel = Üyeyi bir ses kanalına taşı
core-community-banned-from-community = Bu topluluktan yasaklandın
core-community-fragment-would-not-open = Bir parça açılamadı ve en yeni kopya o olabilir. Üzerine yazılmadı
core-community-no-relay-we-write = Yazdığımız rölelerin hiçbiri yanıt vermedi
core-community-hold-fragments-refusing-rewrite = { $total } parçanın yalnızca { $count } tanesi okunabildi. Eksik okunan bir listenin üzerine yazılmadı
core-community-tombstone-published-but-relays = Kapatma bildirimi gönderildi ama rölelerde görünmüyor
core-community-admin-rights-synced-device = Yönetici yetkin bu cihaza henüz ulaşmadı. Topluluğu yeniden açıp tekrar dene
core-community-founded-mid-action-epoch = Sen işlemi yaparken topluluğun anahtarları yenilendi ({ $old } -> { $new }). Tekrar dene
core-community-hold-community-staff-write = Yetkililerin yazma anahtarı sende yok, bu yüzden henüz kimseyi yetkili yapamazsın
core-community-held-staff-write-key = Yetkililerin yazma anahtarı bu cihazda bozulmuş. Birini yetkili yapmadan önce yeniden eşitle
core-community-only-community-owner-grant = @admin rolünü yalnızca topluluğun kurucusu verebilir
core-community-only-community-owner-revoke = @admin rolünü yalnızca topluluğun kurucusu geri alabilir
core-community-managing-roles-needs-manage = Rolleri yönetmek için “Rolleri yönet” izni gerekir
core-community-role-current-state-could = Bu rolün güncel hâli alınamadı. Röleler yanıt verince tekrar dene
core-community-holds-most-roles = Bir toplulukta en fazla { $max } rol olabilir
core-community-there-no-room-beneath = Rolünün altında yeni bir role yer yok. Önce rolleri yeniden sırala
core-community-give-role-permissions-hold = Kendinde olmayan izinleri bir role veremezsin
core-community-only-edit-roles-beneath = Yalnızca kendi rolünden alttaki rolleri düzenleyebilirsin
core-community-role-channel-changed-once = Bir rolün kanalı, rol oluşturulduktan sonra değiştirilemez
core-community-move-permissions-hold = “{ $role }” rolünü taşıyamazsın: sende olmayan izinleri var
core-community-still-uses-legacy-roster = Bu topluluk hâlâ eski rolleri kullanıyor
core-community-roles-read-try-again = Topluluğun rolleri okunamadı; tekrar dene
core-community-no-room-left-bottom = En altta yer kalmadı. Önce rolleri yeniden sırala
core-community-only-move-roles-beneath = Yalnızca kendi rolünden alttaki rolleri taşıyabilirsin; yeni yerleri de senin rolünden altta olmalı
core-community-no-room-between-those-roles-move = Bu iki rolün arasında yer yok. Önce komşu rollerden birini taşı
core-community-moving-there-would-take = “{ $role }” rolünü oraya taşırsan, geri veremeyeceğin üyelerden alınmış olur
core-community-only-delete-roles-beneath = Yalnızca kendi rolünden alttaki rolleri silebilirsin
core-community-give-everyone-permissions-hold = Kendinde olmayan izinleri herkese veremezsin
core-community-only-channel-permissions-set = Kanallar için yalnızca kanal izinleri ayarlanabilir
core-community-no-such-channel-category = Böyle bir kanal veya kategori yok
core-community-owner-holds-every-permission = Kurucunun her yerde her izni vardır
core-community-only-set-permissions-hold = Yalnızca kendinde olan izinleri, senden alttaki roller ve üyeler için ayarlayabilirsin
core-community-syncing-swaps-permissions-set = Eşitlemek, senin ayarlayamadığın izinleri de değiştirir. Ayarlayabilen birinden iste
core-community-change-who-see-private = Bu özel kanalı kimlerin göreceğini değiştiremezsin: Kanala senin de erişimin yok.
core-community-device-hold-channel-key = Bu kanalın anahtarı bu cihazda yok
core-community-active-signer-account = Etkin imzalayıcı bu hesaba ait değil
core-community-roster-read-whole-no-key-delivered = Üye listesi eksiksiz okunamadı, kimseye anahtar gönderilmedi
core-community-only-owner-moves-community = Bir topluluğu yeni rollere yalnızca kurucusu geçirebilir
core-community-already-uses-new-roles = Bu topluluk zaten yeni rolleri kullanıyor
core-community-moves-new-roles-most = Yeni rollere geçmek için toplulukta en fazla { $max } kanal olabilir
core-community-too-many-roles-carry = Taşınacak çok fazla rol var
core-community-the-control-plane-couldn-t-be = Topluluk kayıtları eksiksiz okunamadı, hiçbir şey değiştirilmedi
core-community-member-holds-permissions-their = Bu üyenin sende olmayan izinleri var, bu yüzden yaptığı işlemleri koruyamazsın. Bu izinlere sahip birinden iste
core-community-member-decided-more-than = Bu üyenin yaptığı işlemler tek kayda sığmıyor. Hiçbir şey değiştirilmedi
core-community-member-earlier-record-being = Bu üyenin önceki kaydına ulaşılamıyor. Hiçbir şey değiştirilmedi, birazdan tekrar dene
core-community-only-owner-sets-owner = Kurucunun rollerini yalnızca kurucu ayarlayabilir
core-community-owner-holds-roles-only = Kurucuya rol verebilmek için topluluğun yeni rollere geçmesi gerekir
core-community-only-change-roles-members = Yalnızca senden alttaki üyelerin rollerini değiştirebilirsin
core-community-grant-beneath-own-role = “{ $role }” rolünü veremezsin: senin rolünden aşağıda değil
core-community-remove-beneath-own-role = “{ $role }” rolünü alamazsın: senin rolünden aşağıda değil
core-community-member-holds-most-roles = Bir üyenin en fazla { $max } rolü olabilir
core-community-give-opens-access-someone = Bunu veremezsin: { $what }. Erişimin olmayan kanalları açıyor: { $channels }. Erişimi olan biri versin veya önce sen erişim iste.
core-community-member-current-grant-could = Bu üyenin güncel rolleri alınamadı. Röleler yanıt verince tekrar dene
core-community-editing-banlist-needs-ban = Yasak listesini düzenlemek için “Üyeleri yasakla” izni gerekir
core-community-you-do-not-outrank-a-member = Yasaklamak istediklerin arasında senden aşağıda olmayan biri var
core-community-private-channel-details-sealed = Bu özel kanalın bilgileri, bu cihazda olmayan bir anahtarla korunuyor
core-community-history-read-full-try = Bu topluluğun geçmişi eksiksiz okunamadı. Birazdan tekrar dene
core-move-relay-address = { $address } bir röle adresi değil
core-move-community-needs-least-one = Bir toplulukta en az bir röle olmalı
core-move-community-lists-most-relays = Bir toplulukta en fazla { $max } röle olabilir
core-move-answer = { $relay } rölesi yanıt vermedi
core-move-account-changed-during-move = Taşıma sırasında hesap değişti
core-move-accept-which-concord-community = Concord toplulukları için gereken bir şeyi { $relay } rölesi kabul etmiyor ({ $what }), bu yüzden hiçbir şey değiştirilmedi. Rölenin yanıtı: { $error }
core-move-rate-limiting-check-relay = Röle, denetim sırasında hız sınırı uyguladı. Yoğunken kabul ettiklerini kaybeden bir röle bu topluluğun mesajlarını da kaybeder.
core-move-said-saved-test-but = { $relay } rölesi deneme kaydını ({ $what }) sakladığını söyledi ama geri vermiyor, bu yüzden hiçbir şey değiştirilmedi.{ $load }
core-move-only-reached-over-device = { $relay } rölesine yalnızca { $kind } üzerinden ulaşılabiliyor. Bu cihaz şu an { $kind } kullanmadığı için röle denetlenemedi ve hiçbir şey değiştirilmedi.
core-move-checking = { $relay } rölesi denetleniyor
core-move-checking-relays = { $count ->
    [one] { $count } röle denetleniyor
   *[other] { $count } röle denetleniyor
}
core-move-copying-message-history-far = Mesaj geçmişi kopyalanıyor (şimdiye kadar { $count })
core-move-refused-some-message-history = { $relay } rölesi mesaj geçmişinin bir kısmını reddetti ({ $error })
core-move-catching-up-anything-posted = Bu sırada yazılanlar da alınıyor
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } kanalın geçmişi
   *[other] { $count } kanalın geçmişi
} eski rölelerden eksiksiz okunamadı. Yeni rölelerde bazı eski mesajlar eksik olabilir
core-move-reading-community-from-relays = Topluluk, rölelerinden okunuyor
core-move-none-relays-could-read = Topluluğun hiçbir rölesi okunamadı
core-move-read-end = { $relay } rölesi sonuna kadar okunamadı
core-move-read-whole = Eksiksiz okunamadı
core-move-community-rules-read-full = Bu topluluğun kuralları eksiksiz okunamadı ({ $error }), bu yüzden hiçbir şey değiştirilmedi.
core-move-parts-community-history-read = Topluluk geçmişinin { $count ->
    [one] { $count } bölümü
   *[other] { $count } bölümü
} eski rölelerinden eksiksiz okunamadı
core-move-copying-community-structure = Topluluğun yapısı kopyalanıyor
core-move-accept-all-community-events = { $relay } rölesi topluluğun kayıtlarının tümünü kabul etmedi, bu yüzden hiçbir şey değiştirilmedi. Rölenin yanıtı: { $error }
core-move-confirming-holds = { $relay } rölesine ulaştığı doğrulanıyor
core-move-accepted-community-events-but = { $relay } rölesi topluluğun kayıtlarını kabul etti ama hepsini geri vermiyor, bu yüzden hiçbir şey değiştirilmedi.
core-move-announcing-move = Taşınma duyuruluyor
core-move-community-no-longer-held = Bu topluluk artık bu cihazda değil
core-move-community-relays-changed-while = Taşıma sürerken topluluğun röleleri değişti, bu yüzden hiçbir şey duyurulmadı. Tekrar dene
core-move-none-current-relays-took = Şu anki rölelerin hiçbiri duyuruyu kabul etmedi. Üyeler taşınmadan haberdar olamayacağı için hiçbir şey değiştirilmedi ({ $error })
core-move-take-announcement = { $relay } rölesi duyuruyu kabul etmedi ({ $error })
core-move-updating-community-list = Topluluk listen güncelleniyor
core-channel-join-calls-channel = Bu kanaldaki aramalara katılamazsın
core-channel-only-channel-writers-post = Bu kanala yalnızca yazma izni olanlar mesaj gönderebilir

core-crypto-account-changed-before-write = Kaydetmeden önce hesap değişti, önceki hesabın anahtarı artık kilitli
core-crypto-decryption-failed-wrong-key = Şifre çözülemedi (anahtar yanlış veya veri bozuk)
core-crypto-account-key-derivation-from = Bu hesap daha yeni bir Vector sürümüyle şifrelenmiş. Kilidini açmak için Vector'ı güncelle
core-crypto-account-key-derivation-record = Bu hesabın şifreleme bilgisi hasarlı
core-crypto-account-encryption-changed-while = Kilit açılırken bu hesabın şifrelemesi değişti. PIN'ini tekrar gir
core-crypto-incorrect-password = Parola yanlış
core-crypto-encryption-failed = Şifrelenemedi: { $error }
core-crypto-file-too-large-encrypt = Dosya tek bir ek olarak şifrelenemeyecek kadar büyük (64 GiB'tan fazla)
core-crypto-refusing-download-name-outside = Dosya adı indirme klasörünün dışını gösteriyor, indirme reddedildi
core-crypto-file-changed-while-being = Dosya gönderilirken değişti. Göndermek için tekrar ekle.

core-delete-account-changed-before-deletion = Silme işlemi imzalanmadan önce hesap değişti

core-emoji-pack-not-found-any = Paket hiçbir rölede bulunamadı
core-emoji-equip-most-packs-remove = En fazla { $max } paket kullanabilirsin. Yenisini eklemek için birini kaldır.
core-emoji-pack-hold-most-emojis = Bir pakette en fazla { $max } emoji olabilir.
core-emoji-cannot-delete-pack-own = Sana ait olmayan bir paketi silemezsin
core-emoji-account-swapped-during-reorder = Sıralama sırasında hesap değişti, işlem iptal edildi

core-send-too-large-send-once = Gönderilemeyecek kadar büyük: Şifrelenince { $size } oluyor, röleler en fazla 64 KB kabul ediyor
core-send-read-file = Dosya okunamadı: { $error }
core-send-upload-failed = Yüklenemedi:
core-send-upload-failed-error = Yüklenemedi: { $error }
core-send-no-relay-accepted-message = Hiçbir röle mesajı kabul etmedi.
core-send-failed-send-dm-after = Doğrudan mesaj { $max } denemede gönderilemedi (hiçbir röle kabul etmedi)
core-send-invalid-npub = Geçersiz npub: { $error }

core-i2p-service-port-i2p-sam = { $port } portundaki program bir I2P SAM köprüsü değil.
core-i2p-sam-port = SAM { $version }, port { $port }
core-i2p-not-answering = Yanıt vermiyor
core-i2p-building = Kuruluyor… { $seconds } sn
core-i2p-off-i2p-only = Kapalı (yalnızca I2P)
core-i2p-no-outproxy-answering = Yanıt veren çıkış proxy'si yok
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
core-i2p-found-router-sam = Yönlendirici bulundu. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Bu portta hiçbir yönlendirici yanıt vermedi.
core-i2p-port-sam-bridge = Bu port bir SAM köprüsü değil.
core-i2p-router-asks-sam-username = Yönlendiricin bir SAM kullanıcı adı ve parolası istiyor.
core-i2p-router-turned-down-sam = Yönlendiricin SAM kullanıcı adını veya parolasını reddetti.
core-i2p-router-sam-too-old = Yönlendiricinin SAM sürümü çok eski. Vector için 3.2 veya daha yenisi gerekiyor.
core-i2p-router-speaks-sam-vector = Yönlendiricin SAM { $version } kullanıyor. Vector için 3.2 veya daha yenisi gerekiyor.
core-i2p-looking = Aranıyor…
core-i2p-tunnels = Tüneller
core-i2p-ready = Hazır
core-i2p-waiting = Bekleniyor…

core-image-svg-images-supported-use = SVG görseller desteklenmiyor; PNG, JPEG, GIF veya WebP kullan
core-image-not-image-vector-read = Vector bu görseli okuyamıyor (PNG, JPEG, GIF veya WebP olmalı)
core-image-read-strip-metadata = Bu { $format } dosyası okunamadı, bu yüzden üst verisi temizlenemedi
core-image-x-too-many-pixels = Bu görsel yeniden kaydedilemeyecek kadar büyük: { $width }x{ $height } piksel
core-image-brought-under-kb = Bu görsel { $size } KB sınırının altına indirilemiyor
core-image-gif-declares-x-canvas = Bu GIF { $width }x{ $height } piksel. En fazla 4096x4096 olabilir

core-inbox-i2p-only-their-inbox = “Yalnızca I2P” açık, bu yüzden karşı tarafın gelen kutusu röleleri kapalı.
core-inbox-their-inbox-relays-only = Karşı tarafın gelen kutusu rölelerine yalnızca { $network } üzerinden ulaşılabiliyor.
core-inbox-none-their-inbox-relays = Karşı tarafın gelen kutusu rölelerinin hiçbirine bu ağdan ulaşılamıyor.
core-inbox-i2p-only-vector-find = “Yalnızca I2P” açık, bu yüzden Vector karşı tarafın gelen kutusu rölelerini bulamıyor.
core-inbox-vector-find-their-inbox = Vector karşı tarafın gelen kutusu rölelerini bu ağda bulamıyor.

core-app-dms-no-per-message = Doğrudan mesajlarda tek bir mesaja süre konamaz
core-app-only-own-author-withdraw = Bir tepkiyi yalnızca veren kişi geri alabilir
core-app-empty-image-file = Görsel dosyası boş
core-app-no-blossom-servers-configured = Ayarlı Blossom sunucusu yok
core-app-not-vector-invite-link = Bu bir Vector davet bağlantısı değil
core-app-community-been-dissolved-invite = Bu topluluk kapatıldı, davet kaldırıldı
core-app-npub-hex-pubkey = { $bot }, bir npub veya hex açık anahtar değil
core-app-empty-file = Boş dosya
core-app-community-been-dissolved = Bu topluluk kapatıldı
core-app-reacted-message-not-found = Tepki verilen mesaj bulunamadı
core-app-message-not-found-already = Mesaj bulunamadı (silinmiş olabilir)
core-app-no-such-channel-community = Bu toplulukta böyle bir kanal yok
core-app-private-channel-no-key = Bu özel kanalın anahtarı henüz gelmedi (yeni anahtar bekleniyor)
core-app-moderation-tools-require-concord = Moderasyon araçları için Concord v2 topluluğu gerekir
core-app-policies-require-concord-v2 = Politikalar için Concord v2 topluluğu gerekir
core-app-policy-exceeds-maximum-document = Politika çok büyük
core-app-none-relays-answered = Rölelerinin hiçbiri yanıt vermedi
core-app-founding-requires-concord-v2 = Anahtar yenileme için Concord v2 topluluğu gerekir
core-app-kicking-requires-concord-v2 = Üye atmak için Concord v2 topluluğu gerekir
core-app-pins-only-available-concord = Mesajlar yalnızca Concord v2 topluluklarında sabitlenebilir
core-app-message-not-pinned = Bu mesaj sabitlenmemiş
core-app-pin-carries-no-attachment = Bu sabitlenen mesajda ek yok
core-app-roles-need-concord-v2 = Roller için Concord v2 topluluğu gerekir
core-app-new-roles-channel-access = Yeni rollerde kanal erişimi, kanalın kendi ayarlarından belirlenir
core-app-needs-concord-v2-community = Bunun için Concord v2 topluluğu gerekir
core-app-rescuing-requires-concord-v2 = Üyeleri geri getirmek için Concord v2 topluluğu gerekir
core-app-community-image-url-refused = Topluluk görselinin adresi reddedildi: { $error }
core-app-community-image-too-large = Topluluk görseli çok büyük
core-app-community-image-failed-integrity = Topluluk görseli bütünlük denetimini geçemedi
core-app-relay-address = { $relay } bir röle adresi değil
core-app-voice-relay-https-address = { $relay }: Ses rölesinin adresi https:// ile başlar
core-app-most-voice-relays = En fazla { $max } ses rölesi eklenebilir
core-app-join-leave-messages-go = Katılma ve ayrılma mesajları yalnızca bir sohbet kanalına gidebilir
core-app-new-members-start-public = Yeni üyeler herkese açık bir yazılı kanalda veya forumda başlayabilir
core-app-send-uncompressed-share = { $error }. Olduğu gibi paylaşmak için sıkıştırmadan gönder
core-app-invalid-nsec = Geçersiz nsec: { $error }

core-media-file-changed-while-being = Dosya taşınırken değişti
core-media-keep-file = Dosya saklanamadı: { $error }

core-net-only-http-urls-allowed = Yalnızca HTTP(S) adreslerine izin verilir
core-net-private-internal-ip-addresses = Özel/dahili IP adreslerine izin verilmez
core-net-local-hostnames-not-allowed = Yerel sunucu adlarına izin verilmez
core-net-vector-open-local-proxy = Vector yerel proxy'sini açamadı.
core-net-network-changed = Ağ değişti.

core-embed-not-post-article-video = Bu bir gönderi, makale veya video bağlantısı değil
core-embed-not-found-any-relay = Hiçbir rölede bulunamadı
core-embed-repost-say-what-reposted = Bu yeniden paylaşım, neyi paylaştığını belirtmiyor
core-embed-reposted-post-wasn-found = Yeniden paylaşılan gönderi bulunamadı
core-embed-unsupported-nostr-event-kind = Desteklenmeyen Nostr türü ({ $kind })

core-notify-sent-message = Bir mesaj gönderdi
core-notify-sent-you-a-message = Sana bir mesaj gönderdi
core-notify-new-message = Yeni mesaj
core-notify-received-message = Bir mesaj aldın

core-pins-pin-up-chats-unpin = En fazla { $max } sohbet sabitleyebilirsin. Önce birinin sabitlemesini kaldır
core-pins-chat-not-pinned = Bu sohbet sabitlenmemiş

core-profile-relays-one-vector-read = Vector rölelerdeki profilini okuyamıyor, bu yüzden ona dokunmadı
core-profile-find-profile-relays = Profilin rölelerinde bulunamadı
core-profile-read-profile-from-relays = Profilin rölelerinden okunamadı

core-rail-arranged-newer-version-vector = Bu çubuk Vector'ın daha yeni bir sürümüyle düzenlenmiş
core-rail-holds-most-folders = Çubukta en fazla { $max } klasör olabilir
core-rail-no-such-folder = Böyle bir klasör yok
core-rail-no-such-row = Böyle bir satır yok
core-rail-no-such-community = Böyle bir topluluk yok

core-download-file-exceeds-maximum-download = Dosya, indirilebilecek en büyük boyutu aşıyor
core-download-cancelled = İndirme iptal edildi
core-download-failed-prepare-download = İndirme hazırlanamadı
core-download-failed-save-download = İndirme kaydedilemedi

core-expiry-message-already-expired = Bu mesajın süresi doldu

core-signer-network-changed-try-again = Ağ değişti. Tekrar dene.
core-signer-connected-yet = İmzalayıcın henüz bağlı değil.
core-signer-invalid-bunker-url = Geçersiz bunker adresi: { $error }

core-start-pinned = Bu sabitlenemez
core-start-pins-were-arranged-newer = Sabitlediklerin daha yeni bir Vector sürümüyle düzenlenmiş. Değiştirmek için Vector'ı güncelle
core-start-holds-up-pins = Başlangıç'a en fazla { $max } şey sabitlenebilir

core-sync-archive-full-chats = Arşiv dolu ({ $max } sohbet)
core-sync-still-syncing-settings-try = Ayarların hâlâ eşitleniyor, birazdan tekrar dene
core-sync-list-full-would-no = Bu liste dolu, daha fazlası sığmaz

core-tor-exit-timed-out-reaching = Tor çıkışı bu sunucuya ulaşmaya çalıştı ama yanıt alamadı.
core-tor-timed-out-building-path = Tor bir yol kuramadan süre doldu. Tekrar dene.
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
core-tor-timed-out-after = Tor { $seconds } saniye içinde yanıt vermedi.
core-tor-closed-connection = Tor bağlantıyı kapattı.
core-tor-program-port-tor = Bu porttaki program Tor değil.
core-tor-refused-vector-connection = Tor, Vector'ın bağlantısını reddetti.
core-tor-answered-incorrectly = Tor hatalı yanıt verdi.
core-tor-exit-policy-refused-connection = Tor'un çıkış politikası bu bağlantıyı reddetti.
core-tor-exit-reach-server-network = Tor çıkışı bu sunucunun ağına ulaşamadı.
core-tor-onion-service-descriptor-invalid = Bu onion hizmetinin bilgileri geçersiz.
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

core-transfer-code-look-right-number = Bu kod doğru görünmüyor. Kod bir sayı ve üç sözcükten oluşur, örneğin 7-orbit-lemon-stage.
core-transfer-one-code-words-check = “{ $word }” kod sözcüklerinden biri değil. Yazımını kontrol et.
core-transfer-account-no-key-device = Bu cihazda bu hesaba ait taşınacak bir anahtar yok
core-transfer-newer-transfer-replaced-one = Yeni bir aktarım başladı, bunun yerini o aldı
core-transfer-no-transfer-running = Süren bir aktarım yok
core-transfer-codes-match-check-code = Kodlar eşleşmedi. Kodu kontrol edip tekrar dene.
core-transfer-another-device-tried-use = Başka bir cihaz bu kodu kullanmaya çalıştı, bu yüzden aktarım durdu. Yeni bir kodla baştan başla.
core-transfer-both-devices-signed-new = İki cihazda da giriş yapılmış. Yeni cihazın giriş ekranında “Başka bir cihazla giriş yap” seçeneğini seç.
core-transfer-neither-device-signed-signed = İki cihazda da giriş yapılmamış. Giriş yaptığın cihazda Ayarlar'ı aç ve “Başka bir cihazda giriş yap” seçeneğini seç.
core-transfer-other-device-running-different = Diğer cihazda Vector'ın farklı bir sürümü var. İkisini de güncelleyip tekrar dene.
core-transfer-declined-other-device = Aktarım diğer cihazında reddedildi.
core-transfer-account-arrive-intact-nothing = Hesap eksiksiz ulaşmadı, bu yüzden hiçbir şey kaydedilmedi. Tekrar dene.
core-transfer-number-entered-wrong-too = Sayı çok fazla kez yanlış girildi. Baştan başla.
core-transfer-something-went-wrong-between = Cihazlar arasında bir şeyler ters gitti. Tekrar dene.
core-transfer-both-devices-same-side = İki cihaz da aynı rolde. Birinde giriş yapılmış olmalı, diğeri yeni olmalı.
core-transfer-the-number-was-entered-wrong-too = Sayı diğer cihazında çok fazla kez yanlış girildi. Baştan başla.
core-transfer-other-device-stopped-waiting = Diğer cihazın beklemeyi bıraktı. Baştan başla.
core-transfer-cancelled-other-device = Aktarım diğer cihazında iptal edildi.
core-transfer-lost-connection-relays-check = Rölelerle bağlantı koptu. İnternet bağlantını ve cihazın saatinin doğru olup olmadığını kontrol et.
core-transfer-nothing-happened-while-transfer = Bir süredir bir şey olmadığı için aktarım durdu. Hazır olunca baştan başla.
core-transfer-code-expired-start-again = Kodun süresi doldu. Yeni bir kod için baştan başla.
core-transfer-reach-relays-check-connection = Rölelere ulaşılamadı. Bağlantını kontrol edip tekrar dene.

core-network-valid-server-address = Bu geçerli bir sunucu adresi değil.
core-network-enter-b32-i2p-address = Bir .b32.i2p adresi gir.
core-network-enter-onion-address = Bir .onion adresi gir.
core-network-addresses-supported-yet = { $kind } adresleri henüz desteklenmiyor.
core-network-already-running = Zaten çalışan bir ağ var.
core-network-add-up-8-outproxies = En fazla 8 çıkış proxy'si ekleyebilirsin.
core-network-enter-name-up-32 = En fazla 32 karakterlik bir ad gir.
core-network-enter-b32-i2p-i2p = Bir .b32.i2p veya .i2p adresi gir.
core-network-outproxy-already-list = Bu çıkış proxy'si zaten listede.
core-network-keep-one-outproxy-turn = En az bir çıkış proxy'sini açık bırak veya “Yalnızca I2P” seçeneğini aç.
core-network-save-applies-until-vector = Kaydedilemedi. Vector yeniden başlayana kadar geçerli olacak.
core-network-vector-still-connecting = Vector hâlâ bağlanıyor.
core-network-still-connecting = { $network } hâlâ bağlanıyor.
core-network-cant-reach-tor = 127.0.0.1:{ $port } adresindeki Tor'a ulaşılamıyor.
core-network-i2p-name-router-address = Bu I2P adı yönlendiricinin adres defterinde yok. .b32.i2p adresini kullan.
core-network-i2p-address-online-right = Bu I2P adresi şu an çevrimiçi değil.
core-network-outproxy-reach-server = { $name } çıkış proxy'si bu sunucuya ulaşamadı.
core-network-no-outproxy-here-allows = Buradaki hiçbir çıkış proxy'si { $port } portuna izin vermiyor.
core-network-timed-out = Zamanında yanıt gelmedi.
core-network-use-wss-ws-i2p = wss:// kullan; .i2p veya .onion adresi için ws:// kullan.
core-network-relay-url-must-include = Röle adresinde bir sunucu adı olmalı
core-network-server-only-reachable-over = Bu sunucuya yalnızca { $network } üzerinden ulaşılabiliyor.
core-network-vector-reach-addresses-yet = Vector henüz { $network } adreslerine ulaşamıyor.
core-network-i2p-only-server-off = “Yalnızca I2P” açık, bu yüzden bu sunucu kapalı.
core-network-i2p-reach-bare-ip = I2P doğrudan IP adreslerine ulaşamaz.
core-network-local-addresses-reachable-over = Yerel adreslere I2P üzerinden ulaşılamaz.
core-network-blocked = Engellendi: { $detail }
core-network-inside = { $network } ağının içinde
core-network-through-onion-address = Kendi onion adresi üzerinden
core-network-through-i2p-address = Kendi I2P adresi üzerinden
core-network-through-tor = Tor üzerinden
core-network-through-outproxy = { $name } çıkış proxy'si üzerinden
core-network-through-an-outproxy = Bir çıkış proxy'si üzerinden
core-network-build-include = Bu sürümde { $network } yok.
core-network-look-up-i2p-only = “Yalnızca I2P” açıkken aranamaz.
core-network-relay-no-onion-address = Bu röle bir onion adresi bildirmiyor.
core-network-relay-no-i2p-address = Bu röle bir I2P adresi bildirmiyor.
core-network-relay-onion-address = Bu röle bir onion adresi bildiriyor.
core-network-relay-i2p-address = Bu röle bir I2P adresi bildiriyor.
core-network-checked-serves = Denetlendi. { $host } sunucusuna çıkıyor.
core-network-address-serve-vector-use = Bu adres { $host } sunucusuna çıkmıyor. Vector kullanmayacak.
core-network-connect-check-address = Bu adresi denetlemek için { $network } ağına bağlan.
core-network-server-no-onion-address = Bu sunucunun henüz bir onion adresi yok.
core-network-server-no-i2p-address = Bu sunucunun henüz bir I2P adresi yok.
core-network-cancelled = İptal edildi.

core-wallpaper-image-too-large-mb = Görsel çok büyük ({ $size } MB). Duvar kâğıtları en fazla { $max } MB olabilir.
core-wallpaper-wallpapers-must-image-files = Duvar kâğıtları görsel dosyası olmalı.
core-wallpaper-svg-too-complex-use = Bu SVG, duvar kâğıdı olamayacak kadar karmaşık.
core-wallpaper-no-wallpaper-preview-publish = Gönderilecek duvar kâğıdı yok. Önce bir görsel seç.
core-wallpaper-upload-failed = Duvar kâğıdı yüklenemedi: { $error }
core-wallpaper-send-wallpaper-check-relays = Duvar kâğıdı gönderilemedi. İkinizin de kullandığı rölelere ulaşılabildiğinden emin olup tekrar dene. ({ $error })
core-wallpaper-download-failed = Duvar kâğıdı indirilemedi: { $error }
core-wallpaper-remove-wallpaper-check-relays = Duvar kâğıdı kaldırılamadı. İkinizin de kullandığı rölelere ulaşılabildiğinden emin olup tekrar dene. ({ $error })

core-permission-read-clipboard = Panoyu oku
core-permission-write-clipboard = Panoya yaz
core-permission-autoplay-media = Otomatik oynatma
core-permission-screen-capture = Ekran yakalama
core-permission-midi-devices = MIDI cihazları
core-permission-keep-screen = Ekranı açık tut
core-permission-speaker-selection = Hoparlör seçimi
core-permission-light-sensor = Işık sensörü
core-permission-access-microphone-voice-chat = Sesli sohbet veya kayıt için mikrofonunu kullanma
core-permission-access-camera-video-calls = Görüntülü arama veya fotoğraf için kameranı kullanma
core-permission-access-device-location = Cihazının konumunu görme
core-permission-read-text-from-clipboard = Panondaki metni okuma
core-permission-copy-text-clipboard = Panona metin kopyalama
core-permission-enter-fullscreen-mode = Tam ekrana geçme
core-permission-automatically-play-audio-video = Ses ve videoları kendiliğinden oynatma
core-permission-capture-screen-window = Ekranını veya bir pencereyi görüntüleme
core-permission-connect-midi-instruments-controllers = MIDI çalgılarına ve denetleyicilerine bağlanma
core-permission-play-video-floating-window = Videoyu yüzen pencerede oynatma
core-permission-prevent-screen-from-sleeping = Ekranın kapanmasını engelleme
core-permission-choose-which-speaker-use = Sesin hangi hoparlörden çıkacağını seçme
core-permission-detect-device-acceleration-movement = Cihazın hızlanmasını ve hareketini algılama
core-permission-detect-device-rotation-orientation = Cihazın dönüşünü ve yönünü algılama
core-permission-access-compass-magnetic-field = Pusula ve manyetik alan verilerini okuma
core-permission-detect-ambient-light-levels = Ortam ışığını algılama
core-permission-connect-bluetooth-devices = Bluetooth cihazlarına bağlanma
core-permission-camera = Kamera
core-permission-location = Konum
core-permission-fullscreen = Tam ekran
core-permission-accelerometer = İvmeölçer
core-permission-gyroscope = Jiroskop
core-permission-magnetometer = Manyetometre
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Yayınlanmış bir uygulamanın kimliği değişmez
core-miniapp-only-publisher-edit-listing = Bu uygulamayı yalnızca yayınlayan kişi düzenleyebilir
core-miniapp-realtime-unavailable = Gerçek zamanlı bağlantı kullanılamıyor: { $error }
core-miniapp-not-community-channel = Bu bir topluluk kanalı değil
core-miniapp-invalid-mini-app = Geçersiz mini uygulama: { $error }
core-miniapp-invalid-manifest-too-large = Geçersiz manifest dosyası: çok büyük
core-miniapp-invalid-manifest = Geçersiz manifest dosyası: { $error }
core-search-prepare-failed = Arama hazırlanamadı: { $error }
core-search-query-failed = Arama yapılamadı: { $error }
core-signer-not-answering = İmzalayıcın yanıt vermiyor. Açık ve çevrimiçi olduğundan emin ol.
core-signer-undecided = İmzalayıcın zamanında yanıt alamadı. İsteği orada onayla, sonra tekrar dene.
core-signer-relays-unreachable = İmzalayıcının rölelerinden hiçbirine ulaşılamadı. Bağlantını kontrol et.
core-signer-declined = İmzalayıcın bunu reddetti.
core-signer-dismissed = İmzalayıcın yanıt vermeden kapatıldı.
core-signer-needs-foreground = İmzalayıcın onayını bekliyor. Vector'ı açıp tekrar dene.
core-signer-missing = İmzalayıcı uygulaman artık yüklü değil. Yeniden yükle, sonra tekrar dene.
