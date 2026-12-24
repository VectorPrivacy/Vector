### Paquets d’emojis: el menú del paquet i com crear o editar un paquet.

## El menú d’un paquet al selector d’emojis

packs-share = Comparteix el paquet
packs-edit = Edita el paquet
packs-remove = Treu el paquet

## El menú d’un emoji mentre es crea un paquet

packs-emoji-rename = Canvia el nom de l’emoji
packs-emoji-delete = Elimina l’emoji

## Afegir i treure paquets

packs-remove-failed = No s’ha pogut treure el paquet
packs-add-failed = No s’ha pogut afegir el paquet
packs-equipped = Paquet afegit
packs-full-title = No hi caben més paquets!
packs-full-text = Vector admet fins a { $max } paquets actius. Treu-ne un per afegir-ne un altre.
packs-full-hint = Treu primer un paquet.

## Crear o editar un paquet. Un error mostra una línia petita sobre el títol, després un títol,
## després el detall. Els botons es mostren en majúscules.

packs-name-placeholder = Nom del paquet
packs-save = Desa el paquet
packs-upload = Puja un emoji
packs-upload-drop = o deixa anar fitxers, una carpeta o un zip
packs-upload-many = tria’n uns quants, o un zip
packs-upload-full = S’ha arribat al màxim de { $max }
packs-icon-gone = La icona d’aquest paquet ja no està disponible (potser s’ha eliminat).
packs-emoji-gone = Aquest emoji ja no està disponible (potser s’ha eliminat).
packs-got-it = Entesos
packs-try-again = Torna-ho a provar
packs-error-title = Torna-ho a provar.
packs-skip = Omet
packs-discard = Descarta
packs-delete = Elimina

## Posar nom a un emoji

packs-name-title = Posa nom a aquest emoji
packs-shortcode-rules = Només lletres, números i guions baixos.
packs-name-progress = { $done } de { $total }
packs-shortcode-used = :{ $shortcode }: ja s’usa en aquest paquet.
packs-shortcode-taken = Vaja! Aquest nom ja està en ús!
packs-shortcode-taken-text = :{ $shortcode }: ja l’usa un altre emoji d’aquest paquet. Tria un altre nom.
packs-shortcode-taken-title = Codi curt duplicat.

## Afegir imatges

packs-crop-failed = Vaja! No s’ha pogut retallar!
packs-too-big = Vaja! S’ha superat la mida del fitxer!
packs-too-big-text = No s’ha pogut reduir aquesta imatge per sota de 256 KB. Prova’n una de més petita o més simple.
packs-crop-too-big = Vaja! Massa gran després de retallar!
packs-crop-too-big-text = En retallar-la en quadrat, la imatge ha superat el límit de 256 KB. Prova una versió que ja sigui quadrada o redueix-la una mica abans d’afegir-la.
packs-crop-too-big-title = El retall l’ha fet passar del límit.
packs-bad-format = Vaja! Format no compatible!
packs-bad-format-text = Usa PNG, JPG, GIF o WebP.
packs-unreadable = Vaja! No s’ha pogut llegir!
packs-unreadable-text = { $count ->
    [one] No s’ha pogut importar aquesta imatge. Prova PNG, JPG, GIF o WebP.
   *[other] No s’han pogut importar { $count } imatges. Prova PNG, JPG, GIF o WebP.
}
packs-unreadable-title = Imatge no compatible.

## Un emoji que ja no es pot usar

packs-emoji-large = Vaja! Emoji massa gran!
packs-emoji-large-text = Aquest emoji supera el límit d’1 MB, així que no es pot usar. Comprimeix-lo per sota d’1 MB, elimina aquest i puja la versió més petita.
packs-emoji-large-title = Comprimeix-lo i torna’l a pujar.
packs-emoji-unavailable = Vaja! Emoji no disponible!
packs-emoji-unavailable-text = El servidor que allotjava aquest emoji l’ha eliminat. Per arreglar-ho, elimina aquest emoji i torna’l a pujar.
packs-emoji-unavailable-title = Elimina’l i torna’l a pujar.

## Desar

packs-need-emoji = Vaja! Afegeix primer un emoji!
packs-need-emoji-text = Un paquet ha de tenir almenys un emoji. Afegeix-ne un per desar-lo o elimina’l per descartar l’esborrany.
packs-need-name = Vaja! Posa nom al paquet primer!
packs-need-name-text = Posa-li un nom per desar-lo o elimina’l per descartar l’esborrany.
packs-need-shortcodes = Vaja! Posa nom als emojis!
packs-need-shortcodes-text = Posa un nom a cada emoji i desa.
packs-save-failed = No s’ha pogut desar el paquet
packs-save-failed-text = Els teus emojis estan a salvo, no s’ha perdut res. Una pujada no s’ha acabat (acostuma a ser un problema passatger de la xarxa). Toca Fet per tornar-ho a provar.
packs-save-failed-title = El teu progrés està a salvo.

