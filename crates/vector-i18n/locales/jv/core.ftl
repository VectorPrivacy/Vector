### jv: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Unggahan macet: { $server } ora nampa apa-apa suwene { $seconds } d ({ $sent } saka { $total } bita wis dikirim)

core-upload-stalled-received-all-bytes = Unggahan macet: { $server } nampa kabeh { $total } bita nanging ora mangsuli sajrone { $seconds } d

core-upload-request-failed = Panyuwunan unggah gagal: { $error }

core-upload-no-upload-attempts-were = Ora ana upaya unggah sing ditindakake

core-upload-accepted-upload-but-blob = { $server } nampa unggahan nanging blob ora bisa dijupuk maneh

core-upload-no-media-server-configured = Ora ana server media sing disetel.

core-upload-accept-files = { $host } ora nampa berkas { $kind }.

core-upload-refused-files-before = { $host } wis tau nolak berkas { $size }.

core-upload-today-upload-allowance-used = Jatah unggah { $limit } dina iki ing { $host } wis entek ({ $used } wis diunggah). Direset ing tengah wengi UTC.

core-upload-today-s-upload-allowance-on-is = Jatah unggah dina iki ing { $host } wis entek. Direset ing tengah wengi UTC.

core-upload-storage-full-delete-some = Panyimpenanmu ing { $host } kebak ({ $used } saka { $limit }). Busaken sawetara berkas ing kana, utawa nganggo server liya.

core-upload-storage-full = Panyimpenanmu ing { $host } kebak.

core-upload-allows-files-up-account = { $host } ngidini berkas nganti { $limit } kanggo akunmu.

core-upload-accept-file-large = { $host } ora gelem nampa berkas sing gedhene mengkene.

core-upload-accept-kind-file = { $host } ora nampa jinis berkas iki.

core-upload-only-takes-uploads-from = { $host } mung nampa unggahan saka akun Vector sing dikenali. { $detail }

core-upload-rate-limiting-try-again = { $host } mbatesi kowe; coba maneh ing { $seconds } d.

core-upload-is-rate-limiting-you-try-again = { $host } mbatesi kowe; coba maneh sedhela maneh.

core-upload-out-space = { $host } kehabisan ruang.

core-upload-blocked-file = { $host } mblokir berkas iki.

core-upload-vector-checking-time-relays = Vector lagi mriksa wektu karo relaymu; coba maneh sedhela maneh.

core-upload-turn-decentralised-clock-settings = Urupake Jam Desentralisasi ing Setelan, utawa setel jam piranti iki supaya anyar kanthi otomatis.

core-upload-rejected-upload-signature-timestamp = { $host } nolak timestamp tandha tangan unggahan — jam piranti iki bisa uga salah.

core-upload-rejected-upload-authorization = { $host } nolak otorisasi unggahan ({ $detail }).

core-upload-hit-internal-error = { $host } ngalami kesalahan internal.

core-upload-refused-vector-upload-signature = { $host } nolak tandha tangan unggahan Vector ({ $detail }).

core-upload-having-trouble-http = { $host } lagi ana masalah (HTTP { $status }).

core-upload-request-failed-short = Panyuwunan unggah gagal

core-upload-cancelled = Unggahan dibatalake

core-upload-stalled = Unggahan macet

core-upload-stopped-accepting-file-mid = { $host } mandheg nampa berkas ing tengah dalan.

core-upload-could-not-reached = { $host } ora bisa digayuh.

core-upload-altered-file-instead-storing = { $host } ngowahi berkas, dudu nyimpen.

core-upload-no-media-server-is-configured-add = Ora ana server media sing disetel. Tambah siji ing Setelan → Jaringan.

core-upload-no-media-server-accepted = Ora ana server media sing nampa berkas:

core-upload-i2p-only-media-servers = Mung I2P urip, mula server mediamu mati.

core-upload-take-uploads-from-account = { $host } ora gelem nampa unggahan saka akun iki.

core-upload-allows-files-up = { $host } ngidini berkas nganti { $bytes }.

core-upload-invalid-server-url = URL server ora valid: { $error }

core-upload-clock-slow = { $host } ngomong jam piranti iki kalambat kira-kira { $span }. { $hint }

core-upload-clock-fast = { $host } ngomong jam piranti iki kecepeten kira-kira { $span }. { $hint }

core-span-seconds = { $count ->
   *[other] { $count } detik
}

core-span-minutes = { $count ->
   *[other] { $count } menit
}

core-span-hours = { $count ->
   *[other] { $count } jam
}

core-span-days = { $count ->
   *[other] { $count } dina
}

core-media-server-url-cannot-empty = URL ora oleh kosong

core-media-server-url-must-use-https = URL kudu nganggo https:// utawa http://

core-media-server-url-must-include-host = URL kudu ana host-e

core-media-server-invalid-url = URL ora valid: { $error }

core-reaction-message-reached-reaction-limit = Pesen iki wis tekan watesan reaksi

core-reaction-used-all-new-reactions = Kowe wis nggunakake kabeh reaksi anyar ing pesen iki

core-call-calls-not-available = Telpon ora kasedhiya

core-call-voice-available-platform-yet = Swara durung kasedhiya ing platform iki

core-call-not-available-platform = Ora kasedhiya ing platform iki

core-call-not-valid-npub = Dudu npub sing valid

core-call-leave-voice-channel-first = Metu saka kanal swara dhisik

core-call-already-call = Wis ana ing telpon

core-call-no-incoming-call-accept = Ora ana telpon mlebu kanggo ditampa

core-call-no-call = Ora ana telpon

core-call-they-cannot-receive-video = Dheweke ora bisa nampa video
core-call-their-vector-cannot-play = Vector-e ora bisa muter videomu. Versi sing luwih anyar bisa.

core-call-screen-recording-off-vector = Rekaman layar mati kanggo Vector ing Setelan Sistem

core-voice-not-call = Ora ana ing telpon iki

core-voice-unavailable = Swara ora kasedhiya: { $error }

core-voice-end-call-first = Rampungna telponmu dhisik

core-voice-channel = Iku dudu kanal swara

core-voice-channel-key-hasn-arrived = Kunci kanal iki durung teka

core-voice-connect-channel = Kowe ora bisa nyambung menyang kanal iki

core-voice-share-video-channel = Kowe ora bisa nuduhake video ing kanal iki

core-voice-not-in-that-call = Ora ana ing telpon kuwi

core-voice-moderator-muted-call = Moderator nyenyapke kowe ing telpon iki

core-voice-moderator-deafened-call = Moderator nulikake kowe ing telpon iki

core-voice-video-ready-call-yet = Video durung siyap ing telpon iki

core-voice-they-share-video-here = Dheweke ora bisa nuduhake video ing kene

core-voice-no-such-channel = Ora ana kanal kuwi

core-preset-one-message = { $count ->
   *[other] { $count } kena
} ing siji pesen

core-preset-window = { $count ->
   *[other] { $count } kena
} ing jendhela

core-preset-trips = Kepicu ing { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
   *[other] { $count } tembung
} ing dhaptar, dicocogake minangka tembung utuh kajaba dibungkus nganggo *.

core-preset-link-domains = Domain link

core-preset-blocked-subdomains-included = { $count ->
   *[other] { $count } domain
} diblokir, subdomain kalebu.

core-preset-same-message-repeated = Pesen padha dibaleni

core-preset-one-account-posting-same = Siji akun ngirim perkara sing padha baleni sajrone { $minutes ->
   *[other] { $minutes } menit
}. Huruf gedhe/cilik, tandha wacan lan angka ora digatekake, mula ngowahi iku ora mbantu.

