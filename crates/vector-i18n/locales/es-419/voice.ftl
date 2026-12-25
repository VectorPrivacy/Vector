### es-419: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = Silenciar para mí
voice-unmute-for-me = Dejar de silenciar para mí
voice-volume = Volumen

voice-server-mute = Silenciar en el servidor
voice-server-unmute = Dejar de silenciar en el servidor
voice-server-deafen = Ensordecer en el servidor
voice-server-undeafen = Dejar de ensordecer en el servidor
voice-move-to = Mover a { $channel }
voice-disconnect = Desconectar

voice-sharing-their-screen = Compartiendo su pantalla
voice-camera-on = Cámara activada
voice-muted = Silenciado
voice-muted-by-mod = Micrófono silenciado por un moderador
voice-deafened = Ensordecido
voice-deafened-by-mod = Ensordecido por un moderador
voice-live = En vivo
voice-you = Tú
voice-stage-compact = Mostrar solo las caras
voice-stage-minimise = Plegar en una sola fila
voice-stage-expand = Mostrar toda la llamada
voice-note-elsewhere = otra app
voice-note-connecting = conectando
voice-elsewhere-tip = Está en esta llamada desde otra app: no pueden escucharse
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% de pérdida, directo
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% de pérdida, a través de un relé
voice-path-usual-direct = { $ms } ms (normalmente { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% de pérdida, directo
voice-path-usual-relay = { $ms } ms (normalmente { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% de pérdida, a través de un relé
voice-link-loss = { $percent }% de pérdida
voice-hide-their-screen = Ocultar su pantalla
voice-show-their-screen = Mostrar su pantalla

voice-mute-key = Silenciar ({ $key })
voice-unmute-key = Dejar de silenciar ({ $key })
voice-deafen-key = Ensordecer ({ $key })
voice-undeafen-key = Dejar de ensordecer ({ $key })
voice-camera-turn-off = Apagar tu cámara
voice-camera-turn-on = Encender tu cámara
voice-screen-stop = Dejar de compartir tu pantalla
voice-screen-share = Compartir tu pantalla
voice-leave = Salir de la llamada
voice-join = Unirse a la voz
voice-joining = Uniéndote…

voice-your-screen = Tu pantalla
voice-their-screen = Pantalla de { $name }
voice-smaller = Más pequeña
voice-bigger = Más grande
voice-hide = Ocultar

voice-nobody = Aún no hay nadie aquí
voice-in-call = { $count ->
    [one] { $count } persona en la llamada
    [many] { $count } de personas en la llamada
   *[other] { $count } personas en la llamada
}
voice-sharing = Compartiendo tu pantalla
voice-sharing-watched = { $count ->
    [one] Compartiendo tu pantalla · { $count } espectador
    [many] Compartiendo tu pantalla · { $count } de espectadores
   *[other] Compartiendo tu pantalla · { $count } espectadores
}
voice-no-mic = Sin acceso al micrófono: los demás no pueden oírte
voice-unstable = Tu conexión es inestable
voice-unstable-tip = La mayoría de tus conexiones están lentas o pierden datos
voice-no-audio = Sin audio
voice-waiting = Esperando a los demás · { $time }
voice-in-call-time = { $count ->
    [one] { $count } persona en la llamada · { $time }
    [many] { $count } de personas en la llamada · { $time }
   *[other] { $count } personas en la llamada · { $time }
}
voice-fallback-name = Voz
voice-here-you = Estás en una llamada de voz aquí
voice-here-someone = Alguien está en una llamada de voz
voice-restore = Volver al canal (Esc)
