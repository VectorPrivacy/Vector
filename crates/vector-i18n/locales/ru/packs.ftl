### ru: machine-drafted, awaiting review by native speakers.

## A pack's menu in the emoji picker

packs-share = Поделиться набором
packs-edit = Изменить набор
packs-remove = Убрать набор

## An emoji's menu while making a pack

packs-emoji-rename = Переименовать эмодзи
packs-emoji-delete = Удалить эмодзи

## Adding and removing packs

packs-remove-failed = Не удалось убрать набор
packs-add-failed = Не удалось добавить набор
packs-equipped = Набор добавлен
packs-full-title = Больше наборов не добавить!
packs-full-text = Одновременно можно использовать не больше { $max } наборов. Уберите один, чтобы добавить другой.
packs-full-hint = Сначала уберите какой-нибудь набор.

## Making or editing a pack.

packs-name-placeholder = Название набора
packs-save = Сохранить набор
packs-upload = Загрузить эмодзи
packs-upload-full = Больше { $max } не добавить
packs-icon-gone = Значок этого набора больше недоступен (возможно, его удалили).
packs-emoji-gone = Это эмодзи больше недоступно (возможно, его удалили).
packs-got-it = Понятно
packs-try-again = Повторить
packs-error-title = Попробуйте ещё раз.
packs-skip = Пропустить
packs-discard = Не сохранять
packs-delete = Удалить

## Naming an emoji

packs-name-title = Назовите это эмодзи
packs-shortcode-rules = Только буквы, цифры и подчёркивания.
packs-name-progress = { $done } из { $total }
packs-shortcode-used = :{ $shortcode }: в этом наборе уже есть.
packs-shortcode-taken = Ой! Имя уже занято!
packs-shortcode-taken-text = :{ $shortcode }: в этом наборе уже есть у другого эмодзи. Придумайте другое имя.
packs-shortcode-taken-title = Имя повторяется.

## Adding images

packs-crop-failed = Ой! Не удалось обрезать!
packs-too-big = Ой! Файл слишком большой!
packs-too-big-text = Не получилось ужать эту картинку до 256 КБ. Попробуйте поменьше или попроще.
packs-crop-too-big = Ой! После обрезки файл стал слишком большим!
packs-crop-too-big-text = После обрезки до квадрата картинка стала больше 256 КБ. Возьмите уже квадратную или сначала немного её уменьшите.
packs-crop-too-big-title = Обрезка увеличила файл.
packs-bad-format = Ой! Такой формат не подходит!
packs-bad-format-text = Подойдут PNG, JPG, GIF и WebP.
packs-unreadable = Ой! Файл не открылся!
packs-unreadable-text = { $count ->
    [1] Эту картинку добавить не удалось. Подойдут PNG, JPG, GIF и WebP.
    [one] Не удалось добавить { $count } картинку. Подойдут PNG, JPG, GIF и WebP.
    [few] Не удалось добавить { $count } картинки. Подойдут PNG, JPG, GIF и WebP.
    [many] Не удалось добавить { $count } картинок. Подойдут PNG, JPG, GIF и WebP.
   *[other] Не удалось добавить { $count } картинки. Подойдут PNG, JPG, GIF и WebP.
}
packs-unreadable-title = Картинка не подходит.

## An emoji that can't be used any more

packs-emoji-large = Ой! Эмодзи слишком большое!
packs-emoji-large-text = Это эмодзи больше 1 МБ, поэтому пользоваться им нельзя. Сожмите файл, удалите это эмодзи и загрузите уменьшенное.
packs-emoji-large-title = Сожмите и загрузите снова.
packs-emoji-unavailable = Ой! Эмодзи недоступно!
packs-emoji-unavailable-text = Сервер удалил файл этого эмодзи. Чтобы всё исправить, удалите эмодзи и загрузите его ещё раз.
packs-emoji-unavailable-title = Удалите и загрузите снова.

## Saving

packs-need-emoji = Ой! Сначала добавьте эмодзи!
packs-need-emoji-text = В наборе должно быть хотя бы одно эмодзи. Добавьте его, чтобы сохранить набор, или удалите черновик.
packs-need-name = Ой! Сначала назовите набор!
packs-need-name-text = Дайте набору название, чтобы сохранить его, или удалите черновик.
packs-need-shortcodes = Ой! Дайте эмодзи имена!
packs-need-shortcodes-text = Дайте имя каждому эмодзи и сохраните.
packs-save-failed = Не удалось сохранить набор
packs-save-failed-text = Ваши эмодзи на месте, ничего не пропало. Загрузка не закончилась, обычно виноват мелкий сбой сети. Нажмите «Готово», чтобы попробовать ещё раз.
packs-save-failed-title = Всё, что вы сделали, на месте.

## Discarding or deleting a pack

packs-discard-title = Удалить черновик набора?
packs-discard-text = Этот набор ещё не сохранён. Добавленные эмодзи пропадут.
packs-delete-title = Удалить этот набор?
packs-delete-text = Файлы эмодзи навсегда удалятся с ваших медиасерверов, а сам набор — из Nostr. Отменить это нельзя.
packs-deleting = Удаляем набор
packs-deleting-files = { $count ->
    [one] Удаляем { $count } файл с медиасерверов…
    [few] Удаляем { $count } файла с медиасерверов…
    [many] Удаляем { $count } файлов с медиасерверов…
   *[other] Удаляем { $count } файла с медиасерверов…
}
packs-deleting-nostr = Удаляем из Nostr…
packs-deleting-emoji = Удаляем эмодзи с медиасерверов: { $done } из { $total }…
packs-deleting-icon = Удаляем значок набора ({ $done } из { $total })…
packs-deleting-orphans = { $count ->
    [one] Убираем { $count } лишний файл…
    [few] Убираем { $count } лишних файла…
    [many] Убираем { $count } лишних файлов…
   *[other] Убираем { $count } лишнего файла…
}
packs-deleting-pack = Удаляем набор из Nostr…

## A pack's card and details

packs-loading = Загрузка набора…
packs-unavailable = Набор недоступен
packs-fetch-failed = Не удалось загрузить
packs-untitled = Без названия
packs-empty = В наборе пусто
packs-removing = Убираем…
packs-adding = Добавляем…
packs-card-remove = Убрать
packs-add-pack = Добавить набор
packs-copy-share-link = Копировать ссылку на набор
packs-details-count = <b>{ $count }</b> эмодзи
packs-emoji-count = { $count } эмодзи

## Why an emoji or pack couldn't be uploaded

packs-image-unreadable = Не удалось открыть картинку (формат не подходит или файл повреждён)
packs-file-too-large = Файл весит { $size } КБ, а можно не больше { $max } КБ.
packs-file-empty = Файл пустой.
packs-no-media-servers = Серверы Blossom не настроены.
packs-needs-emoji = В наборе должно быть хотя бы одно эмодзи.