core-preset-one-account-posting-the-same-thing = Siji akun ngirim perkara sing padha baleni. Huruf gedhe/cilik, tandha wacan lan angka ora digatekake, mula ngowahi iku ora mbantu.

core-preset-posting-too-fast = Ngirim kecepeten

core-preset-one-account-messages-counted = Pesen siji akun diitung sajrone { $seconds ->
   *[other] { $seconds } detik
} apa wae, apa wae isine.

core-preset-mass-tagging = Tag massal

core-preset-how-many-distinct-people = Pira wong BEDA sing disebut ing siji pesen. Nyebut wong sing padha baleni diitung sepisan.

core-preset-many-accounts-one-line = Akeh akun, siji baris

core-preset-more-separate-accounts-posting = { $count } utawa luwih akun beda ngirim baris sing padha bebarengan. Wujud raid.

core-preset-join-flood = Banjir gabung

core-preset-more-joins-within-minutes = { $count } utawa luwih gabung sajrone { $minutes ->
   *[other] { $minutes } menit
}.

core-preset-new-account = Akun anyar

core-preset-joined-less-than-hours = Gabung kurang saka { $hours ->
   *[other] { $hours } jam
} kepungkur.

core-preset-barely-posted = Meh ora tau ngirim

core-preset-posted-most = Ngirim paling akeh { $count ->
   *[other] { $count } pesen
}.

core-preset-someone-posts-word-from = Ana sing ngirim tembung saka dhaptarmu.

core-preset-words-catch = Tembung sing dicekel

core-preset-one-per-line-use = Siji saben baris. Gunakake *tembung* kanggo nyocogake ing njero tembung sing luwih dawa.

core-preset-someone-posts-link-domain = Ana sing ngirim link menyang domain ing dhaptarmu.

core-preset-domains-block = Domain sing diblokir

core-preset-one-per-line-matches = Siji saben baris. Cocog karo domain lan subdomaine.

core-preset-one-account-posting-same-thing-over-over = Siji akun ngirim perkara sing padha baleni sajrone setengah jam. Huruf gedhe/cilik, tandha wacan lan angka ora digatekake, mula ngowahi iku ora mbantu.

core-preset-one-message-naming-crowd = Siji pesen sing nyebut akeh wong. Ngitung wong beda, mula rong puluh ping kanggo siji wong iku siji wong — ngganggu, nanging dudu raid.

core-preset-one-account-posting-faster = Siji akun ngirim luwih cepet tinimbang wong biasa ngetik, apa wae sing diomongake. Nyekel spammer sing ngowahi teks mung cukup supaya katon beda saben wektu.

core-preset-over-how-many-seconds = Sajrone pirang detik

core-preset-span-counts-within-10 = Rentang sing diitung. 10 nyekel lonjakan; 60 nyekel banjir sing terus-terusan.

core-preset-separate-accounts-posting-same = Akun beda ngirim baris sing padha bebarengan. Wujud raid.

core-preset-vector-defaults = Bawaan Vector

core-preset-raid-detection-running-here = Deteksi raid, wis mlaku ing kene. Bukak kanggo maca saben aturan, utawa simpen versimu dhewe.

core-preset-swarm-fresh-accounts-posting = Gerombolan akun anyar ngirim siji baris

core-preset-built-anti-raid-policy = Kabijakan Anti-Raid Bawaan: ndeteksi raid kanthi proaktif lan ngabari kowe nganggo dhaptar kang dicurigai kanggo ditangani cepet.

core-preset-what-these-rules-do = Apa sing ditindakake aturan iki

core-preset-every-rule-runs-here = Saben aturan sing mlaku ing kene, miturut urutan.

core-preset-how-much-takes-trip = Sepira akeh kanggo nyicipake aturan, lan sepira yakin asile.

core-preset-scam-links = Link Penipuan

core-preset-blocks-link-shorteners-redirectors = Mblokir pemendhek link lan redirector sing dienggo ndhelikake penipuan.

core-preset-claim-airdrop-bit-ly = Jaluken airdropmu ing bit.ly/…

core-preset-only-catches-shorteners-bundled = Mung nyekel pemendhek ing dhaptar bawaan, plus domain apa wae sing kok tambahake.

core-preset-also-block-these-domains = Blokir uga domain iki

core-preset-one-per-line-bundled = Siji saben baris. Dhaptar pemendhek bawaan tansah kalebu.

core-preset-never-flag-these-domains = Aja tau tandhani domain iki

core-preset-own-links-docs-anything = Link dhewe, dokumen, apa wae sing kok percaya.

core-preset-no-spam = Tanpa Spam

core-preset-same-message-over-over = Pesen padha baleni, saka siji akun utawa akeh.

core-preset-same-pitch-twelve-times = Tawaran sing padha, rolas kali

core-preset-counts-shapes-not-words = Ngitung wujud, dudu tembung: ngowahi huruf gedhe/cilik, tandha wacan utawa angka ora mbantu spammer.

core-preset-word-filter = Filter Tembung

core-preset-any-list-words-choose = Dhaptar tembung apa wae sing kok pilih, kanthi pangecualian saben kanal.

core-preset-spoilers-slurs-scam-phrase = Spoiler, ujaran sengit, utawa frasa penipuan

core-preset-whole-words-default-filtering = Tembung utuh kanthi bawaan, mula nyaring "art" ora ngganggu "start".

core-preset-allowed-these-channels = Diidini ing kanal iki

core-preset-filter-ignores-these-channels = Filter ora nggatekake kanal iki babar pisan.

core-preset-mass-tagging-name = Tag Massal

core-preset-one-message-names-crowd = Siji pesen sing nyebut akeh wong, dudu siji wong.

core-preset-post-tagging-twelve-people = Kiriman sing nge-tag rolas wong bebarengan

core-preset-counts-distinct-people-per = Ngitung wong beda saben pesen: nge-ping siji wong rong puluh kali diwaca siji, amarga pancen siji.

core-preset-announcement-channels-where-tagging = Kanal pengumuman ing ngendi nge-tag kabeh wong pancen tujuane.

core-preset-rate-limit = Watesan Kacepetan

core-preset-too-many-messages-too = Kakehan pesen kecepeten saka siji akun, apa wae isine.

core-preset-twelve-messages-ten-seconds = Rolas pesen sajrone sepuluh detik

core-preset-counts-messages-not-content = Ngitung pesen, dudu isi: wong sing ngetik cepet ing kanal rame bisa kepicu, mula pratinjau dhisik sadurunge diaktifake.

core-preset-start-from-scratch = Wiwiti saka nol

core-preset-empty-policy-name-add = Kabijakan kosong. Wenehi jeneng, tambah aturan sing dikarepake, pratinjau sadurunge apa wae mlaku.

core-preset-whatever-community-actually-needs = Apa wae sing bener-bener dibutuhake komunitas iki

core-preset-policy-no-rules-catches = Kabijakan tanpa aturan ora nyekel apa-apa, lan pratinjau bakal ngandhani.

core-preset-policy-name = Jeneng kabijakan

core-preset-what-will-see-list = Apa sing bakal katon ing dhaptar.

core-preset-add-many-like-any = Tambah sakarepmu. Siji wae bisa ngukum dhewe.

core-preset-these-channels-ignored-entirely = Kanal iki ora digatekake babar pisan.

core-preset-new-policy = Kabijakan anyar

core-preset-words = Tembung

core-preset-patterns = Pola

