### Canals de veu: el menú del clic dret d’un participant.

voice-mute-for-me = Silencia per a mi
voice-unmute-for-me = Activa el so per a mi
voice-volume = Volum

## Les files d’un moderador

voice-server-mute = Silencia al servidor
voice-server-unmute = Activa el so al servidor
voice-server-deafen = Treu el so al servidor
voice-server-undeafen = Torna el so al servidor
voice-move-to = Mou a { $channel }
voice-disconnect = Desconnecta

## L’estat d’un participant, com a indicació d’una icona petita

voice-sharing-their-screen = Compartint la seva pantalla
voice-camera-on = Càmera encesa
voice-muted = Silenciat
voice-muted-by-mod = Silenciat per un moderador
voice-deafened = Sense so
voice-deafened-by-mod = Un moderador li ha tret el so
voice-live = En directe
voice-you = Tu
voice-stage-compact = Mostra només les cares
voice-stage-minimise = Plega-ho en una fila
voice-stage-expand = Mostra tota la trucada
voice-note-elsewhere = una altra aplicació
voice-note-connecting = connectant
voice-elsewhere-tip = És en aquesta trucada des d’una altra aplicació: no us podeu sentir
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% de pèrdua, directa
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% de pèrdua, mitjançant un relé
voice-path-usual-direct = { $ms } ms (normalment { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% de pèrdua, directa
voice-path-usual-relay = { $ms } ms (normalment { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% de pèrdua, mitjançant un relé
voice-link-loss = { $percent }% de pèrdua
voice-hide-their-screen = Amaga la seva pantalla
voice-show-their-screen = Mostra la seva pantalla

## Els teus controls. $key és la drecera de teclat, com «Ctrl+Maj+M».

voice-mute-key = Silencia ({ $key })
voice-unmute-key = Activa el so ({ $key })
voice-deafen-key = Treu el so ({ $key })
voice-undeafen-key = Torna el so ({ $key })
voice-camera-turn-off = Apaga la càmera
voice-camera-turn-on = Encén la càmera
voice-screen-stop = Deixa de compartir la pantalla
voice-screen-share = Comparteix la pantalla
voice-leave = Surt de la trucada
voice-join = Entra al canal de veu
voice-joining = Unint-t’hi…

## Una pantalla compartida

voice-your-screen = La teva pantalla
voice-their-screen = Pantalla de { $name }
voice-smaller = Més petit
voice-bigger = Més gran
voice-hide = Amaga

## La línia d’estat del canal i la píndola mentre ets en un altre lloc

voice-nobody = Encara no hi ha ningú
voice-in-call = { $count ->
    [one] { $count } a la trucada
   *[other] { $count } a la trucada
}
voice-sharing = Compartint la teva pantalla
voice-sharing-watched = { $count ->
    [one] Compartint la teva pantalla · { $count } mirant
   *[other] Compartint la teva pantalla · { $count } mirant
}
voice-no-mic = Sense accés al micròfon: els altres no et senten
voice-unstable = La teva connexió és inestable
voice-unstable-tip = La majoria de les teves connexions són lentes o perden paquets
voice-no-audio = Sense àudio
voice-waiting = Esperant els altres · { $time }
voice-in-call-time = { $count ->
    [one] { $count } a la trucada · { $time }
   *[other] { $count } a la trucada · { $time }
}
voice-fallback-name = Veu
voice-here-you = Ets en una trucada de veu aquí
voice-here-someone = Algú és en una trucada de veu
voice-restore = Torna al canal (Esc)
