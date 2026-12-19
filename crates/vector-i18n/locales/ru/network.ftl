### ru: machine-drafted, awaiting review by native speakers.

outside-connect-title = Подключиться вне { $network }?
outside-connect-title-unknown = Подключиться вне используемой сети?
outside-connect-text = Звонки и многопользовательские мини-приложения подключаются напрямую.<br>Люди, с которыми вы соединяетесь, и релей iroh могут видеть ваш IP-адрес.<br>Разрешено, пока вы не закроете Vector, не смените учётную запись или сеть.
outside-connect = Подключиться

## Asked before a web link opens in the browser, off Clearnet

outside-browser-title = Открыть в браузере?
outside-browser-text = Страница загрузится вне { $network }.<br><br>{ $url }
outside-browser-text-unknown = Страница загрузится вне используемой сети.<br><br>{ $url }
outside-browser-open = Открыть
outside-browser-copy = Скопировать ссылку
network-relays-unreachable = { $count ->
    [1] Не удалось связаться с вашим релеем, новые сообщения могут не приходить
    [one] Не удалось связаться ни с одним из ваших { $count } релеев, новые сообщения могут не приходить
    [few] Не удалось связаться ни с одним из ваших { $count } релеев, новые сообщения могут не приходить
    [many] Не удалось связаться ни с одним из ваших { $count } релеев, новые сообщения могут не приходить
   *[other] Не удалось связаться ни с одним из ваших { $count } релеев, новые сообщения могут не приходить
}