core-preset-rules = Aturan

core-preset-expressions = { $count ->
   *[other] { $count } ekspresi
} dicocogake karo saben pesen.

core-preset-hits = { $count ->
   *[other] { $count } kena
}

core-preset-then = { $first }, banjur { $next }

core-policy-posted-same-message-other = Ngirim pesen sing padha karo { $count } { $count ->
   *[other] anggota liyane
} — “{ $quoted }”

core-policy-joined-burst = Gabung ing lonjakan { $count }

core-policy-barely-posted = Meh ora tau ngirim

core-policy-repeated-one-message-times = Mbaleni siji pesen { $count ->
   *[other] { $count } kali
}

core-policy-posted-flagged-link = Ngirim { $count ->
   *[other] { $count } link sing ditandhani
}

core-policy-posted-flagged-link-s = Ngirim { $count ->
   *[other] { $count } link sing ditandhani
}: { $domains }

core-policy-used-time = Nggunakake { $name } { $count ->
   *[other] ({ $count } kali)
}

core-policy-matched-rule = Cocog aturan { $rule }

core-policy-long-standing-member = Anggota lawas

core-policy-sent-messages = Ngirim { $count ->
   *[other] { $count } pesen
} sajrone { $seconds } d

core-raid-community-owner = Pemilik komunitas

core-raid-holds-role = Nyekel peran

core-raid-posted-same-message-other = Ngirim pesen sing padha karo { $count } { $count ->
   *[other] anggota liyane
}

core-raid-joined-last-24h = Gabung sajrone 24 jam pungkasan

core-raid-never-posted = Durung tau ngirim

core-raid-only-message = Mung { $count ->
   *[other] { $count } pesen
}

core-raid-repeats-one-message = Mbaleni siji pesen

core-raid-long-standing-active-member = Anggota lawas sing aktif

core-raid-varied-conversation-history = Riwayat obrolan sing maneka warna

core-community-svg-supported-community-icons = SVG ora didhukung kanggo ikon utawa banner komunitas

core-community-relay-stopped-answering = Relay mandheg mangsuli

core-community-still-connecting-wait-moment = { $network } isih nyambung. Entenana sedhela lan coba maneh.

core-community-none-community-relays-reachable = Ora ana relay komunitas iki sing bisa digayuh ing { $network }.

core-community-no-relay-accepted-event = Ora ana relay sing nampa event

core-community-no-relay-accepted-the-event-within = Ora ana relay sing nampa event sajrone { $seconds } d

core-community-only-community-staff-hold = Mung staf komunitas sing nyekel kunci tulis komunitas iki; jaluken admin ngirim maneh promosimu

core-community-already-invite-link-labeled = Kowe wis duwe link undhangan kanthi label “{ $label }”. Pilih label liya.

core-community-needs-permission = { $action } mbutuhake ijin { $permission }

core-community-category-needs-name = Kategori butuh jeneng

core-community-holds-most-categories = Komunitas nyekel paling akeh { $max } kategori

core-community-no-room-another-category = Ora ana ruang kanggo kategori liyane

core-community-no-room-between-those = Ora ana ruang ing antarane kategori kuwi

core-community-no-room-between-those-channels = Ora ana ruang ing antarane kanal kuwi

core-community-category-sets-own-permissions = Kategori iki nyetel ijine dhewe, mula kanal ing njerone butuh Kelola Peran kanggo ngatur

core-community-duplicate-private-channel-read = Kowe ora bisa nduplikat kanal pribadi sing ora bisa kok waca

core-community-channel-permissions-set-above = Kanal iki duwe ijin sing disetel ing ndhuwur peranmu, mula mung wong ing ndhuwurmu sing bisa nduplikat

core-community-channel-made-but-not = Kanal wis digawe, nanging ora kabeh disalin: { $error }

core-community-no-room-order-these = Ora ana ruang kanggo ngurutake iki

core-community-making-channel-private-needs = Ndadekake kanal pribadi butuh komunitas nganggo peran anyar

core-community-only-edit-private-channel = Kowe mung bisa nyunting kanal pribadi sing bisa kok waca
core-community-turn-view-channel-back = Uripna maneh “Deleng Kanal” kanggo kabeh wong sadurunge ndadekake kanal iki umum

core-community-channel-public-every-member = Kanal iki umum: saben anggota wis bisa maca

core-community-channel-is-public-every-member-already = Kanal iki umum — saben anggota wis bisa maca

core-community-not-authorized-manage-channel = Ora diijini ngatur akses kanal iki

core-community-channel-no-permission-less = Kanal iki ora duwe peran akses tanpa ijin kanggo diwenehake

core-community-channel-public-there-no = Kanal iki umum — ora ana akses sing bisa dicabut

core-community-owner-supreme-cannot-removed = Pemilik iku paling dhuwur lan ora bisa dicopot

core-community-channel-access-role-not = Peran akses kanal iki durung dilipat — coba maneh yen control plane wis nyedhiyakake

core-community-we-hold-no-key = Kita ora nyekel kunci kanggo kanal iki, mula ora bisa dirotasi

core-community-roster-read-whole-no = Daftar anggota ora bisa diwaca kabeh, mula durung ana kanal sing dirotasi

core-community-the-roster-couldn-t-be-read = Daftar anggota ora bisa diwaca kabeh, mula durung ana kanal sing dirotasi; nyoba maneh ing follow sabanjure

core-community-too-many-invite-links = Kakehan link undhangan kanggo disinkronake: busak sawetara, utawa ayo kadaluwarsa dhisik

core-community-private-channel-key-not = Kunci kanal pribadi iki durung teka

core-community-copy-invite-list-read = Salinan dhaptar undhanganmu ora bisa diwaca, mula ora ditimpa: { $error }

core-community-channel-pins-sealed-under = Pin kanal iki disegel nganggo kunci sing ora kok sekel; mbukak pin bakal mbusake

core-community-channel-already-holds-pins = Kanal iki wis nyekel { $max } pin; copot siji dhisik
core-dm-already-holds-pins = Obrolan iki wis ana { $max } pin. Copot siji dhisik.

core-community-message-not-found-device = Pesen ora ditemokake ing riwayat piranti iki

core-community-message-wrap-no-longer = Wrap pesen ora disedhiyakake maneh relay komunitas iki

core-community-message-from-key-epoch = Pesen kuwi saka epoch kunci sing ora disekel piranti iki maneh

core-community-message-seal-form-cannot = Wujud segel pesen iki ora bisa dipin

core-community-message-proof-did-not = Bukti pesen iki ora lulus verifikasi

core-community-message-from-root-epoch = Pesen kuwi saka epoch root sing ora disekel piranti iki maneh

core-community-no-invite-list-found = Ora ana dhaptar undhangan sing bisa dicabut

core-community-control-plane-read-whole = Control Plane ora bisa diwaca kabeh

core-community-invite-expired = Undhangan iki wis kadaluwarsa

core-community-invite-link-been-revoked = Link undhangan iki wis dicabut

core-community-invite-bundle-not-found = Bundel undhangan ora ditemokake ing relay

core-community-timed-out-here-until = Kowe lagi dijeda ing kene nganti { $time }

core-community-not-authorized-kick-member = Ora diijini nendhang anggota iki

core-community-only-time-out-members = Kowe mung bisa ngeja anggota ing ngisormu, nganggo Timeout Anggota

core-community-nickname-hold-line-breaks = Jeneng julukan ora oleh ana baris anyar utawa aksara kontrol

core-community-nickname-most-characters = Jeneng julukan paling akeh { $max } aksara

