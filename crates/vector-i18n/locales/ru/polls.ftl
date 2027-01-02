### ru: machine-drafted, awaiting review by native speakers.

composer-attach-poll = Опрос

## Making a poll

poll-create = Создать опрос
poll-question = Вопрос
poll-question-placeholder = Задайте вопрос…
poll-answers = Ответы
poll-answer-placeholder = Ответ { $number }
poll-add-answer = Добавить ответ
poll-remove-answer = Убрать ответ { $number }
poll-multiple = Несколько ответов
poll-multiple-desc = Можно выбрать больше одного варианта
poll-duration = Сколько идёт
poll-days = { $days ->
    [one] { $days } день
    [few] { $days } дня
    [many] { $days } дней
   *[other] { $days } дня
}
poll-no-end = Бессрочно
poll-visible-note = Видно, кто за что голосовал.
poll-post = Опубликовать опрос
poll-posting = Публикуем…
poll-needs-two = Для опроса нужен вопрос и хотя бы два ответа.
poll-add-to-post = Добавить опрос
poll-change = Изменить опрос
poll-remove = Убрать опрос
poll-title-asks = Вопросом будет заголовок поста.
poll-post-needs-two = В опросе нужно минимум два варианта ответа.
poll-post-note = 📊 В этом посте есть опрос. Чтобы проголосовать, откройте его в последней версии Vector.
poll-title-fixed = Заголовок опроса изменить нельзя.

## A poll in the timeline

poll-label = Опрос
poll-label-multiple = Опрос · Можно выбрать несколько
poll-votes = { $count ->
    [one] { $count } голос
    [few] { $count } голоса
    [many] { $count } голосов
   *[other] { $count } голоса
}
poll-vote = Голосовать
poll-see-voters = Кто голосовал
poll-no-voters = Пока никто не голосовал
poll-voting = Отправляем голос…
poll-ended = Завершён
poll-ends-in = Закончится через { $span }
poll-select-one = Выберите один ответ
poll-select-many = Выберите один или несколько ответов

## Errors from voting

poll-already-voted = Вы уже проголосовали
poll-closed = Этот опрос завершён
poll-pick-first = Сначала выберите ответ
poll-vote-denied = Вам нельзя голосовать в этом канале
poll-missing = Этого опроса больше нет
