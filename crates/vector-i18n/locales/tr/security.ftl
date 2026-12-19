### tr: machine-drafted, awaiting review by native speakers.

security-pin = PIN
security-password = Parola
security-pin-desc = 6 haneli bir kod. Hızlı ve kullanışlı.
security-password-desc = Metin tabanlı bir parola. Daha güvenli ama girmesi daha yavaş.
security-continue = Devam

security-checking-pin = PIN'in kontrol ediliyor…
security-checking-password = Parolan kontrol ediliyor…
security-incorrect-pin = PIN yanlış, tekrar dene.
security-incorrect-password = Parola yanlış, tekrar dene.
security-locked-minutes = Çok fazla yanlış deneme. { $count } dk sonra tekrar dene.
security-locked-seconds = Çok fazla yanlış deneme. { $count } sn sonra tekrar dene.
security-verify-failed = Doğrulanamadı

security-pin-rules = 6 haneli bir PIN gir.
security-password-rules = Bir parola gir (en az 4 karakter).
security-password-short = Çok kısa. En az 4 karakter kullan.
security-create-pin = PIN oluştur
security-create-password = Parola oluştur
security-confirm-pin = PIN'i doğrula
security-confirm-password = Parolayı doğrula
security-reenter-pin = PIN'ini tekrar gir.
security-reenter-password = Parolanı tekrar gir.
security-mismatch-pin = PIN'ler eşleşmedi. Tekrar dene.
security-mismatch-password = Parolalar eşleşmedi. Tekrar dene.

security-enable-title = Şifrelemeyi kur
security-enable-text = Yerel verilerini nasıl koruyacağını seç. Unutursan kurtarma yolu yok!
security-enabling = Şifreleme etkinleştiriliyor
security-enabled = Şifreleme etkinleştirildi
security-enable-failed = Şifreleme başarısız
security-enable-failed-text = Şifreleme etkinleştirilemedi: { $error }

security-disable-title = Şifreleme kapatılsın mı?
security-disable-text = Bu işlem tüm yerel verilerinin şifresini çözer ve PIN korumasını kaldırır.<br><br><b>Mesajların ve anahtarların düz metin olarak saklanır.</b><br><br>Kişisel cihazlarda uygulamanın daha hızlı açılmasını sağlar, ancak cihazın kaybolur veya çalınırsa güvenliği azaltır.
security-disable-enter-pin = PIN gir
security-disable-enter-password = Parola gir
security-disable-lead-pin = Yerel Şifrelemeyi kapatmak için PIN'ini gir.
security-disable-lead-password = Yerel Şifrelemeyi kapatmak için parolanı gir.
security-disabling = Şifreleme kapatılıyor
security-disabled = Şifreleme kapatıldı
security-disable-failed = Şifre çözme başarısız
security-disable-failed-text = Şifreleme kapatılamadı: { $error }

security-current-pin = Mevcut PIN'i gir
security-current-password = Mevcut parolayı gir
security-current-lead-pin = Devam etmek için lütfen mevcut PIN'ini gir.
security-current-lead-password = Devam etmek için lütfen mevcut parolanı gir.
security-change-pin = PIN'i değiştir
security-change-password = Parolayı değiştir
security-change-text = Yeni bir güvenlik türü ve kimlik bilgisi seç.
security-changing = Kimlik bilgisi değiştiriliyor
security-changed = Kilit açma yöntemi güncellendi
security-change-failed = Yeniden anahtarlama başarısız
security-change-failed-text = Kimlik bilgisi değiştirilemedi: { $error }

security-preparing = Hazırlanıyor...
security-phase-decrypting = Mesajların şifresi çözülüyor... { $done } / { $total }
security-phase-encrypting = Mesajlar şifreleniyor... { $done } / { $total }
security-phase-rekeying = Mesajlar yeniden şifreleniyor... { $done } / { $total }
security-phase-finalizing = Tamamlanıyor...
security-dont-close = Bu işlem sürerken uygulamayı kapatma