core-community-change-nickname-here = Kowe ora bisa ngganti jeneng julukanmu ing kene

core-community-only-change-nicknames-members = Kowe mung bisa ngganti jeneng julukan anggota ing ngisormu, nganggo Kelola Jeneng Julukan

core-community-do-not-outrank-member = Pangkatmu ora luwih dhuwur saka anggota iki

core-community-rescuing-stranded-members-requires = Nylametake anggota sing kepeksa butuh wewenang rotasi (pemilik utawa BAN)

core-community-rescue-requires-split-community = Panylametan butuh komunitas sing kapisah (ora ana pk kontrol sing disekel)

core-community-dissolved-accepts-no-new = Komunitas iki dibubarake — ora nampa tindakan moderasi anyar

core-community-hide-message-channel = Kowe ora bisa ndhelikake pesen kuwi ing kanal iki
core-community-hide-system-channel = Kowe ora bisa ndhelikake pesen sistem ing kanal iki

core-community-only-owner-dissolve-community = Mung pemilik sing bisa mbubarake komunitas

core-community-been-dissolved-cannot-founded = Komunitas iki wis dibubarake; ora bisa didegake maneh

core-community-founding-requires-ban-permission = Ndegake maneh butuh ijin BAN lan pangkat luwih dhuwur saka saben anggota sing dicopot

core-community-control-plane-too-deep = Control plane komunitas kadalon banget kanggo diwaca kabeh saiki; ndegake maneh mandheg supaya ora ana anggota sing ketinggalan.

core-community-do-member = Kowe ora bisa nindakake iku marang anggota iki

core-community-move-them-voice-channel = Pindhahna dheweke menyang kanal swara

core-community-banned-from-community = Kowe diblokir saka komunitas iki

core-community-fragment-would-not-open = Ana fragmen sing ora gelem dibukak, lan bisa uga salinan paling anyar — nolak nulis

core-community-no-relay-we-write = Ora ana relay sing kita tulis sing mangsuli bacaan

core-community-hold-fragments-refusing-rewrite = Nyekel { $count } saka { $total } fragmen — nolak nulis ulang set sing durung diwaca kabeh

core-community-tombstone-published-but-relays = Tombstone wis diterbitake nanging ora ana ing relay

core-community-admin-rights-synced-device = Hak adminmu durung disinkronake ing piranti iki — bukak komunitas maneh lan coba maneh

core-community-founded-mid-action-epoch = Komunitas didegake maneh nalika tindakan (epoch { $old } -> { $new }); coba maneh

core-community-hold-community-staff-write = Kowe ora nyekel kunci tulis staf komunitas iki, mula durung bisa promosi dadi staf

core-community-held-staff-write-key = Kunci tulis staf komunitas iki sing disekel rusak; sinkron ulang sadurunge promosi

core-community-only-community-owner-grant = Mung pemilik komunitas sing bisa ngewenehi @admin

core-community-only-community-owner-revoke = Mung pemilik komunitas sing bisa nyabut @admin

core-community-managing-roles-needs-manage = Ngatur peran butuh ijin Kelola Peran

core-community-role-current-state-could = Kahanan peran iki saiki ora bisa dijupuk; coba maneh yen relay wis nyedhiyakake control plane

core-community-holds-most-roles = Komunitas nyekel paling akeh { $max } peran

core-community-there-no-room-beneath = Ora ana ruang ing ngisor perananmu kanggo sing anyar; urutake maneh peran dhisik

core-community-give-role-permissions-hold = Kowe ora bisa ngewenehi peran ijin sing ora kok sekel

core-community-only-edit-roles-beneath = Kowe mung bisa nyunting peran ing ngisor perananmu dhewe

core-community-role-channel-changed-once = Kanal peran ora bisa diganti yen wis digawe

core-community-move-permissions-hold = Kowe ora bisa mindhah "{ $role }": duwe ijin sing ora kok sekel

core-community-still-uses-legacy-roster = Komunitas iki isih nganggo dhaptar anggota lawas

core-community-roles-read-try-again = Peran komunitas ora bisa diwaca; coba maneh

core-community-no-room-left-bottom = Ora ana ruang ing ngisor; urutake maneh peran dhisik

core-community-only-move-roles-beneath = Kowe mung bisa mindhah peran ing ngisor perananmu, menyang panggonan ing ngisor perananmu

core-community-no-room-between-those-roles-move = Ora ana ruang ing antarane peran kuwi; pindhahna tanggane dhisik

core-community-moving-there-would-take = Mindhah "{ $role }" mrono bakal njupuk saka anggota sing ora bisa kok wenehi

core-community-only-delete-roles-beneath = Kowe mung bisa mbusak peran ing ngisor perananmu

core-community-give-everyone-permissions-hold = Kowe ora bisa ngewenehi kabeh wong ijin sing ora kok sekel

core-community-only-channel-permissions-set = Mung ijin kanal sing bisa disetel saben kanal

core-community-no-such-channel-category = Ora ana kanal utawa kategori kuwi

core-community-owner-holds-every-permission = Pemilik nyekel kabeh ijin ing ngendi wae

core-community-only-set-permissions-hold = Kowe mung bisa nyetel ijin sing kok sekel, kanggo peran lan anggota ing ngisormu

core-community-syncing-swaps-permissions-set = Sinkronisasi nuker ijin sing ora bisa kok setel; jaluken wong sing bisa

core-community-change-who-see-private = Kowe ora bisa ngganti sapa sing bisa ndeleng kanal pribadi iki: kowe dhewe ora duwe akses.

core-community-device-hold-channel-key = Piranti iki ora nyekel kunci kanal kuwi

core-community-active-signer-account = Signer sing aktif dudu akun iki

core-community-roster-read-whole-no-key-delivered = Daftar anggota ora bisa diwaca kabeh; ora ana kunci sing dikirim

core-community-only-owner-moves-community = Mung pemilik sing bisa mindhah komunitas menyang peran anyar

core-community-already-uses-new-roles = Komunitas iki wis nganggo peran anyar

core-community-moves-new-roles-most = Komunitas pindhah menyang peran anyar kanthi paling akeh { $max } kanal

core-community-too-many-roles-carry = Kakehan peran kanggo digawa

core-community-the-control-plane-couldn-t-be = Control plane ora bisa diwaca kabeh; ora ana sing diowahi

core-community-member-holds-permissions-their = Anggota iki nyekel ijin sing ora kok duwe, mula keputusane ora bisa disimpen; jaluken wong sing nyekel

core-community-member-decided-more-than = Anggota iki mutusake luwih saka sing bisa disimpen siji rekaman; ora ana sing diowahi

core-community-member-earlier-record-being = Rekaman sadurunge anggota iki ora disedhiyakake; ora ana sing diowahi, coba maneh sedhela maneh

core-community-only-owner-sets-owner = Mung pemilik sing nyetel peran pemilik

core-community-owner-holds-roles-only = Pemilik nyekel peran mung ing peran anyar

core-community-only-change-roles-members = Kowe mung bisa ngganti peran anggota ing ngisormu

core-community-grant-beneath-own-role = Kowe ora bisa ngewenehi "{ $role }": ora ana ing ngisor perananmu dhewe

core-community-remove-beneath-own-role = Kowe ora bisa nyopot "{ $role }": ora ana ing ngisor perananmu dhewe

core-community-member-holds-most-roles = Anggota nyekel paling akeh { $max } peran

