### tl: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Overview
community-settings-page-relays = Mga Relay
community-settings-page-roles = Mga Role
community-settings-page-bans = Mga Ban
community-settings-page-audit = Audit Log

## Sections

community-settings-section-identity = Icon at Pangalan
    .keys = icon avatar logo larawan litrato imahe pangalan title palitan pangalan name picture image rename
community-settings-section-banner = Banner
    .keys = banner cover header sining background larawan imahe picture image
community-settings-section-description = Paglalarawan
    .keys = paglalarawan tungkol bio buod description about summary
community-settings-section-system-messages = Mga System Message
    .keys = system message sumali umalis welcome pagsali pag-alis channel system messages join leave joined left
community-settings-section-landing-channel = Landing Channel
    .keys = landing channel una simula bagong miyembro patakaran rules welcome verify captcha onboarding first start new members
community-settings-section-relay-list = Mga Hosting Relay
    .keys = relay server hosting network nostr relays servers
community-settings-section-voice-relays = Mga Voice Relay
    .keys = voice relay iroh tawag audio boses calls
community-settings-section-ban-list = Mga Na-ban na Miyembro
    .keys = ban na-ban alisin ang ban naka-block inalis listahan bans banned unban blocked removed
community-settings-section-audit-list = Audit Log
    .keys = audit log kasaysayan pagbabago aksyon sino kailan tala history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = Hindi iyan address ng relay.
community-settings-relay-scheme = Gamitin ang wss://, o ws:// para sa .onion o .i2p na address.
community-settings-relay-listed = Nasa listahan na ang relay na iyon.
community-settings-voice-relay-scheme = Ang voice relay ay isang https:// na address.
community-settings-voice-relays-max = { $count ->
    [one] Hanggang { $count } voice relay lang.
   *[other] Hanggang { $count } voice relay lang.
}

## Overview

community-settings-new = Bago
community-settings-add-banner = Magdagdag ng banner
community-settings-no-banner = Walang banner
community-settings-change-icon = Palitan ang icon
community-settings-change-banner = Palitan ang banner
community-settings-remove = Alisin
community-settings-remove-banner = Alisin ang Banner
community-settings-name = Pangalan ng Komunidad
community-settings-icon-hint = Lumalabas ang icon sa rail at katabi ng bawat imbitasyon. Pinakamaganda ang mga parisukat na larawan.
community-settings-description-hint = Tungkol saan ang komunidad na ito
community-settings-system-messages = Mga mensahe ng pagsali at pag-alis
community-settings-system-messages-hint = Sa pribadong channel, ang mga miyembrong nakakabasa lang nito ang makakakita sa mga ito.
community-settings-landing = Kung saan nagsisimula ang mga bagong miyembro
community-settings-landing-hint = Ito ang unang bubukas pagkatapos sumali, hanggang pumili sila ng ibang channel.
community-settings-landing-first = Unang channel na mababasa nila
community-settings-system-messages-off = Naka-off

## Relays

community-settings-auth-tip = Ano ang ibig sabihin ng AUTH
community-settings-add = Idagdag
community-settings-no-relays = Walang naitalang relay para sa komunidad na ito.
community-settings-iroh-relays = Gumagamit ng mga pampublikong relay ng iroh, pinapatakbo ng n0.
community-settings-learn-more = Alamin pa
community-settings-relays-lede = Ang bawat mensahe, channel at listahan ng miyembro sa komunidad na ito ay nasa mga relay na ito, end-to-end encrypted.
community-settings-relays-hint = Sinusuri ang bagong relay at binibigyan ng buong kasaysayan ng komunidad bago lumipat ang sinuman, at sinasabi ng mga lumang relay sa mga miyembro kung saan lumipat ang lahat.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Kumokonekta ang mga voice channel sa pamamagitan ng mga relay na ito, end-to-end encrypted. Nakikita ng bawat relay kung saan kumokonekta ang mga tumatawag.

## Bans

community-settings-no-matches = Walang tugma.
community-settings-no-bans = Walang na-ban sa komunidad na ito.
community-settings-select-all = Piliin lahat ({ $count })
community-settings-deselect-all = Alisin ang lahat sa pagpili ({ $count })
community-settings-select-matches = Piliin ang mga tugma ({ $count })
community-settings-deselect-matches = Alisin sa pagpili ang mga tugma ({ $count })
community-settings-bans-lede = Ang na-ban na miyembro ay hindi makakapagsalita saanman sa komunidad na ito at hindi na makakasali ulit hangga't hindi inaalis ang ban.
community-settings-bans-count = { $count } sa { $max }
community-settings-unban-all = Alisin ang Lahat ng Ban
community-settings-unban = Alisin ang ban ng { $count }
community-settings-unbanning = Inaalis ang ban ng { $count }...
community-settings-selected = { $count ->
    [one] { $count } miyembro ang napili
   *[other] { $count } miyembro ang napili
}
community-settings-clear = I-clear

## Audit Log

community-settings-audit-reading = Binabasa ang kasaysayan ng komunidad na ito…
community-settings-audit-empty = Wala pang nangyayari rito.
community-settings-show-more = Magpakita pa
community-settings-audit-compacted = Hindi na mababasa ang ilang kasaysayan mula bago ang key rotation na hindi naabutan ng device na ito.
community-settings-sync-report = Sync Report
community-settings-refresh = I-refresh
community-settings-audit-lede = Bawat pagbabago sa komunidad na ito, nilagdaan ng gumawa nito.

