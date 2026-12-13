### Pozivanje ljudi u zajednicu: njezine poveznice i prelazak u privatno.

## Imenovanje nove poveznice za pozivnicu

invite-label-title = Označi ovu poveznicu
invite-label-text = Neobavezno. Oznaka ti pokazuje preko koje se poveznice ljudi pridružuju (npr. „Reddit”, „Twitter”). Ostavi prazno za preskakanje.
invite-label-create = Izradi poveznicu
invite-label-placeholder = Oznaka (neobavezno)

## Napredak

invite-creating = Izrada poveznice...
invite-revoking = Opoziv…
invite-privatizing = Zajednica postaje privatna
invite-privatized = Zajednica je sada privatna
invite-privatize-failed = Nije bilo moguće postaviti kao privatnu

## Prelazak zajednice u javnu ili privatnu preko poveznica

invite-public-title = Postaviti zajednicu kao javnu?
invite-public-text = Izradom poveznice za pozivnicu ova zajednica postaje <b>javna</b>: pridružiti se može svatko s poveznicom. Kasnije je možeš opet učiniti privatnom opozivom svih poveznica.
invite-public-confirm = Postavi kao javnu
invite-private-title = Postaviti zajednicu kao privatnu?
invite-private-text = Opozivom zadnje poveznice za pozivnicu ova zajednica ponovno postaje <b>privatna</b>. To može potrajati nekoliko sekundi.
invite-private-confirm = Postavi kao privatnu

## Izravno pozivanje ljudi

invite-sending = { $count ->
    [one] Pozivanje { $count } osobe…
    [few] Pozivanje { $count } osobe…
   *[other] Pozivanje { $count } osoba…
}
invite-sent = { $count ->
    [one] Pozvana je { $count } osoba!
    [few] Pozvane su { $count } osobe!
   *[other] Pozvano je { $count } osoba!
}
invite-partial = Pozvano: { $ok }, neuspjelo: { $failed }.

## Oznaka vidljivosti poveznice zajednice. Prikazuje se velikim slovima.

invite-public = Javna
invite-private = Privatna

## Zaslon za pozivnice

invite-public-tip = Pridružiti se može svatko s poveznicom
invite-private-tip = Samo uz pozivnicu — nema javnih poveznica
invite-view-others = { $count ->
    [one] Prikaži { $count } drugu pozivnicu
    [few] Prikaži { $count } druge pozivnice
   *[other] Prikaži { $count } drugih pozivnica
}
invite-member-links = { $count ->
    [one] { $name } ima { $count } aktivnu poveznicu za pozivnicu
    [few] { $name } ima { $count } aktivne poveznice za pozivnicu
   *[other] { $name } ima { $count } aktivnih poveznica za pozivnicu
}
invite-none-yet = Još nema aktivnih poveznica. Izradi jednu da počneš pozivati.
invite-none-own = Još nemaš vlastitih poveznica. Izradi jednu da počneš pozivati.
invite-links-title = Poveznice za pozivnice
invite-links-text = Pridružiti se može svatko s poveznicom. Opozovi sve poveznice da zajednica opet postane privatna.
invite-link-unlabelled = Pozivnica · { $tail }
invite-link-joins = { $count ->
    [one] { $count } član pridružio se preko ove poveznice
    [few] { $count } člana pridružila su se preko ove poveznice
   *[other] { $count } članova pridružilo se preko ove poveznice
}
invite-copy-link = Kopiraj poveznicu
invite-revoke-link = Opozovi poveznicu
invite-creating-short = Izrada…
invite-create-link = Izradi poveznicu za pozivnicu
invite-title = Pozivnica u { $name }
invite-lead = Dovedi ljude u svoju zajednicu.
invite-direct-title = Izravne pozivnice
invite-direct-text = Odaberi kontakte za poziv ili zalijepi npub da dodaš nekoga novog.
invite-send = Pozovi { $count }
invite-done = Gotovo