core-community-give-opens-access-someone = Kowe ora bisa ngewenehi { $what }: mbukak { $channels } sing ora kok duwe aksese. Wong sing duwe akses sing kudu nindakake, utawa entuk akses dhisik.

core-community-member-current-grant-could = Pawewehan anggota iki saiki ora bisa dijupuk; coba maneh yen relay wis nyedhiyakake control plane

core-community-editing-banlist-needs-ban = Nyunting dhaptar blokir butuh ijin BAN

core-community-you-do-not-outrank-a-member = Pangkatmu ora luwih dhuwur saka anggota sing dituju blokir iki

core-community-private-channel-details-sealed = Rincian kanal pribadi iki disegel nganggo kunci sing ora ana ing piranti iki

core-community-history-read-full-try = Riwayat komunitas iki ora bisa diwaca kabeh; coba maneh sedhela maneh

core-move-relay-address = { $address } dudu alamat relay

core-move-community-needs-least-one = Komunitas butuh paling ora siji relay

core-move-community-lists-most-relays = Komunitas nyathet paling akeh { $max } relay

core-move-answer = { $relay } ora mangsuli

core-move-account-changed-during-move = Akun owah nalika dipindhah

core-move-accept-which-concord-community = { $relay } ora nampa { $what }, sing dibutuhake komunitas Concord, mula ora ana sing diowahi. Dheweke ngomong: { $error }

core-move-rate-limiting-check-relay = Dheweke mbatesi pamriksan, lan relay sing mbuwang apa sing ditampa nalika sibuk bakal ngilangi kiriman komunitas iki nalika rame.

core-move-said-saved-test-but = { $relay } ngomong wis nyimpen { $what } tes nanging ora nyedhiyakake maneh, mula ora ana sing diowahi.{ $load }

core-move-only-reached-over-device = { $relay } mung bisa digayuh liwat { $kind }, lan piranti iki ora nganggo { $kind } saiki, mula ora bisa dipriksa lan ora ana sing diowahi.

core-move-checking = Mriksa { $relay }

core-move-checking-relays = Mriksa { $count ->
   *[other] { $count } relay
}

core-move-copying-message-history-far = Nyalin riwayat pesen ({ $count } nganti saiki)

core-move-refused-some-message-history = { $relay } nolak sawetara riwayat pesen ({ $error })

core-move-catching-up-anything-posted = Nututi apa wae sing dikirim sauntara

core-move-channel-histories-read-whole = { $count ->
   *[other] { $count } riwayat kanal
} ora bisa diwaca kabeh saka relay lawas, mula sawetara kiriman lawas bisa ilang ing sing anyar

core-move-reading-community-from-relays = Maca komunitas saka relaye

core-move-none-relays-could-read = Ora ana relaye sing bisa diwaca

core-move-read-end = { $relay } ora bisa diwaca nganti entek

core-move-read-whole = Ora bisa diwaca kabeh

core-move-community-rules-read-full = Aturan komunitas iki ora bisa diwaca kabeh ({ $error }), mula ora ana sing diowahi.

core-move-parts-community-history-read = { $count ->
   *[other] { $count } bagean
} riwayat komunitas ora bisa diwaca kabeh saka relay lawase

core-move-copying-community-structure = Nyalin struktur komunitas

core-move-accept-all-community-events = { $relay } ora nampa kabeh event komunitas, mula ora ana sing diowahi. Dheweke ngomong: { $error }

core-move-confirming-holds = Mesthekake { $relay } nyekel

core-move-accepted-community-events-but = { $relay } nampa event komunitas nanging ora nyedhiyakake kabeh maneh, mula ora ana sing diowahi.

core-move-announcing-move = Ngumumake pindhahan

core-move-community-no-longer-held = Komunitas iki ora disekel maneh

core-move-community-relays-changed-while = Relay komunitas owah nalika pindhahan iki mlaku, mula ora ana sing diumumake; coba maneh

core-move-none-current-relays-took = Ora ana relay saiki sing nampa pengumuman, mula anggota ora bisa ngerti babagan pindhahan lan ora ana sing diowahi ({ $error })

core-move-take-announcement = { $relay } ora nampa pengumuman ({ $error })

core-move-updating-community-list = Nganyari dhaptar komunitasmu

core-channel-join-calls-channel = Kowe ora bisa melu telpon ing kanal iki

core-channel-only-channel-writers-post = Mung panulis kanal iki sing bisa ngirim ing kene

core-crypto-account-changed-before-write = Akun owah sadurunge tulisan iki; kuncine ora kebukak maneh

core-crypto-decryption-failed-wrong-key = Dekripsi gagal (kunci salah utawa data rusak)

core-crypto-account-key-derivation-from = Derivasi kunci akun iki saka Vector sing luwih anyar; anyari kanggo mbukak

core-crypto-account-key-derivation-record = Rekaman derivasi kunci akun iki rusak

core-crypto-account-encryption-changed-while = Enkripsi akun iki owah nalika mbukak kunci; lebokna PIN-mu maneh

core-crypto-incorrect-password = Tembung sandhi salah

core-crypto-encryption-failed = Enkripsi gagal: { $error }

core-crypto-file-too-large-encrypt = Berkas gedhe banget kanggo dienkripsi minangka siji lampiran (luwih saka 64 GiB)

core-crypto-refusing-download-name-outside = Nolak jeneng undhuhan ing njaba folder undhuhan

core-crypto-file-changed-while-being = Berkas owah nalika dikirim. Lampirna maneh kanggo ngirim.

core-delete-account-changed-before-deletion = Akun owah sadurunge pambusakan ditandhatangani

core-emoji-pack-not-found-any = Pack ora ditemokake ing relay apa wae

core-emoji-equip-most-packs-remove = Kowe bisa nganggo paling akeh { $max } pack. Busak siji kanggo nambah liyane.

core-emoji-pack-hold-most-emojis = Pack bisa nyekel paling akeh { $max } emoji.

core-emoji-cannot-delete-pack-own = Ora bisa mbusak pack sing dudu duwekmu

core-emoji-account-swapped-during-reorder = Akun ditukar nalika ngurutake maneh — dibatalake

core-send-too-large-send-once = Gedhe banget kanggo dikirim: { $size } sawise dienkripsi, relay mung nampa paling akeh 64 KB

core-send-read-file = Ora bisa maca berkas: { $error }

core-send-upload-failed = Unggahan gagal:

core-send-upload-failed-error = Unggahan gagal: { $error }

core-send-no-relay-accepted-message = Ora ana relay sing nampa pesen.

core-send-failed-send-dm-after = Gagal ngirim DM sawise { $max } upaya (ora ana relay sing nampa gift-wrap)

core-send-invalid-npub = npub ora valid: { $error }

core-i2p-service-port-i2p-sam = Layanan ing port { $port } dudu bridge SAM I2P.

core-i2p-sam-port = SAM { $version } ing port { $port }

core-i2p-not-answering = Ora mangsuli

core-i2p-building = Mbangun… { $seconds } d

core-i2p-off-i2p-only = Mati (Mung I2P)

core-i2p-no-outproxy-answering = Ora ana outproxy sing mangsuli

core-i2p-through = Liwat { $name }

core-i2p-not-used-yet = Durung dienggo

core-i2p-reach-i2p-router-127 = Ora bisa nggayuh router I2P-mu ing 127.0.0.1:{ $port }.

core-i2p-router-open-session = Routermu ora bisa mbukak sesi: { $error }

core-i2p-lost-i2p-session-reconnecting = Sesi I2P ilang. Nyambung maneh.

core-i2p-refused-port = Port { $port } ditolak ({ $code })

