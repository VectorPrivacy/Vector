### cy: machine-drafted, awaiting review by native speakers.

moderation-title = Cymedroli

moderation-unnamed = Cymuned

moderation-epoch = Cyfnod allweddi { $epoch }

moderation-close = Cau

moderation-tab-members = Aelodau

moderation-tab-policies = Polisïau

moderation-search = Chwilio aelodau…

moderation-ago-unknown = anhysbys

moderation-ago-seconds = { $count }e

moderation-ago-minutes = { $count }m

moderation-ago-hours = { $count }a

moderation-ago-days = { $count }d

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }b

moderation-raid = { $count ->
    [zero] Cyrch: { $count } cyfrif amheus.
    [one] Cyrch: { $count } cyfrif amheus.
    [two] Cyrch: { $count } gyfrif amheus.
    [few] Cyrch: { $count } chyfrif amheus.
    [many] Cyrch: { $count } chyfrif amheus.
   *[other] Cyrch: { $count } cyfrif amheus.
}

moderation-raid-cohort = { $count } wedi postio “{ $sample }”.

moderation-raid-burst = { $count } wedi ymuno o fewn { $span } i’w gilydd.

moderation-raid-unticked = Does dim tic wrth eu henwau, felly nhw fydd yn cael eu tynnu.

moderation-publishing = Wrthi’n cyhoeddi. Gadewch hwn ar agor nes iddo orffen.

moderation-stat-members = Aelodau

moderation-stat-trusted = Dibynadwy

moderation-stat-staff = Tîm

moderation-stat-flagged = Amheus

moderation-filter-all = Pawb

moderation-filter-removing = Yn cael eu tynnu

moderation-filter-staying = Yn aros

moderation-kept-note = Mae pawb yn aros oni bai eich bod chi’n dewis fel arall. Tynnwch y tic wrth enw rhywun i ddod â’u mynediad i ben pan fydd yr allweddi’n cael eu hadnewyddu nesaf.

moderation-no-match = Does dim aelodau’n cyfateb.

moderation-protected = Wedi’i ddiogelu

moderation-badge-owner = Perchennog

moderation-badge-you = Chi

moderation-badge-staff = Tîm

moderation-badge-regular = Selog

moderation-badge-check = I’w wirio

moderation-meta-here = yma ers <b>{ $age }</b>

moderation-meta-age-unknown = hyd aelodaeth anhysbys

moderation-meta-messages = <b>{ $count }</b> neges

moderation-meta-distinct = <b>{ $count }</b> gwahanol

moderation-meta-via = drwy { $label }

moderation-staying = <b>{ $count }</b> yn aros

moderation-removing = <b>{ $count }</b> yn cael eu tynnu

moderation-banlist = gwaharddiadau { $count }/{ $max }

moderation-revoke = { $count ->
    [zero] Dirymu { $count } gwahoddiad
    [one] Dirymu { $count } gwahoddiad
    [two] Dirymu { $count } wahoddiad
    [few] Dirymu { $count } gwahoddiad
    [many] Dirymu { $count } gwahoddiad
   *[other] Dirymu { $count } gwahoddiad
}

moderation-no-invites = Dim dolenni gwahodd

moderation-remove-rotate = Tynnu { $count } ac adnewyddu allweddi

moderation-rotate = Adnewyddu’r allweddi

moderation-ban-rotate-count = Gwahardd { $count } ac adnewyddu allweddi

moderation-ban-rotate = Gwahardd ac adnewyddu allweddi

moderation-banlist-full = Mae lle i { $max } ar y rhestr waharddiadau, a dim ond { $room } sydd ar ôl. Adnewyddwch yr allweddi yn lle hynny: does dim terfyn ar hynny.

moderation-revoke-title = Dirymu pob dolen wahodd

moderation-revoke-text = { $count ->
    [zero] Dirymu pob un o’r dolenni gwahodd cyhoeddus ({ $count })? Fydd neb sydd ag un ohonyn nhw’n gallu ymuno mwyach. Fydd hyn ddim yn effeithio ar yr aelodau presennol.
    [one] Dirymu’r ddolen wahodd gyhoeddus? Fydd neb sydd â hi’n gallu ymuno mwyach. Fydd hyn ddim yn effeithio ar yr aelodau presennol.
    [two] Dirymu pob un o’r dolenni gwahodd cyhoeddus ({ $count })? Fydd neb sydd ag un ohonyn nhw’n gallu ymuno mwyach. Fydd hyn ddim yn effeithio ar yr aelodau presennol.
    [few] Dirymu pob un o’r dolenni gwahodd cyhoeddus ({ $count })? Fydd neb sydd ag un ohonyn nhw’n gallu ymuno mwyach. Fydd hyn ddim yn effeithio ar yr aelodau presennol.
    [many] Dirymu pob un o’r dolenni gwahodd cyhoeddus ({ $count })? Fydd neb sydd ag un ohonyn nhw’n gallu ymuno mwyach. Fydd hyn ddim yn effeithio ar yr aelodau presennol.
   *[other] Dirymu pob un o’r dolenni gwahodd cyhoeddus ({ $count })? Fydd neb sydd ag un ohonyn nhw’n gallu ymuno mwyach. Fydd hyn ddim yn effeithio ar yr aelodau presennol.
}

