### az: machine-drafted, awaiting review by native speakers.

routing-standard = Standart

routing-in-use = İstifadədədir

routing-choose = Vector-un necə qoşulacağını seçin.

routing-missing = Bu versiyada { $network } dəstəyi yoxdur.

routing-direct-note = Relelərə və serverlərə birbaşa qoşulur.

routing-connected = Qoşulub.

routing-bootstrapping-at = Hazırlanır: { $percent }%…

routing-bootstrapping = Hazırlanır…

routing-failed = İşə düşmədi.

routing-starting = İşə düşür…

routing-connected-inside = Yalnız I2P daxilində qoşulub.

routing-finding-router = Ruteriniz axtarılır…

routing-building-tunnels = Tunellər qurulur…

routing-not-in-use = İstifadə olunmur.

routing-held-call = Şəbəkəni dəyişmək üçün zəngi bitirin.

routing-held-tor = Tor-un qoşulmasını gözləyin.

routing-retrying-in = { $seconds } saniyəyə yenidən cəhd ediləcək.

routing-retry-now = İndi yenidən cəhd et

routing-retry = Yenidən cəhd et

routing-choose-title = Şəbəkə seçin

routing-tor-title = Trafiki Tor üzərindən yönəlt

routing-direct-title = Birbaşa bağlantı

routing-route-through = Trafiki { $network } üzərindən yönəlt

routing-spoken-connected = { $network }: qoşulub.

routing-spoken-failed = { $network }: işə düşmədi.

routing-spoken-connecting = { $network }: qoşulur.

routing-visit-tor = torproject.org saytına keç

routing-use = { $network } şəbəkəsini seç

routing-tor-external = İşləyən Tor-dan istifadə et

routing-save = Saxla

routing-find = Tap

routing-port = Port

routing-found-tor-browser = Tor Browser { $port } portunda tapıldı.

routing-found-tor = Tor { $port } portunda tapıldı.

routing-no-tor = Tor tapılmadı. Tor Browser-i açın və ya tor-u işə salın.

routing-bridges = Körpülərdən istifadə et

routing-multi-circuit = Çoxlu dövrə

routing-bridges-none = Körpü qurulmayıb.

routing-bridges-count = { $count ->
    [one] { $count } körpü qurulub
   *[other] { $count } körpü qurulub
}

routing-obfs4-missing = obfs4 körpüləri üçün obfs4proxy quraşdırılmalıdır. O olmayınca saxlamaq mümkün olmayacaq.

routing-bridges-hint = Hər sətirdə bir körpü. obfs4 tövsiyə olunur (DPI-dan yan keçir). Şəxsi körpülər üçün adi IP:port fingerprint formatı da işləyir.

routing-bridges-get = Körpüləri bridges.torproject.org ünvanından əldə edin.

routing-apply-reconnect = Tətbiq et və yenidən qoşul

routing-circuit-new-tip = Yeni dövrə qur

routing-circuit-new = Yeni

routing-circuits = Dövrələr

routing-circuit-active = Aktiv dövrə

routing-circuits-external = Dövrələri həmin Tor qurur. “Yeni” hər server üçün təzə dövrə yaradır.

routing-circuits-active = { $count ->
    [one] aktiv dövrə
   *[other] aktiv dövrə
}

routing-circuits-across = { $hosts ->
    [one] { $hosts } ünvan üçün. Hər birinin dövrəsi öz məlumat səhifəsindədir.
   *[other] { $hosts } rele və server üçün. Hər birinin dövrəsi öz məlumat səhifəsindədir.
}

routing-circuit-building = Dövrə qurulur…

routing-circuit-failed = Alınmadı: { $error }

routing-circuit-none = Aktiv dövrə yoxdur.

routing-hop-guard = Giriş

routing-hop-middle = Orta

routing-hop-exit = Çıxış

routing-hop-onion = Onion

routing-hop-rendezvous = Görüş nöqtəsi

routing-hop-bridge = { $position } · Körpü

routing-connection = Bağlantı

routing-test = Sına

routing-router = Ruter

routing-signs-in-as = { $user } adı ilə daxil olur.

routing-remove = Sil

routing-sam-password = SAM parolu

routing-username = İstifadəçi adı

routing-password = Parol

routing-add-sam-password = SAM parolu əlavə et

routing-address = Ünvan

routing-address-account = releləriniz

routing-address-shared = digər serverlər

routing-new-address = Yeni ünvan

routing-renew = Yenilə

routing-i2p-only = Yalnız I2P

routing-stranded = Relelərinizdən heç biri I2P-də deyil.

routing-open-network = Şəbəkəni aç

routing-only-note = Yalnız I2P serverləri və əlavə etdiyiniz I2P ünvanları.

routing-outproxies = Çıxış proksiləri

routing-reset = Sıfırla

routing-move-up = Yuxarı apar

routing-move-down = Aşağı apar

routing-stale = Son məlum vəziyyət. I2P qoşulmayıb.

routing-on = Aktiv

routing-off = Deaktiv

routing-name = Ad

routing-add-outproxy = Çıxış proksisi əlavə et

routing-outproxies-max = Ən çoxu { $count } çıxış proksisi əlavə edə bilərsiniz.