core-i2p-busy = Sibuk ({ $code })

core-i2p-router-closed-session = Router nutup sesi

core-i2p-router-closed-connection = Router nutup sambungan

core-i2p-no-router-answered-port = Ora ana router sing mangsuli ing port { $port }

core-i2p-found-router-sam = Nemokake router. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Ora ana router sing mangsuli ing port iki.

core-i2p-port-sam-bridge = Port iki dudu bridge SAM.

core-i2p-router-asks-sam-username = Routermu njaluk jeneng pangguna lan tembung sandhi SAM.

core-i2p-router-turned-down-sam = Routermu nolak jeneng pangguna utawa tembung sandhi SAM.

core-i2p-router-sam-too-old = SAM routermu kadaluwarsa banget. Vector butuh 3.2 utawa sing luwih anyar.

core-i2p-router-speaks-sam-vector = Routermu nganggo SAM { $version }. Vector butuh 3.2 utawa sing luwih anyar.

core-i2p-looking = Goleki…

core-i2p-tunnels = Tunnel

core-i2p-ready = Siyap

core-i2p-waiting = Nunggu…

core-image-svg-images-supported-use = Gambar SVG ora didhukung; gunakake PNG, JPEG, GIF utawa WebP

core-image-not-image-vector-read = Dudu gambar sing bisa diwaca Vector (PNG, JPEG, GIF utawa WebP)

core-image-read-strip-metadata = { $format } iki ora bisa diwaca kanggo nyopot metadata

core-image-x-too-many-pixels = Gambar iki { $width }x{ $height }: kakehan piksel kanggo dienkode maneh

core-image-brought-under-kb = Gambar iki ora bisa dicilikake nganti kurang saka { $size } KB

core-image-gif-declares-x-canvas = GIF iki nyatakake kanvas { $width }x{ $height }; paling akeh 4096x4096

core-inbox-i2p-only-their-inbox = Mung I2P urip, mula relay kotak mlebune mati.

core-inbox-their-inbox-relays-only = Relay kotak mlebune mung bisa digayuh liwat { $network }.

core-inbox-none-their-inbox-relays = Ora ana relay kotak mlebune sing bisa digayuh ing jaringan iki.

core-inbox-i2p-only-vector-find = Mung I2P urip, mula Vector ora bisa nemokake relay kotak mlebune.

core-inbox-vector-find-their-inbox = Vector ora bisa nemokake relay kotak mlebune ing jaringan iki.

core-app-dms-no-per-message = DM ora duwe kadaluwarsa saben pesen

core-app-only-own-author-withdraw = Mung penulise dhewe sing bisa mbatalake reaksi

core-app-empty-image-file = Berkas gambar kosong

core-app-no-blossom-servers-configured = Ora ana server Blossom sing disetel

core-app-not-vector-invite-link = Dudu link undhangan Vector

core-app-community-been-dissolved-invite = Komunitas iki wis dibubarake — undhangane dicopot

core-app-npub-hex-pubkey = { $bot } dudu npub utawa pubkey hex

core-app-empty-file = Berkas kosong

core-app-community-been-dissolved = Komunitas iki wis dibubarake

core-app-reacted-message-not-found = Pesen sing direaksi ora ditemokake

core-app-message-not-found-already = Pesen ora ditemokake (wis dibusak?)

core-app-no-such-channel-community = Ora ana kanal kuwi ing komunitas iki

core-app-private-channel-no-key = Kanal pribadi iki durung duwe kunci (ngenteni pangiriman rekey)

core-app-moderation-tools-require-concord = Piranti moderasi butuh komunitas Concord v2

core-app-policies-require-concord-v2 = Kabijakan butuh komunitas Concord v2

core-app-policy-exceeds-maximum-document = Kabijakan ngluwihi ukuran dokumen maksimum

core-app-none-relays-answered = Ora ana relaymu sing mangsuli

core-app-founding-requires-concord-v2 = Ndegake maneh butuh komunitas Concord v2

core-app-kicking-requires-concord-v2 = Nendhang butuh komunitas Concord v2

core-app-pins-only-available-concord = Pin mung kasedhiya ing komunitas Concord v2

core-app-message-not-pinned = Pesen kuwi ora dipin

core-app-pin-carries-no-attachment = Pin iki ora nggawa lampiran

core-app-roles-need-concord-v2 = Peran butuh komunitas Concord v2

core-app-new-roles-channel-access = Ing peran anyar, akses kanal disetel ing kanale

core-app-needs-concord-v2-community = Iki butuh komunitas Concord v2

core-app-rescuing-requires-concord-v2 = Nylametake butuh komunitas Concord v2

core-app-community-image-url-refused = URL gambar komunitas ditolak: { $error }

core-app-community-image-too-large = Gambar komunitas gedhe banget

core-app-community-image-failed-integrity = Gambar komunitas gagal pamriksan integritas

core-app-relay-address = { $relay } dudu alamat relay

core-app-voice-relay-https-address = { $relay }: relay swara iku alamat https://

core-app-most-voice-relays = Paling akeh { $max } relay swara

core-app-join-leave-messages-go = Pesen gabung lan metu menyang kanal obrolan

core-app-new-members-start-public = Anggota anyar miwiti ing kanal teks utawa forum umum

core-app-send-uncompressed-share = { $error }; kirim tanpa dikompres kanggo dibagekake apa anane

core-app-invalid-nsec = nsec ora valid: { $error }

core-media-file-changed-while-being = Berkas owah nalika dipindhah mlebu

core-media-keep-file = Ora bisa nyimpen berkas: { $error }

core-net-only-http-urls-allowed = Mung URL HTTP(S) sing diidini

core-net-private-internal-ip-addresses = Alamat IP pribadi/internal ora diidini

core-net-local-hostnames-not-allowed = Jeneng host lokal ora diidini

core-net-vector-open-local-proxy = Vector ora bisa mbukak proxy lokale.

core-net-network-changed = Jaringan owah.

core-embed-not-post-article-video = Dudu referensi kiriman, artikel utawa video

core-embed-not-found-any-relay = Ora ditemokake ing relay apa wae

core-embed-repost-say-what-reposted = Repost iki ora nyebutake apa sing diposting maneh

core-embed-reposted-post-wasn-found = Kiriman sing diposting maneh ora ditemokake

core-embed-unsupported-nostr-event-kind = Event Nostr ora didhukung (jinis { $kind })

core-notify-sent-message = Ngirim pesen

core-notify-sent-you-a-message = Ngirimi kowe pesen

core-notify-new-message = Pesen anyar

core-notify-received-message = Kowe nampa pesen

core-pins-pin-up-chats-unpin = Kowe bisa min nganti { $max } obrolan — copot pin siji dhisik

core-pins-chat-not-pinned = Obrolan kuwi ora dipin

core-profile-relays-one-vector-read = Profilmu ing relay dudu sing bisa diwaca Vector, mula dibiarake apa anane

core-profile-find-profile-relays = Ora bisa nemokake profilmu ing relaymu

core-profile-read-profile-from-relays = Ora bisa maca profilmu saka relaymu

core-rail-arranged-newer-version-vector = Rel iki diatur versi Vector sing luwih anyar

core-rail-holds-most-folders = Rel nyekel paling akeh { $max } folder

core-rail-no-such-folder = Ora ana folder kuwi

core-rail-no-such-row = Ora ana baris kuwi

core-rail-no-such-community = Ora ana komunitas kuwi

core-download-file-exceeds-maximum-download = Berkas ngluwihi ukuran undhuhan maksimum

