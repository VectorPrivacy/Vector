### tr: machine-drafted, awaiting review by native speakers.

security-pin = PIN
security-password = Parola
security-pin-desc = 6 haneli bir kod. Hızlı ve kullanışlı.
security-password-desc = Harf ve rakamlardan oluşan bir parola. Daha güvenli ama yazması daha uzun sürer.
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
security-confirm-pin = PIN'i onayla
security-confirm-password = Parolayı onayla
security-reenter-pin = PIN'ini tekrar gir.
security-reenter-password = Parolanı tekrar gir.
security-mismatch-pin = PIN'ler eşleşmedi. Tekrar dene.
security-mismatch-password = Parolalar eşleşmedi. Tekrar dene.

security-enable-title = Şifrelemeyi kur
security-enable-text = Bu cihazdaki verilerini nasıl koruyacağını seç. Unutursan geri almanın yolu yok!
security-enabling = Şifreleme açılıyor
security-enabled = Şifreleme açıldı
security-enable-failed = Şifrelenemedi
security-enable-failed-text = Şifreleme açılamadı: { $error }

security-disable-title = Şifreleme kapatılsın mı?
security-disable-text = Bu cihazdaki tüm verilerinin şifresi çözülür ve PIN koruması kalkar.<br><br><b>Mesajların ve anahtarların şifresiz olarak saklanır.</b><br><br>Kişisel cihazlarda uygulama daha hızlı açılır ama cihazın kaybolur veya çalınırsa verilerin korunmaz.
security-disable-enter-pin = PIN gir
security-disable-enter-password = Parola gir
security-disable-lead-pin = Yerel şifrelemeyi kapatmak için PIN'ini gir.
security-disable-lead-password = Yerel şifrelemeyi kapatmak için parolanı gir.
security-disabling = Şifreleme kapatılıyor
security-disabled = Şifreleme kapatıldı
security-disable-failed = Şifre çözülemedi
security-disable-failed-text = Şifreleme kapatılamadı: { $error }

security-current-pin = Mevcut PIN'i gir
security-current-password = Mevcut parolayı gir
security-current-lead-pin = Devam etmek için mevcut PIN'ini gir.
security-current-lead-password = Devam etmek için mevcut parolanı gir.
security-change-pin = PIN'i değiştir
security-change-password = Parolayı değiştir
security-change-text = PIN mi parola mı kullanacağını seç ve yenisini belirle.
security-changing = PIN veya parola değiştiriliyor
security-changed = Kilit açma yöntemi güncellendi
security-change-failed = Değiştirilemedi
security-change-failed-text = PIN veya parola değiştirilemedi: { $error }

security-preparing = Hazırlanıyor...
security-phase-decrypting = Mesajların şifresi çözülüyor... { $done } / { $total }
security-phase-encrypting = Mesajlar şifreleniyor... { $done } / { $total }
security-phase-rekeying = Mesajlar yeniden şifreleniyor... { $done } / { $total }
security-phase-finalizing = Son işlemler yapılıyor...
security-dont-close = Bu işlem bitene kadar uygulamayı kapatma

security-keys-ask = Özel anahtarlar gösterilsin mi?
security-keys-title = Anahtarların
security-keys-enter = Özel anahtarları göster
security-keys-lead-pin = Anahtarlarını göstermek için PIN'ini gir.
security-keys-lead-password = Anahtarlarını göstermek için parolanı gir.
security-keys-transfer = Başka bir cihazda giriş yap
security-keys-transfer-hint = Vector'ı başka bir cihazda kullanacaksan <b>{ $button }</b> seçeneğini kullan. Daha hızlıdır ve anahtarların bu cihazdan başkasının okuyabileceği şekilde çıkmaz.
security-keys-warning = Anahtarlarını yalnızca çevrimdışı yedeklemek veya başka bir Nostr uygulamasında kullanmak için göster. Gören herkes mesajlarını okuyabilir ve senin yerine geçebilir.
security-keys-proceed = Yine de göster
security-keys-lead = Anahtarların senin hesabındır. Onlara sahip olan herkes mesajlarını okuyabilir ve senin adına yazabilir. <b>Bir kâğıda yaz ve asla paylaşma.</b>
security-keys-seed = Kurtarma ifadesi
security-keys-nsec = Özel anahtar
security-keys-copy = Kopyala
security-keys-reveal = Göstermek için dokun
security-keys-done = Bitti
security-keys-moving = Başka bir cihaza mı geçiyorsun? Orada bir kodla giriş yapabilirsin
security-export-failed = Dışa aktarılamadı

security-migration-running = Devam eden bir taşıma işlemi zaten var
security-wait-for-change = Şifreleme değişikliğinin bitmesini bekle
security-not-enabled = Yerel şifreleme açık değil
security-already-enabled = Şifreleme zaten açık
security-account-changed = Hesap değişti, hiçbir şeye dokunulmadı
security-export-external = Bu hesap harici bir imzalayıcı kullanıyor. Kimlik anahtarın hep imzalayıcı uygulamanda durur, bu cihazda hiç bulunmaz. Yani buradan dışa aktarılacak bir şey yok.
security-export-account-changed = Hesap değişti, bu yüzden hiçbir şey dışa aktarılmadı

security-rekey-starting = Başlatılıyor...
security-rekey-keep-open = Bu işlem sürerken uygulamayı kapatma

security-biometric-offer-title = Biyometriyle korunsun mu?
security-biometric-offer-text = Vector'ın kilidini parmak izin, yüzün veya cihazının PIN'iyle aç. Ayrı bir Vector PIN'i ezberlemen gerekmez.<br><br>PIN veya parola kullanmak istersen “İptal” seçeneğini seç.
security-use-biometrics = Biyometri kullan
security-biometric-warning-title = Devam etmeden önce
security-biometric-warning-text = Vector, cihazının ekran kilidiyle korunacak: parmak izi, yüz veya cihaz PIN'i.<br><br><b>Vector'da yerel şifrelemeyi kapatmadan telefonunun ekran kilidini kaldırma.</b> Yoksa bu cihaz şifreli verilerine erişemez ve anahtarlarınla yeniden giriş yapman gerekir.<br><br>Cihaz PIN'ini değiştirmek veya parmak izi eklemek sorun çıkarmaz.
security-biometric-rejected = Biyometrik donanım anahtarı reddetti, tekrar dene
security-biometric-failed = Biyometri açılamadı
security-switch-credential-title = PIN veya parolaya geç
security-switch-credential-text = Bundan sonra Vector'ın kilidini açacak PIN'i veya parolayı seç. Unutursan geri almanın yolu yok!
security-switch-biometric-lead-pin = Biyometrik kilide geçmek için mevcut PIN'ini gir.
security-switch-biometric-lead-password = Biyometrik kilide geçmek için mevcut parolanı gir.
security-now-biometric = Kilit artık biyometriyle açılıyor
security-switch-failed = Geçiş yapılamadı
