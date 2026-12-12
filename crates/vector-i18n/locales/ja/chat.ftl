### ja: machine-drafted, awaiting review by native speakers.

day-today = 今日
day-yesterday = 昨日

typing-dm = 入力中...
typing-group = { $count ->
    [1] { $first }が入力中...
    [2] { $first }さんと{ $second }さんが入力中...
    [3] { $first }さん、{ $second }さん、{ $third }さんが入力中...
   *[other] 複数の人が入力中...
}
typing-strip = { $count ->
    [1] <b>{ $first }</b>が入力中
    [2] <b>{ $first }</b>と<b>{ $second }</b>が入力中
    [3] <b>{ $first }</b>、<b>{ $second }</b>、<b>{ $third }</b>が入力中
   *[other] 複数の人が入力中
}

hidden-blocked = ブロックしたメッセージ
hidden-unauthorized = 権限のない投稿者
hidden-no-send = 送信できない場所への投稿
hidden-timed-out = タイムアウト中の送信
hidden-blocked-run = { $count ->
   *[other] ブロックしたメッセージ{ $count }件
}
hidden-hide = { $what } · 隠す

system-left = <b>{ $name }</b>が退出しました
system-joined = <b>{ $name }</b>が参加しました
system-joined-via = <b>{ $name }</b>が{ $link }から参加しました
system-removed = <b>{ $name }</b>が退出させられました
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b>が壁紙を変更しました
   *[other] <b>{ $name }</b>が壁紙を{ $count }回変更しました
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b>が壁紙を削除しました
   *[other] <b>{ $name }</b>が壁紙を{ $count }回削除しました
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b>がピン留めを変更しました
   *[other] <b>{ $name }</b>がピン留めを{ $count }回変更しました
}
system-timer-set = <b>{ $name }</b>が自動消去タイマーを{ $duration }に設定しました
system-timer-off = <b>{ $name }</b>が自動消去タイマーをオフにしました
system-via-tip = { $name }の招待リンク

compose-lock-blocked = ブロックを解除するとメッセージを送信できます
compose-lock-dissolved = このコミュニティは解散されました。
compose-lock-no-permission = このチャンネルではメッセージを送信できません
compose-lock-key-pending = ここに投稿するための鍵を準備中です
compose-lock-timed-out = { $until }までタイムアウト中です

chat-end-blocked = ブロック中：この相手からの新しいメッセージは届きません
chat-end-dissolved = このコミュニティはオーナーによって解散されました。
chat-end-dissolved-named = { $name }はオーナーによって解散されました。

wallpaper-remove-title = 壁紙を削除しますか？
wallpaper-remove-text = 壁紙を削除して、デフォルトのテーマに戻します。この変更は相手と他のデバイスに同期されます。
wallpaper-uploading = アップロード中…
wallpaper-uploading-percent = アップロード中… { $percent }%

block-user-title = ユーザーをブロック
block-user-text = このユーザーをブロックしてもよろしいですか？今後、この相手からのDMは届きません。

chat-notify-failed = 通知設定
chat-mute-failed = ミュート

unread-jump-syncing = 同期中…
unread-jump-syncing-percent = 同期中… { $percent }%
unread-jump-unreachable = 最初の未読メッセージに移動できませんでした。

emoji-unavailable-title = 絵文字を利用できません
emoji-unavailable-text = この絵文字を読み込めませんでした（ホストがオフラインか、ファイルが削除された可能性があります）。
emoji-unavailable-why = この絵文字を読み込めませんでした（{ $why }）。

block-user-done = ユーザーをブロックしました
unblock-user-done = ブロックを解除しました
unblock-user-title = ブロック解除
unblock-user-text = { $name }のブロックを解除してもよろしいですか？
request-accept-failed = 承諾に失敗しました
wallpaper-remove-failed = 壁紙を削除できませんでした
wallpaper-processing = 画像を処理中...
wallpaper-bad-image = この画像は使用できません
wallpaper-edit-mode = 編集モードが有効です。
wallpaper-static-title = 静止画の壁紙のみ
wallpaper-static-text = Vectorの壁紙は動きません。代わりに画像の最初のフレームを使用しました。
wallpaper-hidden-title = 背景の壁紙
wallpaper-hidden-text = 壁紙を設定しました。表示するには、<b>設定 → 表示 → 背景の壁紙</b>をオンにしてください。
wallpaper-not-sent = 壁紙を送信できませんでした

chat-notes = メモ
chat-notes-subtitle = 自分用の暗号化メモ
chat-call = 通話
chat-options = チャットオプション
chat-menu-self-destruct = 自動消去タイマー
chat-menu-auto-translate = 自動翻訳
chat-menu-edit-channel = チャンネルを編集
chat-menu-wallpaper-change = 壁紙を変更
chat-menu-wallpaper-remove = 壁紙を削除

self-destruct-permanent = 無期限
self-destruct-channel = チャンネルのタイマー（{ $duration }）
self-destruct-years = { $count ->
   *[other] { $count }年
}
self-destruct-weeks = { $count ->
   *[other] { $count }週間
}
self-destruct-days = { $count ->
   *[other] { $count }日
}
self-destruct-hours = { $count ->
   *[other] { $count }時間
}
self-destruct-minutes = { $count ->
   *[other] { $count }分
}
self-destruct-seconds = { $count ->
   *[other] { $count }秒
}

chat-timeline = メッセージ
day-divider = <b>{ $day }</b> { $time }
history-loading = 過去のメッセージを読み込み中…
history-failed = 過去のメッセージを読み込めませんでした
history-retry = 再試行
chat-unread-divider = 新着
chat-start-channel-title = #{ $name }へようこそ
chat-start-channel = ここがチャンネルの始まりです。
chat-start-channel-alone = ここがチャンネルの一番最初です。挨拶してみましょう！👋
chat-start-limited = ここからが履歴の始まりです。
chat-start-notes = ここからがメモの始まりです。
chat-start-dm = ここから会話が始まります。
unread-jump-lots = 未読の履歴がたくさんあります。読み込みを続けますか？
unread-jump-count = 新着メッセージ{ NUMBER($count) }件以上

request-title = メッセージリクエスト
request-load-pictures = 承諾してメディアとプロフィールを読み込む
request-load = 承諾してメディアを読み込む
request-block = ブロック
request-accept = 承諾
emoji-why-cancelled = キャンセルされました
emoji-why-not-found = 見つかりません
emoji-why-invalid = 無効な画像
emoji-why-too-large = 画像が大きすぎます
emoji-why-no-cache = キャッシュディレクトリがありません
emoji-why-bad-url = 無効な絵文字URL
emoji-why-integrity = 画像の整合性チェックに失敗しました
wallpaper-blur = ぼかし
wallpaper-brightness = 明るさ

react-by-1 = { $a }がリアクション
react-by-2 = { $a }、{ $b }がリアクション
react-by-3 = { $a }、{ $b }、{ $c }がリアクション
react-by-more = { $count ->
   *[other] { $a }、{ $b }、{ $c }ほか{ $count }人がリアクション
}
react-details = 右クリックで詳細を表示

jump-present = 最新へ移動
jump-new = { $count ->
   *[other] 新着メッセージ{ $count }件
}
jump-new-many = 新着メッセージ99件以上
share-choose-chat = 転送先のチャットを選択