core-download-cancelled = Undhuhan dibatalake

core-download-failed-prepare-download = Gagal nyiapake undhuhan

core-download-failed-save-download = Gagal nyimpen undhuhan

core-expiry-message-already-expired = Pesen kuwi wis kadaluwarsa

core-signer-network-changed-try-again = Jaringan owah. Coba maneh.

core-signer-connected-yet = Signermu durung nyambung.

core-signer-invalid-bunker-url = URL bunker ora valid: { $error }

core-start-pinned = Iku ora bisa dipin

core-start-pins-were-arranged-newer = Pinmu diatur Vector sing luwih anyar; anyari kanggo ngowahi

core-start-holds-up-pins = Wiwitan nyekel nganti { $max } pin

core-sync-archive-full-chats = Arsip kebak ({ $max } obrolan)

core-sync-still-syncing-settings-try = Isih nyinkronake setelanmu, coba maneh sedhela maneh

core-sync-list-full-would-no = Dhaptar iki kebak: ora bakal cukup ing siji event maneh

core-tor-exit-timed-out-reaching = Exit Tor kentekan wektu nggayuh server iki.

core-tor-timed-out-building-path = Tor kentekan wektu mbangun dalan. Coba maneh.

core-tor-server-refused-connection-from = Server iki nolak sambungan saka Tor.

core-tor-no-tor-exit-allows = Ora ana exit Tor sing ngidini port iki.

core-tor-exit-find-server = Exit Tor ora bisa nemokake server iki.

core-tor-exit-reach-server = Exit Tor ora bisa nggayuh server iki.

core-tor-server-closed-connection = Server iki nutup sambungan.

core-tor-relays-busy-try-again = Relay Tor lagi sibuk. Coba maneh.

core-tor-onion-service-found = Layanan onion iki ora ditemokake.

core-tor-onion-service-online-right = Layanan onion iki ora online saiki.

core-tor-reach-onion-service = Ora bisa nggayuh layanan onion iki.

core-tor-onion-service-answered-incorrectly = Layanan onion iki mangsuli kanthi salah.

core-tor-onion-service-needs-key = Layanan onion iki butuh kunci sing ora diduweni Vector.

core-tor-onion-address-valid = Alamat onion kuwi ora valid.

core-tor-reach-server = Tor ora bisa nggayuh server iki.

core-tor-needs-data-directories = Tor butuh direktori datane.

core-tor-timed-out-after = Tor kentekan wektu sawise { $seconds } d.

core-tor-closed-connection = Tor nutup sambungan.

core-tor-program-port-tor = Program ing port iki dudu Tor.

core-tor-refused-vector-connection = Tor nolak sambungan Vector.

core-tor-answered-incorrectly = Tor mangsuli kanthi salah.

core-tor-exit-policy-refused-connection = Kabijakan exit Tor nolak sambungan iki.

core-tor-exit-reach-server-network = Exit Tor ora bisa nggayuh jaringan server iki.

core-tor-onion-service-descriptor-invalid = Deskriptor layanan onion iki ora valid.

core-tor-waiting-tor-port-open = Nunggu Tor ing port { $port }. Bukak Tor Browser utawa wiwiti tor.

core-tor-waiting-tor-open-tor = Nunggu Tor. Bukak Tor Browser utawa wiwiti tor.

core-tor-vector-built-without-tor = Vector digawe tanpa fitur `tor`.

core-tor-install-via-brew-install = Instal liwat `brew install obfs4proxy`.

core-tor-install-via-apt-install = Instal liwat `apt install obfs4proxy` (utawa pangurus paket distromu).

core-tor-download-obfs4proxy-exe-from = Undhuh `obfs4proxy.exe` saka torproject.org lan tambahna menyang PATH.

core-tor-obfs4-supported-android-yet = Obfs4 durung didhukung ing Android.

core-tor-install-obfs4proxy-platform-add = Instal `obfs4proxy` kanggo platformmu lan tambahna menyang PATH.

core-tor-obfs4-bridges-configured-but = Bridge Obfs4 wis disetel nanging `obfs4proxy` (utawa `lyrebird`) ora ditemokake. { $hint }

core-tor-not-running = Tor ora mlaku

core-transfer-code-look-right-number = Kode kuwi katone ora bener. Iku siji nomer lan telung tembung, kaya 7-orbit-lemon-stage.

core-transfer-one-code-words-check = "{ $word }" dudu salah siji tembung kode. Priksa ejaane.

core-transfer-account-no-key-device = Akun iki ora duwe kunci ing piranti iki kanggo dipindhah

core-transfer-newer-transfer-replaced-one = Transfer sing luwih anyar ngganti iki

core-transfer-no-transfer-running = Ora ana transfer sing mlaku

core-transfer-codes-match-check-code = Kode ora cocog. Priksa kode lan coba maneh.

core-transfer-another-device-tried-use = Piranti liya nyoba nganggo kode iki, mula transfer mandheg. Wiwiti maneh nganggo kode anyar.

core-transfer-both-devices-signed-new = Loro piranti wis mlebu. Ing piranti anyar, pilih Mlebu nganggo piranti liya ing layar mlebu.

core-transfer-neither-device-signed-signed = Ora ana piranti sing mlebu. Ing piranti sing wis mlebu, bukak Setelan lan pilih Mlebu ing piranti liya.

core-transfer-other-device-running-different = Piranti liyane nganggo versi Vector sing beda. Anyari loro-lorone lan coba maneh.

core-transfer-declined-other-device = Transfer ditolak ing piranti liyamu.

core-transfer-account-arrive-intact-nothing = Akun ora teka kanthi utuh, mula ora ana sing disimpen. Coba maneh.

core-transfer-number-entered-wrong-too = Nomer salah dilebokake kakehan. Wiwiti maneh.

core-transfer-something-went-wrong-between = Ana sing salah ing antarane piranti. Coba maneh.

core-transfer-both-devices-same-side = Loro piranti ana ing sisih transfer sing padha. Siji kudu wis mlebu lan siji liyane anyar.

core-transfer-the-number-was-entered-wrong-too = Nomer salah dilebokake kakehan ing piranti liyamu. Wiwiti maneh.

core-transfer-other-device-stopped-waiting = Piranti liyamu mandheg nunggu. Wiwiti maneh.

core-transfer-cancelled-other-device = Transfer dibatalake ing piranti liyamu.

core-transfer-lost-connection-relays-check = Sambungan menyang relay ilang. Priksa sambunganmu lan jam piranti wis bener.

core-transfer-nothing-happened-while-transfer = Suwe ora ana kedadean, mula transfer mandheg. Wiwiti maneh yen wis siyap.

core-transfer-code-expired-start-again = Kode kadaluwarsa. Wiwiti maneh kanggo sing anyar.

core-transfer-reach-relays-check-connection = Ora bisa nggayuh relay. Priksa sambunganmu lan coba maneh.

core-network-valid-server-address = Iku dudu alamat server sing valid.

core-network-enter-b32-i2p-address = Lebokna alamat .b32.i2p.

core-network-enter-onion-address = Lebokna alamat .onion.

core-network-addresses-supported-yet = Alamat { $kind } durung didhukung.

core-network-already-running = Jaringan wis mlaku.

core-network-add-up-8-outproxies = Kowe bisa nambah nganti 8 outproxy.

core-network-enter-name-up-32 = Lebokna jeneng nganti 32 aksara.

core-network-enter-b32-i2p-i2p = Lebokna alamat .b32.i2p utawa .i2p.

