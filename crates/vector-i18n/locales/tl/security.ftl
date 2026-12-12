### tl: machine-drafted, awaiting review by native speakers.

security-pin = PIN
security-password = Password
security-pin-desc = 6-digit na code. Mabilis at maginhawa.
security-password-desc = Text na password. Mas secure, pero mas matagal i-type.
security-continue = Magpatuloy

security-checking-pin = Sinusuri ang PIN mo…
security-checking-password = Sinusuri ang password mo…
security-incorrect-pin = Maling PIN, subukan ulit.
security-incorrect-password = Maling password, subukan ulit.
security-locked-minutes = Masyadong maraming maling subok. Subukan ulit sa { $count } min.
security-locked-seconds = Masyadong maraming maling subok. Subukan ulit sa { $count } s.
security-verify-failed = Hindi ma-verify

security-pin-rules = Maglagay ng 6-digit na PIN.
security-password-rules = Maglagay ng password (4+ karakter).
security-password-short = Masyadong maikli. Gumamit ng hindi bababa sa 4 na karakter.
security-create-pin = Gumawa ng PIN
security-create-password = Gumawa ng Password
security-confirm-pin = Kumpirmahin ang PIN
security-confirm-password = Kumpirmahin ang Password
security-reenter-pin = Ilagay ulit ang PIN mo.
security-reenter-password = Ilagay ulit ang password mo.
security-mismatch-pin = Hindi magkatugma ang mga PIN. Subukan ulit.
security-mismatch-password = Hindi magkatugma ang mga password. Subukan ulit.

security-enable-title = I-set Up ang Encryption
security-enable-text = Piliin kung paano poprotektahan ang local data mo. Walang recovery kapag nakalimutan mo!
security-enabling = Ina-enable ang Encryption
security-enabled = Naka-enable ang encryption
security-enable-failed = Nabigo ang Encryption
security-enable-failed-text = Hindi na-enable ang encryption: { $error }

security-disable-title = I-disable ang Encryption?
security-disable-text = Idi-decrypt nito ang lahat ng local data mo at aalisin ang proteksyon ng PIN.<br><br><b>Maiimbak sa plain text ang mga mensahe at key mo.</b><br><br>Kapaki-pakinabang ito para sa mas mabilis na pagbukas ng app sa mga personal na device, pero binabawasan nito ang seguridad kapag nawala o nanakaw ang device mo.
security-disable-enter-pin = Ilagay ang PIN
security-disable-enter-password = Ilagay ang Password
security-disable-lead-pin = Ilagay ang PIN mo para i-off ang Local Encryption.
security-disable-lead-password = Ilagay ang password mo para i-off ang Local Encryption.
security-disabling = Dini-disable ang Encryption
security-disabled = Naka-disable ang encryption
security-disable-failed = Nabigo ang Decryption
security-disable-failed-text = Hindi na-disable ang encryption: { $error }

security-current-pin = Ilagay ang Kasalukuyang PIN
security-current-password = Ilagay ang Kasalukuyang Password
security-current-lead-pin = Pakilagay ang kasalukuyan mong PIN para magpatuloy.
security-current-lead-password = Pakilagay ang kasalukuyan mong password para magpatuloy.
security-change-pin = Palitan ang PIN
security-change-password = Palitan ang Password
security-change-text = Pumili ng bagong uri ng seguridad at credential.
security-changing = Pinapalitan ang Credential
security-changed = Na-update ang paraan ng pag-unlock
security-change-failed = Nabigo ang Re-keying
security-change-failed-text = Hindi napalitan ang credential: { $error }

security-preparing = Naghahanda...
security-phase-decrypting = Dine-decrypt ang mga mensahe... { $done } / { $total }
security-phase-encrypting = Ine-encrypt ang mga mensahe... { $done } / { $total }
security-phase-rekeying = Muling ine-encrypt ang mga mensahe... { $done } / { $total }
security-phase-finalizing = Tinatapos...
security-dont-close = Huwag isara ang app habang nagpapatuloy ito

