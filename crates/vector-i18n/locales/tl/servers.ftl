### tl: machine-drafted, awaiting review by native speakers.

server-notice-offline = Hindi naabot ng Vector ang server na ito kamakailan. Ibang server muna ang gagamitin sa mga upload hanggang sumagot ito ulit.
server-notice-maxed = Naubos na ang isang allowance sa server na ito. Ibang server muna ang gagamitin sa mga upload hanggang lumuwag ito.
server-notice-no-access = Hindi tatanggap ng upload ang server na ito mula sa account mo.
server-notice-disabled = Naka-disable — hindi dito dinadaan ang mga upload.
server-remove = Alisin
server-add-failed = Hindi maidagdag ang server
server-disable = I-disable
server-enable = I-enable
server-latency = Latency
server-upload = Upload
server-best = Pinakamahusay
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } upload
   *[other] { $count } upload
}
server-speed-of-last = { $count ->
    [one] Bilis ng huli mong upload
   *[other] Bilis ng huli mong { $count } upload
}
server-meter-of = sa { $size }
server-accepts-up-to = Tumatanggap ng mga file hanggang { $size }.
server-no-access = Walang access
server-member = Miyembro
server-your-plan = Plano mo
server-per-file = kada file
server-storage = Storage
server-files = { $count ->
    [one] { $count } file
   *[other] { $count } file
}
server-today = Ngayon
server-resets = nagre-reset 00:00 UTC
server-caps-title = Ang natutunan namin
server-caps-blurb = Hindi sinasabi ng server na ito kung ano ang tinatanggap nito, kaya natututo ang Vector habang nagpapadala ka: ang pinakamalaking file na tinanggap nito sa bawat uri, at ang mga uri na tinanggihan nito. Awtomatikong idinadaan ang mga upload sa pinakaangkop na server.
server-caps-loading = Naglo-load…
server-caps-error = Hindi ma-load ang capability data.
server-caps-none = Wala pang capability data. Natututunan ng Vector ang limitasyon ng bawat server sa uri at laki ng file habang nagpapadala ka ng mga file.
server-caps-accepts = Tumatanggap
server-caps-limited = May limitasyon sa laki
server-caps-rejects = Tumatanggi
server-cap-encrypted = Encrypted
    .tip = Nasubukan gamit ang encrypted na chat data
server-cap-public = Publiko
    .tip = Nasubukan gamit ang mga pampublikong upload (avatar, banner, atbp.)
server-cap-max = { $size } max
server-cap-rejects-from = tumatanggi sa ≥ { $size }

## Why a media server couldn't be added or changed

server-exists = Nandito na ang server
server-not-found = Hindi nahanap ang server
server-is-default = Hindi maidadagdag ang default na server bilang custom
