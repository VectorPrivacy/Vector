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
poll-multiple-desc = Участники могут выбрать больше одного
poll-duration = Длительность
poll-days = { $days ->
    [one] { $days } день
    [few] { $days } дня
    [many] { $days } дней
   *[other] { $days } дня
}
poll-no-end = Бессрочно
poll-visible-note = Участники видят, кто за что голосовал.
poll-post = Опубликовать опрос
poll-posting = Публикация…
poll-needs-two = Для опроса нужны вопрос и минимум два ответа.

## A poll in the timeline

poll-label = Опрос
poll-label-multiple = Опрос · Несколько ответов
poll-votes = { $count ->
    [one] { $count } голос
    [few] { $count } голоса
    [many] { $count } голосов
   *[other] { $count } голоса
}
poll-vote = Голосовать
poll-see-voters = Кто голосовал
poll-no-voters = Голосов пока нет
poll-voting = Голосование…
poll-ended = Завершён
poll-ends-in = Закончится через { $span }
poll-select-one = Выберите один ответ
poll-select-many = Выберите один или несколько ответов

## Errors from voting

poll-already-voted = Вы уже проголосовали в этом опросе
poll-closed = Этот опрос завершён
poll-pick-first = Сначала выберите ответ
poll-vote-denied = Вы не можете голосовать в этом канале
poll-missing = Этого опроса больше нет