moderation-remove-title = Tynnu aelodau ac adnewyddu allweddi

moderation-remove-text = { $count ->
    [zero] Tynnu { $count } aelod o’r Gymuned, yna rhoi allweddi newydd i’r { $kept } sy’n aros yn unig? Byddan nhw’n diflannu o restr aelodau pawb ac yn colli mynediad, ond heb gael gwaharddiad.
    [one] Tynnu { $count } aelod o’r Gymuned, yna rhoi allweddi newydd i’r { $kept } sy’n aros yn unig? Bydd yr aelod yn diflannu o restr aelodau pawb ac yn colli mynediad, ond heb gael gwaharddiad.
    [two] Tynnu { $count } aelod o’r Gymuned, yna rhoi allweddi newydd i’r { $kept } sy’n aros yn unig? Byddan nhw’n diflannu o restr aelodau pawb ac yn colli mynediad, ond heb gael gwaharddiad.
    [few] Tynnu { $count } aelod o’r Gymuned, yna rhoi allweddi newydd i’r { $kept } sy’n aros yn unig? Byddan nhw’n diflannu o restr aelodau pawb ac yn colli mynediad, ond heb gael gwaharddiad.
    [many] Tynnu { $count } aelod o’r Gymuned, yna rhoi allweddi newydd i’r { $kept } sy’n aros yn unig? Byddan nhw’n diflannu o restr aelodau pawb ac yn colli mynediad, ond heb gael gwaharddiad.
   *[other] Tynnu { $count } aelod o’r Gymuned, yna rhoi allweddi newydd i’r { $kept } sy’n aros yn unig? Byddan nhw’n diflannu o restr aelodau pawb ac yn colli mynediad, ond heb gael gwaharddiad.
}

moderation-remove-slow = Mae hyn yn cyhoeddi cofnod ar wahân ar gyfer pob aelod, felly bydd { $count } yn cymryd tipyn o amser.

moderation-rotate-title = Adnewyddu’r allweddi

moderation-rotate-text = Rhoi allweddi newydd i bawb sydd yn y Gymuned ar hyn o bryd. Defnyddiwch hyn os yw dolen wahodd wedi mynd i’r dwylo anghywir ond bod yr aelodau i gyd yn rhai go iawn.

moderation-links-live = { $count ->
    [zero] Mae { $count } dolen wahodd yn dal yn fyw. Bydd unrhyw un sydd ag un ohonyn nhw’n gallu ailymuno’n syth ar ôl hyn. Dirymwch nhw yn gyntaf.
    [one] Mae 1 ddolen wahodd yn dal yn fyw. Bydd unrhyw un sydd â hi’n gallu ailymuno’n syth ar ôl hyn. Dirymwch hi yn gyntaf.
    [two] Mae { $count } ddolen wahodd yn dal yn fyw. Bydd unrhyw un sydd ag un ohonyn nhw’n gallu ailymuno’n syth ar ôl hyn. Dirymwch nhw yn gyntaf.
    [few] Mae { $count } dolen wahodd yn dal yn fyw. Bydd unrhyw un sydd ag un ohonyn nhw’n gallu ailymuno’n syth ar ôl hyn. Dirymwch nhw yn gyntaf.
    [many] Mae { $count } dolen wahodd yn dal yn fyw. Bydd unrhyw un sydd ag un ohonyn nhw’n gallu ailymuno’n syth ar ôl hyn. Dirymwch nhw yn gyntaf.
   *[other] Mae { $count } dolen wahodd yn dal yn fyw. Bydd unrhyw un sydd ag un ohonyn nhw’n gallu ailymuno’n syth ar ôl hyn. Dirymwch nhw yn gyntaf.
}

moderation-ban-title = Gwahardd ac adnewyddu allweddi

