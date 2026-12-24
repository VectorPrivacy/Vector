### ru: machine-drafted, awaiting review by native speakers.

outside-connect-title = Подключиться в обход { $network }?
outside-connect-title-unknown = Подключиться в обход выбранной сети?
outside-connect-text = Звонки и игры на несколько человек подключаются напрямую.<br>Ваш IP-адрес смогут увидеть собеседники и релей iroh.<br>Разрешение действует, пока вы не закроете Vector, не смените аккаунт или сеть.
outside-connect = Подключиться

## Asked before a web link opens in the browser, off Clearnet

outside-browser-title = Открыть в браузере?
outside-browser-text = Страница откроется в обход { $network }.<br><br>{ $url }
outside-browser-text-unknown = Страница откроется в обход выбранной сети.<br><br>{ $url }
outside-browser-open = Открыть
outside-browser-copy = Скопировать ссылку
link-request-title = Открыть ссылку?
link-request-warning = Вы ещё не приняли запрос от этого человека. Открывайте, только если доверяете ему.
network-relays-unreachable = { $count ->
    [1] Нет связи с вашим релеем, новые сообщения могут не приходить
    [one] Нет связи ни с одним из ваших релеев ({ $count }), новые сообщения могут не приходить
    [few] Нет связи ни с одним из ваших релеев ({ $count }), новые сообщения могут не приходить
    [many] Нет связи ни с одним из ваших релеев ({ $count }), новые сообщения могут не приходить
   *[other] Нет связи ни с одним из ваших релеев ({ $count }), новые сообщения могут не приходить
}
