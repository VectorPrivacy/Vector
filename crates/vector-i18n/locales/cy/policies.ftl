### cy: machine-drafted, awaiting review by native speakers.

policies-relaxed = Llac
    .desc = Dim ond ar ôl dwy enghraifft mewn un neges y bydd yn ymateb, gyda llai o sicrwydd.

policies-balanced = Cytbwys
    .desc = Mae un enghraifft yn ddigon, gyda lefel sicrwydd y templed ei hun.

policies-strict = Llym
    .desc = Mae un enghraifft yn ddigon, gyda mwy o sicrwydd.

policies-sensitivity = Sensitifrwydd

policies-sensitivity-intro = Mae’r sensitifrwydd yn penderfynu faint sydd ei angen i sbarduno rheol, a pha mor sicr yw’r canlyniad.

policies-sensitivity-relaxed = Llac: dwy enghraifft mewn un neges, gyda llai o sicrwydd.

policies-sensitivity-balanced = Cytbwys: un enghraifft, gyda lefel sicrwydd y templed ei hun.

policies-sensitivity-strict = Llym: un enghraifft, gyda mwy o sicrwydd.

policies-not-ready = Dydy’r polisi hwn ddim yn barod eto.

policies-no-rules = Ychwanegwch o leiaf un rheol cyn gweld rhagolwg.

policies-no-domains = Does dim parthau yn un o’ch rheolau.

policies-no-words = Does dim geiriau yn un o’ch rheolau.

policies-invalid = Dydy’r polisi hwn ddim yn ddilys.

policies-save-failed = Methu cadw’r polisi

policies-builtin = Rheolau diofyn Vector

policies-builtin-running = Yn gwylio am gyrchoedd · ar waith

policies-builtin-replaced = Mae eich fersiwn chi isod yn cymryd ei le.

policies-inspect = Gweld y rheolau

policies-active = { $count ->
    [zero] { $count } rheol · ar waith
    [one] { $count } rheol · ar waith
    [two] { $count } reol · ar waith
    [few] { $count } rheol · ar waith
    [many] { $count } rheol · ar waith
   *[other] { $count } rheol · ar waith
}

policies-paused = { $count ->
    [zero] { $count } rheol · wedi’i oedi
    [one] { $count } rheol · wedi’i oedi
    [two] { $count } reol · wedi’i oedi
    [few] { $count } rheol · wedi’i oedi
    [many] { $count } rheol · wedi’i oedi
   *[other] { $count } rheol · wedi’i oedi
}

policies-not-running = Ddim ar waith: { $reason }

policies-not-running-invalid = Ddim ar waith: annilys

policies-templates = Dechrau o dempled

policies-catches = Yn dal: { $example }

policies-after-another = dim ond ar ôl i reol arall gael ei sbarduno

policies-no-channels = Does dim sianeli yn y Gymuned hon.

policies-loading-channels = Wrthi’n llwytho’r sianeli…

policies-words-placeholder = un gair ar bob llinell

policies-spoiler-placeholder = Hidlydd sbwylwyr

policies-preview-failed = Ddim yn barod: { $reason }

policies-preview-head = Dros y 7 diwrnod diwethaf, byddai hwn wedi tynnu sylw at <b>{ $count }</b> aelod ac wedi nodi <b>{ $cited }</b> neges.

policies-preview-nothing = Edrychwyd ar { $count } neges, a wnaeth dim un ohonyn nhw sbarduno’r rheol hon. Newyddion da fel arfer, ond mae hefyd yn golygu na all y rhagolwg ddweud a yw’r rheol yn gweithio. Rhowch gynnig ar air rydych chi’n gwybod bod rhywun wedi’i ddefnyddio.

policies-shielded-name = { $name } ({ $count } neges)

policies-shielded = { $count ->
    [zero] Roedd { $count } aelod dibynadwy hefyd yn cyfateb i’r rheol hon: { $names }. Os yw’r rheol ar gyfer ymosodwyr, mae’n dal sgyrsiau cyffredin.
    [one] Roedd { $count } aelod dibynadwy hefyd yn cyfateb i’r rheol hon, a’r unig beth a’i harbedodd oedd bod yn aelod dibynadwy: { $names }. Os yw’r rheol ar gyfer ymosodwyr, mae’n dal sgyrsiau cyffredin.
    [two] Roedd { $count } aelod dibynadwy hefyd yn cyfateb i’r rheol hon, a’r unig beth a’u harbedodd oedd bod yn aelodau dibynadwy: { $names }. Os yw’r rheol ar gyfer ymosodwyr, mae’n dal sgyrsiau cyffredin.
    [few] Roedd { $count } aelod dibynadwy hefyd yn cyfateb i’r rheol hon, a’r unig beth a’u harbedodd oedd bod yn aelodau dibynadwy: { $names }. Os yw’r rheol ar gyfer ymosodwyr, mae’n dal sgyrsiau cyffredin.
    [many] Roedd { $count } aelod dibynadwy hefyd yn cyfateb i’r rheol hon, a’r unig beth a’u harbedodd oedd bod yn aelodau dibynadwy: { $names }. Os yw’r rheol ar gyfer ymosodwyr, mae’n dal sgyrsiau cyffredin.
   *[other] Roedd { $count } aelod dibynadwy hefyd yn cyfateb i’r rheol hon, a’r unig beth a’u harbedodd oedd bod yn aelodau dibynadwy: { $names }. Os yw’r rheol ar gyfer ymosodwyr, mae’n dal sgyrsiau cyffredin.
}

policies-unchecked = Heb eu gwirio yma: { $rules }

policies-suspected = { $score } · amheus

policies-provable = { $score } · pendant

policies-checking = Wrthi’n gwirio hen negeseuon go iawn…

policies-preview = Rhagolwg ar hen negeseuon go iawn

policies-enable = Galluogi’r polisi hwn

policies-preview-first = Gweld rhagolwg cyn galluogi
