### tl: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = Lagyan ng label ang link na ito
invite-label-text = Opsyonal. Sa label, makikita mo kung aling link ang ginamit ng mga tao sa pagsali (hal. "Reddit", "Twitter"). Iwanang blangko para laktawan.
invite-label-create = Gumawa ng link
invite-label-placeholder = Label (opsyonal)

## Progress

invite-creating = Gumagawa ng link...
invite-revoking = Nire-revoke…
invite-privatizing = Ginagawang pribado ang komunidad
invite-privatized = Pribado na ang komunidad
invite-privatize-failed = Hindi magawang pribado

## Making a community public or private through its links

invite-public-title = Gawing publiko ang komunidad?
invite-public-text = Ang paggawa ng invite link ay gagawing <b>publiko</b> ang komunidad na ito: sinumang may link ay maaaring sumali. Maaari mo itong gawing pribado ulit sa susunod sa pamamagitan ng pag-revoke sa lahat ng link.
invite-public-confirm = Gawing publiko
invite-private-title = Gawing pribado ang komunidad?
invite-private-text = Ang pag-revoke sa huling invite link ay gagawing <b>pribado</b> ulit ang komunidad na ito. Maaari itong tumagal ng ilang segundo.
invite-private-confirm = Gawing pribado

## Inviting people directly

invite-sending = { $count ->
    [one] Iniimbitahan ang { $count } tao…
   *[other] Iniimbitahan ang { $count } tao…
}
invite-sent = { $count ->
    [one] Naimbitahan ang { $count } tao!
   *[other] Naimbitahan ang { $count } tao!
}
invite-partial = Naimbitahan ang { $ok }, { $failed } ang nabigo.

## A community link's visibility tag

invite-public = Publiko
invite-private = Pribado

## The invite screen

invite-public-tip = Sinumang may link ay maaaring sumali
invite-private-tip = Imbitasyon lang — walang pampublikong link
invite-view-others = { $count ->
    [one] Tingnan ang { $count } pang imbitasyon
   *[other] Tingnan ang { $count } pang imbitasyon
}
invite-member-links = { $count ->
    [one] May { $count } aktibong invite link si { $name }
   *[other] May { $count } aktibong invite link si { $name }
}
invite-none-yet = Wala pang aktibong link. Gumawa ng isa para magsimulang mag-imbita.
invite-none-own = Wala ka pang sarili mong link. Gumawa ng isa para magsimulang mag-imbita.
invite-links-title = Mga Invite Link
invite-links-text = Sinumang may link ay maaaring sumali. I-revoke ang lahat ng link para maging pribado ulit.
invite-link-unlabelled = Imbitasyon · { $tail }
invite-link-joins = { $count ->
    [one] { $count } miyembro ang sumali sa pamamagitan ng link na ito
   *[other] { $count } miyembro ang sumali sa pamamagitan ng link na ito
}
invite-copy-link = Kopyahin ang link
invite-revoke-link = I-revoke ang link
invite-creating-short = Gumagawa…
invite-create-link = Gumawa ng invite link
invite-title = Imbitahan sa { $name }
invite-lead = Magdala ng mga tao sa komunidad mo.
invite-direct-title = Mga Direktang Imbitasyon
invite-direct-text = Pumili ng mga contact na iimbitahan, o mag-paste ng npub para magdagdag ng bago.
invite-send = Imbitahan ang { $count }
invite-done = Tapos na
