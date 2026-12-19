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
packs-equipped = Набор подключён
packs-full-title = Нет мест для наборов!
packs-full-text = Vector поддерживает до { $max } подключённых наборов. Уберите один, чтобы добавить другой.
packs-full-hint = Сначала уберите набор.

## Making or editing a pack.

packs-name-placeholder = Название набора
packs-save = Сохранить набор
packs-upload = Загрузить эмодзи
packs-upload-full = Достигнут максимум: { $max }
packs-icon-gone = Этот значок набора больше недоступен (возможно, он удалён).
packs-emoji-gone = Это эмодзи больше недоступно (возможно, оно удалено).
packs-got-it = Понятно
packs-try-again = Повторить
packs-error-title = Повторите попытку.
packs-skip = Пропустить
packs-discard = Отбросить
packs-delete = Удалить

## Naming an emoji

packs-name-title = Назовите это эмодзи
packs-shortcode-rules = Только буквы, цифры и подчёркивания.
packs-name-progress = { $done } из { $total }
packs-shortcode-used = :{ $shortcode }: уже используется в этом наборе.
packs-shortcode-taken = Ой! Имя уже занято!
packs-shortcode-taken-text = :{ $shortcode }: уже используется другим эмодзи в этом наборе. Выберите другое имя.
packs-shortcode-taken-title = Повторяющийся код.

## Adding images

packs-crop-failed = Ой! Не удалось обрезать!
packs-too-big = Ой! Файл слишком большой!
packs-too-big-text = Не удалось уменьшить это изображение до 256 КБ. Попробуйте поменьше или попроще.
packs-crop-too-big = Ой! После обрезки слишком большой!
packs-crop-too-big-text = После обрезки до квадрата изображение превысило лимит 256 КБ. Попробуйте версию, которая уже квадратная, или немного уменьшите её перед добавлением.
packs-crop-too-big-title = Обрезка превысила лимит.
packs-bad-format = Ой! Формат не поддерживается!
packs-bad-format-text = Используйте PNG, JPG, GIF или WebP.
packs-unreadable = Ой! Не удалось прочитать!
packs-unreadable-text = { $count ->
    [1] Не удалось импортировать это изображение. Попробуйте PNG, JPG, GIF или WebP.
    [one] Не удалось импортировать { $count } изображение. Попробуйте PNG, JPG, GIF или WebP.
    [few] Не удалось импортировать { $count } изображения. Попробуйте PNG, JPG, GIF или WebP.
    [many] Не удалось импортировать { $count } изображений. Попробуйте PNG, JPG, GIF или WebP.
   *[other] Не удалось импортировать { $count } изображения. Попробуйте PNG, JPG, GIF или WebP.
}
packs-unreadable-title = Изображение не поддерживается.

## An emoji that can't be used any more

packs-emoji-large = Ой! Эмодзи слишком большое!
packs-emoji-large-text = Это эмодзи превышает лимит 1 МБ, поэтому его нельзя использовать. Сожмите его до 1 МБ, затем удалите это и загрузите уменьшенную версию.
packs-emoji-large-title = Сожмите и загрузите заново.
packs-emoji-unavailable = Ой! Эмодзи недоступно!
packs-emoji-unavailable-text = Это эмодзи удалено своим хостом. Исправит повторная загрузка: удалите это эмодзи и загрузите его снова.
packs-emoji-unavailable-title = Удалите и загрузите заново.

## Saving

packs-need-emoji = Ой! Сначала добавьте эмодзи!
packs-need-emoji-text = В наборе должно быть хотя бы одно эмодзи. Добавьте его, чтобы сохранить, или удалите набор, чтобы отбросить черновик.
packs-need-name = Ой! Сначала назовите набор!
packs-need-name-text = Дайте ему название, чтобы сохранить, или удалите набор, чтобы отбросить черновик.
packs-need-shortcodes = Ой! Эмодзи нужны имена!
packs-need-shortcodes-text = Дайте имя каждому эмодзи, затем сохраните.
packs-save-failed = Не удалось сохранить набор
packs-save-failed-text = Ваши эмодзи в безопасности, ничего не потеряно. Загрузка не завершилась (обычно из-за кратковременного сбоя сети). Нажмите «Готово», чтобы повторить.
packs-save-failed-title = Ваш прогресс сохранён.

## Discarding or deleting a pack

packs-discard-title = Отбросить этот набор?
packs-discard-text = Этот набор не был сохранён. Добавленные эмодзи будут потеряны.
packs-delete-title = Удалить этот набор?
packs-delete-text = Файлы эмодзи будут навсегда удалены с ваших медиасерверов, а набор — из Nostr. Это действие нельзя отменить.
packs-deleting = Удаление набора
packs-deleting-files = { $count ->
    [one] Удаление { $count } файла с медиасерверов…
    [few] Удаление { $count } файлов с медиасерверов…
    [many] Удаление { $count } файлов с медиасерверов…
   *[other] Удаление { $count } файла с медиасерверов…
}
packs-deleting-nostr = Удаление из Nostr…
packs-deleting-emoji = Удаление эмодзи { $done } из { $total } с медиасерверов…
packs-deleting-icon = Удаление значка набора ({ $done } из { $total })…
packs-deleting-orphans = { $count ->
    [one] Очистка { $count } лишнего файла…
    [few] Очистка { $count } лишних файлов…
    [many] Очистка { $count } лишних файлов…
   *[other] Очистка { $count } лишнего файла…
}
packs-deleting-pack = Удаление набора из Nostr…

## A pack's card and details

packs-loading = Загрузка набора…
packs-unavailable = Набор недоступен
packs-fetch-failed = Не удалось получить
packs-untitled = Без названия
packs-empty = Пустой набор
packs-removing = Удаление…
packs-adding = Добавление…
packs-card-remove = Убрать
packs-add-pack = Добавить набор
packs-copy-share-link = Копировать ссылку на набор
packs-details-count = <b>{ $count }</b> эмодзи
packs-emoji-count = { $count } эмодзи

## Why an emoji or pack couldn't be uploaded

packs-image-unreadable = Не удалось прочитать изображение (формат не поддерживается или файл повреждён)
packs-file-too-large = Размер файла { $size } КБ, максимум { $max } КБ.
packs-file-empty = Файл пуст.
packs-no-media-servers = Серверы Blossom не настроены.
packs-needs-emoji = В наборе должно быть хотя бы одно эмодзи.