security-keys-ask = Özel anahtarlar gösterilsin mi?
security-keys-title = Anahtarların
security-keys-enter = Özel anahtarları göster
security-keys-lead-pin = Anahtarlarını göstermek için PIN'ini gir.
security-keys-lead-password = Anahtarlarını göstermek için parolanı gir.
security-keys-transfer = Başka cihazda giriş yap
security-keys-transfer-hint = Vector'ü başka bir cihazda kullanmak için bunun yerine <b>{ $button }</b> seçeneğini kullan. Daha hızlıdır ve anahtarların bu cihazdan başkasının okuyabileceği biçimde çıkmaz.
security-keys-warning = Anahtarlarını yalnızca çevrimdışı yedeklemek veya başka bir Nostr uygulamasında kullanmak için göster. Onları gören herkes mesajlarını okuyabilir ve senin adına hareket edebilir.
security-keys-proceed = Yine de göster
security-keys-lead = Anahtarların hesabındır. Onlara sahip olan herkes mesajlarını okuyabilir ve senin adına konuşabilir. <b>Çevrimdışı bir yere yaz ve asla paylaşma.</b>
security-keys-seed = Kurtarma ifadesi
security-keys-nsec = Özel anahtar
security-keys-copy = Kopyala
security-keys-reveal = Göstermek için dokun
security-keys-done = Bitti
security-keys-moving = Başka bir cihaza mı geçiyorsun? Orada bir kodla giriş yap
security-export-failed = Dışa aktarma başarısız

security-migration-running = Bir geçiş zaten sürüyor
security-wait-for-change = Şifreleme değişikliğinin bitmesini bekle
security-not-enabled = Yerel Şifreleme etkin değil
security-already-enabled = Şifreleme zaten etkin
security-account-changed = Hesap değişti, hiçbir şey değiştirilmedi
security-export-external = Bu, harici imzalayıcı hesabı. Kimlik anahtarın imzalayıcı uygulamanda durur, bu cihazda hiç bulunmaz; dolayısıyla burada dışa aktarılacak bir şey yok.
security-export-account-changed = Hesap değişti, bu yüzden hiçbir şey dışa aktarılmadı

security-rekey-starting = Başlatılıyor...
security-rekey-keep-open = Bu işlem sürerken uygulamayı kapatma

security-biometric-offer-title = Biyometri ile korunsun mu?
security-biometric-offer-text = Vector'ın kilidini parmak izin, yüzün veya cihaz PIN'in ile aç. Hatırlanacak Vector PIN'i yok.<br><br>Bunun yerine PIN veya parola belirlemek için İptal'i seç.
security-use-biometrics = Biyometriyi kullan
security-biometric-warning-title = Devam etmeden önce
security-biometric-warning-text = Vector, cihazının ekran kilidiyle korunacak: parmak izi, yüz veya cihaz PIN'i.<br><br><b>Vector'da Yerel Şifrelemeyi önce kapatmadan telefonunun ekran kilidini kaldırma</b>; aksi halde bu cihaz şifreli verilerine erişimini kaybeder ve anahtarlarınla yeniden giriş yapman gerekir.<br><br>PIN'ini değiştirmek veya parmak izi eklemek her zaman güvenlidir.
security-biometric-rejected = Biyometrik donanım anahtarı reddetti, tekrar dene
security-biometric-failed = Biyometri etkinleştirilemedi
security-switch-credential-title = PIN'e veya parolaya geç
security-switch-credential-text = Bundan sonra Vector'ın kilidini açacak kimlik bilgisini seç. Unutursan kurtarma yolu yok!
security-switch-biometric-lead-pin = Biyometrik kilit açmaya geçmek için mevcut PIN'ini gir.
security-switch-biometric-lead-password = Biyometrik kilit açmaya geçmek için mevcut parolanı gir.
security-now-biometric = Artık biyometri ile kilit açılıyor
security-switch-failed = Geçiş yapılamadı