## The save bar

community-settings-saving-progress = Sine-save { $percent }%
community-settings-saving = Sine-save...
community-settings-save-before-closing = I-save o i-reset ang mga pagbabago mo bago isara
community-settings-unsaved = May mga hindi pa na-save na pagbabago
community-settings-reset = I-reset
community-settings-save = I-save ang mga Pagbabago

community-settings-unnamed = Komunidad

## Sync Report

community-settings-report-reading = Binabasa ang control plane…
community-settings-report-flagged = Dapat silipin
community-settings-report-full = Buong report
community-settings-report-lede = Kung paano binabasa ng device na ito ang komunidad. Mga bersyon at maiikling ID lang, ligtas ibahagi.
community-settings-report-close = Isara
community-settings-report-copy = Kopyahin ang Report

## Leaving or deleting a community

community-settings-not-deleted = Hindi Nabura
community-settings-not-deleted-text = Hindi tumugma ang pangalan, kaya walang nabago.
community-settings-delete-failed = Hindi Nabura
community-settings-leave-failed = Hindi Nakaalis

## Relays

community-settings-auth-title = Gumagamit ng AUTH ang relay na ito
community-settings-auth-text = Hinihiling ng mga AUTH relay sa bawat app na mag-sign in gamit ang Nostr key nito. Nagsa-sign in ang Vector bilang ikaw, kaya maiuugnay ng relay ang npub mo sa komunidad na ito tuwing kumokonekta ka. Kung walang AUTH, nakikita lang ng relay ang komunidad na ito sa pamamagitan ng mga anonymous na key ng Concord.

    Para sa mas mabilis na koneksyon at mas mataas na privacy, gumamit ng mga relay na walang AUTH.
community-settings-relays-max = Hanggang { $max } relay lang.
community-settings-relays-checking = Sinusuri ang mga bagong relay
community-settings-relay-refused = Hindi kayang i-host ng relay na ito ang komunidad
community-settings-relay-cant-hold = Hindi kayang hawakan ng { $relay } ang komunidad na ito.
community-settings-move-title = Bago lumipat ang komunidad na ito
community-settings-move-text = { $cautions }<br><br>Ituloy pa rin ang paglipat?
community-settings-move-anyway = Ituloy ang Paglipat
community-settings-moving = Lumilipat sa mga bagong relay
community-settings-moved = Susunod ang lahat sa komunidad sa mga bago nitong relay
community-settings-moved-gaps = Nailipat, may ilang kulang
community-settings-unban-failed = Hindi naalis ang ban
community-settings-report-copied = Nakopya ang Sync Report
community-settings-report-unread = Hindi mabasa ang report.
community-settings-audit-unread = Hindi mabasa ang audit log.

## What could go wrong moving to these relays

community-settings-caution-throttled = Binagalan ng { $relays } ang maikling dami ng mga test event. Ang komunidad sa relay na may rate limit ay maaaring mawalan ng mga post at mawala sa sync kapag abala.
community-settings-caution-tor = { $count ->
    [one] Maaabot lang ang { $relays } sa Tor. Hindi ito maaabot ng mga miyembrong gumagamit ng Vector sa Standard o I2P.
   *[other] Maaabot lang ang { $relays } sa Tor. Hindi ito maaabot ng mga miyembrong gumagamit ng Vector sa Standard o I2P.
}
community-settings-caution-tor-last = { $count ->
    [one] Maaabot lang ang { $relays } sa Tor. Hindi ito maaabot ng mga miyembrong gumagamit ng Vector sa Standard o I2P, at dahil wala nang ibang relay, mawawala sa kanila ang komunidad na ito.
   *[other] Maaabot lang ang { $relays } sa Tor. Hindi ito maaabot ng mga miyembrong gumagamit ng Vector sa Standard o I2P, at dahil wala nang ibang relay, mawawala sa kanila ang komunidad na ito.
}
community-settings-caution-i2p = { $count ->
    [one] Maaabot lang ang { $relays } sa I2P. Hindi ito maaabot ng mga miyembrong gumagamit ng Vector sa Standard o Tor.
   *[other] Maaabot lang ang { $relays } sa I2P. Hindi ito maaabot ng mga miyembrong gumagamit ng Vector sa Standard o Tor.
}
community-settings-caution-i2p-last = { $count ->
    [one] Maaabot lang ang { $relays } sa I2P. Hindi ito maaabot ng mga miyembrong gumagamit ng Vector sa Standard o Tor, at dahil wala nang ibang relay, mawawala sa kanila ang komunidad na ito.
   *[other] Maaabot lang ang { $relays } sa I2P. Hindi ito maaabot ng mga miyembrong gumagamit ng Vector sa Standard o Tor, at dahil wala nang ibang relay, mawawala sa kanila ang komunidad na ito.
}

## Changing a community's icon or banner

community-art-upload-stopped = Huminto ang upload
community-art-icon-failed = Hindi Ma-update ang Icon
community-art-pick-icon = Pumili ng Icon ng Komunidad
community-art-pick-image = Pumili ng Larawan
community-art-unreadable = Hindi mabasa ang larawang iyon