security-keys-ask = Ipakita ang mga Private Key?
security-keys-title = Ang mga Key Mo
security-keys-enter = Ipakita ang mga Private Key
security-keys-lead-pin = Ilagay ang PIN mo para ipakita ang mga key mo.
security-keys-lead-password = Ilagay ang password mo para ipakita ang mga key mo.
security-keys-transfer = Mag-sign in sa Ibang Device
security-keys-transfer-hint = Para gamitin ang Vector sa ibang device, gamitin na lang ang <b>{ $button }</b>. Mas mabilis ito, at hindi umaalis sa device na ito ang mga key mo sa anyong mababasa ng iba.
security-keys-warning = Ipakita lang ang mga key mo para i-backup offline o gamitin sa ibang Nostr app. Mababasa ng sinumang makakita nito ang mga mensahe mo at makakakilos bilang ikaw.
security-keys-proceed = Ipakita Pa Rin ang mga Key
security-keys-lead = Ang mga key mo ang account mo. Mababasa ng sinumang may hawak nito ang mga mensahe mo at makakapagsalita bilang ikaw. <b>Isulat ang mga ito offline at huwag kailanman ibahagi.</b>
security-keys-seed = Seed Phrase
security-keys-nsec = Private Key
security-keys-copy = I-copy
security-keys-reveal = I-tap para ipakita
security-keys-done = Tapos na
security-keys-moving = Lilipat sa ibang device? Mag-sign in doon gamit ang code
security-export-failed = Nabigo ang Pag-export

security-migration-running = May migration na nagpapatuloy na
security-wait-for-change = Hintaying matapos ang pagbabago sa encryption
security-not-enabled = Hindi naka-enable ang Local Encryption
security-already-enabled = Naka-enable na ang encryption
security-account-changed = Nagbago ang account, walang binago
security-export-external = External signer account ito. Nasa signer app mo ang identity key mo, hindi kailanman sa device na ito, kaya walang ie-export dito.
security-export-account-changed = Nagbago ang account, kaya walang na-export

security-rekey-starting = Nagsisimula...
security-rekey-keep-open = Huwag isara ang app habang nagpapatuloy ito

security-biometric-offer-title = Protektahan gamit ang Biometrics?
security-biometric-offer-text = I-unlock ang Vector gamit ang fingerprint, mukha, o PIN ng device mo. Walang Vector PIN na kailangang tandaan.<br><br>Piliin ang Kanselahin para magtakda na lang ng PIN o Password.
security-use-biometrics = Gamitin ang Biometrics
security-biometric-warning-title = Bago magpatuloy
security-biometric-warning-text = Poprotektahan ang Vector ng screen lock ng device mo: fingerprint, mukha, o PIN ng device.<br><br><b>Huwag alisin ang screen lock ng phone mo nang hindi muna dini-disable ang Local Encryption sa Vector</b>, o mawawalan ng access ang device na ito sa naka-encrypt na data nito at kailangan mong mag-sign in ulit gamit ang mga key mo.<br><br>Laging ligtas ang pagpalit ng PIN o pagdagdag ng fingerprint.
security-biometric-rejected = Tinanggihan ng biometric hardware ang key, subukan ulit
security-biometric-failed = Hindi ma-enable ang biometrics
security-switch-credential-title = Lumipat sa PIN o Password
security-switch-credential-text = Piliin ang credential na magbubukas sa Vector mula ngayon. Walang recovery kapag nakalimutan mo!
security-switch-biometric-lead-pin = Ilagay ang kasalukuyan mong PIN para lumipat sa biometric unlock.
security-switch-biometric-lead-password = Ilagay ang kasalukuyan mong password para lumipat sa biometric unlock.
security-now-biometric = Biometrics na ang pang-unlock
security-switch-failed = Hindi makalipat