## Descartar o eliminar un paquet

packs-discard-title = Descartar aquest paquet?
packs-discard-text = Aquest paquet no s’ha desat mai. Es perdran els emojis que has afegit.
packs-delete-title = Eliminar aquest paquet?
packs-delete-text = Aquesta acció elimina definitivament els fitxers dels emojis dels teus servidors multimèdia i el paquet de Nostr. Aquesta acció no es pot desfer.
packs-deleting = Eliminant el paquet
packs-deleting-files = { $count ->
    [one] Traient { $count } fitxer dels servidors multimèdia…
   *[other] Traient { $count } fitxers dels servidors multimèdia…
}
packs-deleting-nostr = Traient de Nostr…
packs-deleting-emoji = Eliminant l’emoji { $done } de { $total } dels servidors multimèdia…
packs-deleting-icon = Eliminant la icona del paquet ({ $done } de { $total })…
packs-deleting-orphans = { $count ->
    [one] Netejant { $count } fitxer sobrant…
   *[other] Netejant { $count } fitxers sobrants…
}
packs-deleting-pack = Traient el paquet de Nostr…

## La targeta i els detalls d’un paquet

packs-loading = Carregant el paquet…
packs-unavailable = Paquet no disponible
packs-fetch-failed = No s’ha pogut carregar
packs-untitled = Sense títol
packs-empty = Paquet buit
packs-removing = Traient…
packs-adding = Afegint…
packs-card-remove = Treu
packs-add-pack = Afegeix el paquet
packs-copy-share-link = Copia l’enllaç per compartir
packs-details-count = { $count ->
    [one] <b>{ $count }</b> emoji
   *[other] <b>{ $count }</b> emojis
}
packs-emoji-count = { $count ->
    [one] { $count } emoji
   *[other] { $count } emojis
}

## Per què no s’ha pogut pujar un emoji o un paquet

packs-image-unreadable = No s’ha pogut llegir la imatge (fitxer no compatible o corrupte)
packs-file-too-large = El fitxer fa { $size } KB; el màxim és { $max } KB.
packs-file-empty = El fitxer és buit.
packs-no-media-servers = No hi ha cap servidor Blossom configurat.
packs-needs-emoji = Un paquet ha de tenir almenys un emoji.
packs-import-title = Importa emojis
packs-import-reading = Llegint les imatges…
packs-import-count = Triats: { $count } · Espais lliures: { $room }
packs-import-fill = Omple el quadrat
packs-import-keep = Mantén l’enquadrament
packs-import-upload = { $count ->
    [one] Puja { $count } emoji
   *[other] Puja { $count } emojis
}
packs-import-over = { $over ->
    [one] Sobra { $over } emoji per a aquest paquet.
   *[other] Sobren { $over } emojis per a aquest paquet.
}
packs-import-trim = Deixa fora els que sobren
packs-import-skipped = { $count ->
    [one] S’ha omès { $count } fitxer que no és una imatge.
   *[other] S’han omès { $count } fitxers que no són imatges.
}
packs-import-cut = Només s’han agafat les primeres { $max } imatges.
packs-import-bad-zip = No s’ha pogut obrir un zip, o és massa gran.
packs-import-empty = No s’hi ha trobat cap imatge.
packs-import-hint = Selecciona un emoji per canviar-li el nom o retallar-lo.
packs-import-crop = Retalla
packs-import-uncrop = Desfés el retall
packs-import-remove = Treu
packs-import-renamed = Aquest nom ja existia, així que s’hi ha afegit un número.
packs-import-wide = És molt ampla o alta, així que potser es veurà petita.
packs-import-duplicate = Dos emojis no poden tenir el mateix nom.
packs-import-unreadable = No s’ha pogut llegir aquesta imatge.
packs-import-too-large = Aquesta imatge és massa gran.
packs-import-too-long = Aquesta animació té massa fotogrames.
packs-import-too-big = Encara passa de 256 KB després de reduir-la. Prova de retallar-la.
packs-import-left-out = { $count ->
    [one] { $count } imatge no es pot fer servir i quedarà fora.
   *[other] { $count } imatges no es poden fer servir i quedaran fora.
}
packs-retry = { $count ->
    [one] Reintenta { $count } pujada
   *[other] Reintenta { $count } pujades
}
packs-upload-partial = No s’han pujat { $failed } de { $total } emojis. La resta es desa aquí: torna-ho a provar per acabar el paquet.