routing-foot = SAM aktiv edilmiş i2pd və ya Java I2P ilə işləyir.

routing-health-untried = Sınanmayıb

routing-health-resting = { $minutes } dəq fasilədə

routing-health-failing = İşləmir

routing-health-ok = İşləyir

routing-health-ok-except = İşləyir, { $ports } portundan başqa

routing-health-refuses = { $ports } portunu rədd edir

routing-health-unreached = Hələ qoşulmayıb

routing-notice-router-unreachable = I2P ruteri cavab vermir.

routing-notice-sam-refused = Bu port I2P ruteri deyil.

routing-notice-sam-too-old = I2P ruteri Vector üçün çox köhnədir.

routing-notice-sam-auth-required = I2P ruteri parol istəyir.

routing-notice-sam-auth-failed = I2P ruteri parolu qəbul etmədi.

routing-notice-session-failed = I2P ruteri sessiya aça bilmədi.

routing-notice-session-lost = I2P-yə yenidən qoşulur.

routing-notice-tor-failed = Tor qoşula bilmədi.

routing-notice-not-starting = { $network } işə düşmür.

routing-notice-unnamed-not-starting = Şəbəkə işə düşmür.

routing-notice-stranded = “Yalnız I2P” aktivdir, amma relelərinizdən heç biri I2P-də deyil.

routing-notice-no-outproxy = Hazırda heç bir çıxış proksisi əlçatan deyil.

routing-new-address-toast = Yeni I2P ünvanı istifadədədir.

routing-port-auto = Avto

routing-i2p-only-ask = “Yalnız I2P” aktiv edilsin?

routing-i2p-only-ask-text = Relelərinizdən heç biri I2P-də deyil. “Yalnız I2P” yenə də aktiv edilsin?

routing-i2p-only-ask-confirm = Aktiv et

routing-outproxy-remove-ask = { $name } silinsin?

routing-outproxy-remove-text = Vector bu çıxış proksisindən daha istifadə etməyəcək.

routing-outproxies-reset-ask = Daxili çıxış proksiləri istifadə edilsin?

routing-outproxies-reset-own = Öz çıxış proksiləriniz silinəcək.

routing-outproxies-reset-order = Daxili sıra bərpa olunacaq.

routing-address-copied = Ünvan kopyalandı

routing-no-router = { $port } portunda I2P ruteri cavab vermədi.

routing-switch-i2p-ask = I2P-yə keçilsin?

routing-switch-i2p-text = { $reason } Yenə də keçilsin?

routing-switch = Keç

routing-keep-realtime-ask = Mini tətbiq sessiyası davam etsin?

routing-keep-realtime-text = O, { $network } şəbəkəsindən kənarda, birbaşa qoşulur.

routing-keep-realtime-end = Hər şeyin { $network } üzərindən getməsi üçün onu bitirin.

routing-keep = Davam etsin

routing-end = Bitir

routing-bridges-add-apply = Körpü sətirlərini əlavə edin, sonra “Tətbiq et və yenidən qoşul” düyməsinə basın.

routing-bridges-add-save = Körpü sətirlərini əlavə edin, sonra “Saxla” düyməsinə basın.

routing-bridges-enabling = Körpülər aktiv edilir, yenidən qoşulur…

routing-bridges-disabling = Körpülər söndürülür, yenidən qoşulur…

routing-bridges-applying = Tətbiq edilir və yenidən qoşulur…

routing-bridges-saving = Saxlanılır…

routing-bridges-enabled = Körpülər aktiv edildi. Tor yenidən qoşuldu.

routing-bridges-disabled = Körpülər söndürüldü. Tor birbaşa yenidən qoşuldu.

routing-bridges-on = Körpülər aktivdir. Tor onların vasitəsilə qoşulacaq.

routing-bridges-off = Körpülər söndürülüb. Tor birbaşa qoşulacaq.

routing-bridges-saved = Körpülər saxlandı. Tor onlardan istifadə edəcək.

routing-bridges-applied = Körpülər tətbiq edildi. Tor yenidən qoşuldu.

routing-port-range = 1 ilə 65535 arasında port daxil edin.

routing-pref-not-loaded = Şəbəkə seçimi yüklənməyib.

routing-change-before-login = Şəbəkəni burada yalnız hesaba girməzdən əvvəl dəyişmək olar.

routing-finish-signer = Əvvəlcə imzalayıcı bağlantısını tamamlayın və ya ləğv edin.

routing-end-call = Şəbəkəni dəyişmək üçün zəngi bitirin.

routing-save-failed = Şəbəkə seçimini saxlamaq mümkün olmadı. Vector yenidən başlayana qədər qüvvədə qalacaq.

routing-alias-needs-network = Bu ünvanı yoxlamaq üçün Tor-dan və ya I2P-dən istifadə edin.

routing-alias-own-relays = Vector bunları yalnız öz releləriniz üçün axtarır.

routing-tor-before-login = Tor-u burada yalnız hesaba girməzdən əvvəl yandırıb-söndürmək olar.

routing-circuit-timeout = Dövrəni qurmaq və ya oxumaq çox uzun çəkdi (20 san)