moderation-ban-text = { $count ->
    [zero] Gwahardd { $count } aelod ac adnewyddu’r allweddi? Byddan nhw’n mynd ar y rhestr waharddiadau, yn colli pob rôl, ac yn methu ailymuno nes i’r gwaharddiad gael ei godi.
    [one] Gwahardd { $count } aelod ac adnewyddu’r allweddi? Bydd yr aelod yn mynd ar y rhestr waharddiadau, yn colli pob rôl, ac yn methu ailymuno nes i’r gwaharddiad gael ei godi.
    [two] Gwahardd { $count } aelod ac adnewyddu’r allweddi? Byddan nhw’n mynd ar y rhestr waharddiadau, yn colli pob rôl, ac yn methu ailymuno nes i’r gwaharddiad gael ei godi.
    [few] Gwahardd { $count } aelod ac adnewyddu’r allweddi? Byddan nhw’n mynd ar y rhestr waharddiadau, yn colli pob rôl, ac yn methu ailymuno nes i’r gwaharddiad gael ei godi.
    [many] Gwahardd { $count } aelod ac adnewyddu’r allweddi? Byddan nhw’n mynd ar y rhestr waharddiadau, yn colli pob rôl, ac yn methu ailymuno nes i’r gwaharddiad gael ei godi.
   *[other] Gwahardd { $count } aelod ac adnewyddu’r allweddi? Byddan nhw’n mynd ar y rhestr waharddiadau, yn colli pob rôl, ac yn methu ailymuno nes i’r gwaharddiad gael ei godi.
}

moderation-revoking = Wrthi’n dirymu dolenni gwahodd…

moderation-revoked = { $count ->
    [zero] { $count } dolen wahodd wedi’u dirymu
    [one] { $count } ddolen wahodd wedi’i dirymu
    [two] { $count } ddolen wahodd wedi’u dirymu
    [few] { $count } dolen wahodd wedi’u dirymu
    [many] { $count } dolen wahodd wedi’u dirymu
   *[other] { $count } dolen wahodd wedi’u dirymu
}

moderation-revoked-some = Wedi dirymu { $count }, methu dirymu { $failed }

moderation-revoke-failed = Methu dirymu

moderation-banning = Wrthi’n gwahardd { $count }…

moderation-removing-progress = Wrthi’n tynnu { $done }/{ $total }

moderation-removing-percent = { $percent }%: gadewch hwn ar agor nes iddo orffen.

moderation-rotating = Wrthi’n adnewyddu’r allweddi…

moderation-banned = Wedi gwahardd { $count } ac adnewyddu’r allweddi.

moderation-removed = Wedi tynnu { $count } ac adnewyddu’r allweddi.

moderation-removed-refused = Wedi tynnu { $count } ac adnewyddu’r allweddi. { $refused } wedi gwrthod.

moderation-rotated = Mae’r allweddi wedi’u hadnewyddu.

moderation-ban-failed = Methu gwahardd

moderation-ban-unrotated = Wedi gwahardd, ond HEB adnewyddu’r allweddi

moderation-ban-unrotated-text = { $count ->
    [zero] Mae { $count } cyfrif wedi’u gwahardd ac yn methu postio, ond mae’r allwedd bresennol ganddyn nhw o hyd. Byddan nhw’n gallu DARLLEN nes i’r allweddi gael eu hadnewyddu. Dewiswch “Adnewyddu’r allweddi” i orffen.
    [one] Mae { $count } cyfrif wedi’i wahardd ac yn methu postio, ond mae’r allwedd bresennol ganddo o hyd. Bydd yn gallu DARLLEN nes i’r allweddi gael eu hadnewyddu. Dewiswch “Adnewyddu’r allweddi” i orffen.
    [two] Mae { $count } gyfrif wedi’u gwahardd ac yn methu postio, ond mae’r allwedd bresennol ganddyn nhw o hyd. Byddan nhw’n gallu DARLLEN nes i’r allweddi gael eu hadnewyddu. Dewiswch “Adnewyddu’r allweddi” i orffen.
    [few] Mae { $count } chyfrif wedi’u gwahardd ac yn methu postio, ond mae’r allwedd bresennol ganddyn nhw o hyd. Byddan nhw’n gallu DARLLEN nes i’r allweddi gael eu hadnewyddu. Dewiswch “Adnewyddu’r allweddi” i orffen.
    [many] Mae { $count } chyfrif wedi’u gwahardd ac yn methu postio, ond mae’r allwedd bresennol ganddyn nhw o hyd. Byddan nhw’n gallu DARLLEN nes i’r allweddi gael eu hadnewyddu. Dewiswch “Adnewyddu’r allweddi” i orffen.
   *[other] Mae { $count } cyfrif wedi’u gwahardd ac yn methu postio, ond mae’r allwedd bresennol ganddyn nhw o hyd. Byddan nhw’n gallu DARLLEN nes i’r allweddi gael eu hadnewyddu. Dewiswch “Adnewyddu’r allweddi” i orffen.
}

moderation-remove-failed = Methu gorffen tynnu’r aelodau

moderation-no-data = Dim data cymedroli.