core-network-outproxy-already-list = Outproxy iki wis ana ing dhaptar.

core-network-keep-one-outproxy-turn = Urupake siji outproxy, utawa urupake Mung I2P.

core-network-save-applies-until-vector = Ora bisa nyimpen iki. Ditrapake nganti Vector diwiwiti maneh.


core-network-vector-still-connecting = Vector isih nyambung.

core-network-still-connecting = { $network } isih nyambung.

core-network-cant-reach-tor = Ora bisa nggayuh Tor ing 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Jeneng I2P iki ora ana ing buku alamat routermu. Gunakake alamat .b32.i2p-e.

core-network-i2p-address-online-right = Alamat I2P iki ora online saiki.

core-network-outproxy-reach-server = Outproxy { $name } ora bisa nggayuh server iki.

core-network-no-outproxy-here-allows = Ora ana outproxy ing kene sing ngidini port { $port }.

core-network-timed-out = Kentekan wektu.

core-network-use-wss-ws-i2p = Gunakake wss://, utawa ws:// kanggo alamat .i2p utawa .onion.

core-network-relay-url-must-include = URL relay kudu ana host-e

core-network-server-only-reachable-over = Server iki mung bisa digayuh liwat { $network }.

core-network-vector-reach-addresses-yet = Vector durung bisa nggayuh alamat { $network }.

core-network-i2p-only-server-off = Mung I2P urip, mula server iki mati.

core-network-i2p-reach-bare-ip = I2P ora bisa nggayuh alamat IP polos.

core-network-local-addresses-reachable-over = Alamat lokal ora bisa digayuh liwat I2P.

core-network-blocked = Diblokir: { $detail }

core-network-inside = Ing njero { $network }

core-network-through-onion-address = Liwat alamat onion-e
core-network-through-i2p-address = Liwat alamat I2P-e

core-network-through-tor = Liwat Tor

core-network-through-outproxy = Liwat outproxy { $name }

core-network-through-an-outproxy = Liwat outproxy

core-network-build-include = Build iki ora kalebu { $network }.

core-network-look-up-i2p-only = Ora bisa digoleki ing mode Mung I2P.

core-network-relay-no-onion-address = Relay iki ora nyathet alamat onion.
core-network-relay-no-i2p-address = Relay iki ora nyathet alamat I2P.

core-network-relay-onion-address = Relay iki nyathet alamat onion.
core-network-relay-i2p-address = Relay iki nyathet alamat I2P.

core-network-checked-serves = Wis dipriksa. Nyedhiyakake { $host }.

core-network-address-serve-vector-use = Alamat iki ora nyedhiyakake { $host }. Vector ora bakal nganggo.

core-network-connect-check-address = Nyambunga menyang { $network } kanggo mriksa alamat iki.

core-network-server-no-onion-address = Server iki durung duwe alamat onion.
core-network-server-no-i2p-address = Server iki durung duwe alamat I2P.

core-network-cancelled = Dibatalake.

core-wallpaper-image-too-large-mb = Gambar gedhe banget ({ $size } MB). Wallpaper paling akeh { $max } MB.

core-wallpaper-wallpapers-must-image-files = Wallpaper kudu berkas gambar.

core-wallpaper-svg-too-complex-use = SVG kuwi kakehan rumit kanggo dienggo minangka wallpaper.

core-wallpaper-no-wallpaper-preview-publish = Ora ana pratinjau wallpaper kanggo diterbitake. Pilih gambar dhisik.

core-wallpaper-upload-failed = Unggahan wallpaper gagal: { $error }

core-wallpaper-send-wallpaper-check-relays = Ora bisa ngirim wallpaper. Priksa relay sing kok bagi karo kontakmu bisa digayuh, banjur coba maneh. ({ $error })

core-wallpaper-download-failed = Undhuhan wallpaper gagal: { $error }

core-wallpaper-remove-wallpaper-check-relays = Ora bisa mbusak wallpaper. Priksa relay sing kok bagi karo kontakmu bisa digayuh, banjur coba maneh. ({ $error })

core-permission-read-clipboard = Maca Clipboard

core-permission-write-clipboard = Nulis Clipboard

core-permission-autoplay-media = Muter Media Otomatis

core-permission-screen-capture = Tangkep Layar

core-permission-midi-devices = Piranti MIDI

core-permission-keep-screen = Jaga Layar Urip

core-permission-speaker-selection = Pilihan Speaker

core-permission-light-sensor = Sensor Cahya

core-permission-access-microphone-voice-chat = Ngakses mikrofonmu kanggo obrolan swara utawa rekaman

core-permission-access-camera-video-calls = Ngakses kameramu kanggo telpon video utawa foto

core-permission-access-device-location = Ngakses lokasi pirantimu

core-permission-read-text-from-clipboard = Maca teks saka clipboardmu

core-permission-copy-text-clipboard = Nyalin teks menyang clipboardmu

core-permission-enter-fullscreen-mode = Mlebu mode layar penuh

core-permission-automatically-play-audio-video = Muter audio lan video kanthi otomatis

core-permission-capture-screen-window = Nangkep layar utawa jendhelamu

core-permission-connect-midi-instruments-controllers = Nyambung menyang instrumen lan controller MIDI

core-permission-play-video-floating-window = Muter video ing jendhela ngambang

core-permission-prevent-screen-from-sleeping = Nyegah layarmu turu

core-permission-choose-which-speaker-use = Milih speaker sing dienggo kanggo audio

core-permission-detect-device-acceleration-movement = Ndeteksi percepatan lan obahe piranti

core-permission-detect-device-rotation-orientation = Ndeteksi puteran lan orientasi piranti

core-permission-access-compass-magnetic-field = Ngakses data kompas lan medan magnet

core-permission-detect-ambient-light-levels = Ndeteksi tingkat cahya sekitar

core-permission-connect-bluetooth-devices = Nyambung menyang piranti Bluetooth

core-permission-camera = Kamera

core-permission-location = Lokasi

core-permission-fullscreen = Layar Penuh

core-permission-accelerometer = Akselerometer

core-permission-gyroscope = Giroskop

core-permission-magnetometer = Magnetometer

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Daftar njaga ID Aplikasine

core-miniapp-only-publisher-edit-listing = Mung penerbite sing bisa nyunting daftar iki

core-miniapp-realtime-unavailable = Realtime ora kasedhiya: { $error }

core-miniapp-not-community-channel = Dudu kanal Komunitas

core-miniapp-invalid-mini-app = Mini app ora valid: { $error }

core-miniapp-invalid-manifest-too-large = Manifes ora valid: gedhe banget

core-miniapp-invalid-manifest = Manifes ora valid: { $error }

core-search-prepare-failed = Gagal nyiapake query panelusuran: { $error }

core-search-query-failed = Gagal mlakokake query panelusuran: { $error }
core-signer-not-answering = Signer-mu ora mangsuli. Priksa apa wis dibukak lan online.
core-signer-undecided = Signer-mu ora oleh jawaban ing wektune. Setujui panyuwunan ing kana, banjur coba maneh.
core-signer-relays-unreachable = Ora bisa tekan relay signer-mu siji-sijia. Priksa sambunganmu.
core-signer-declined = Signer-mu nolak iki.
core-signer-dismissed = Signer-mu ditutup sadurunge menehi jawaban.
core-signer-needs-foreground = Signer-mu butuh persetujuanmu. Bukak Vector lan coba maneh.
core-signer-missing = Aplikasi signer-mu wis ora dipasang. Pasang maneh, banjur coba maneh.
