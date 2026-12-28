### ja: machine-drafted, awaiting review by native speakers.

day-today = 今日
day-yesterday = 昨日

typing-dm = 入力中…
typing-group = { $count ->
    [1] { $first }が入力中…
    [2] { $first }と{ $second }が入力中…
    [3] { $first }、{ $second }、{ $third }が入力中…
   *[other] 複数の人が入力中…
}
typing-strip = { $count ->
    [1] <b>{ $first }</b>が入力中
    [2] <b>{ $first }</b>と<b>{ $second }</b>が入力中
    [3] <b>{ $first }</b>、<b>{ $second }</b>、<b>{ $third }</b>が入力中
   *[other] { $count }人が入力中
}
doing-recording = <b>{ $name }</b>がボイスメッセージを録音中
doing-recording-short = <b>{ $name }</b>が録音中
doing-sending-file = <b>{ $name }</b>がファイルを送信中
doing-sending-image = <b>{ $name }</b>が画像を送信中
doing-sending-video = <b>{ $name }</b>が動画を送信中
doing-sending-audio = <b>{ $name }</b>が音声ファイルを送信中
doing-sending-voice = <b>{ $name }</b>がボイスメッセージを送信中
doing-and-others = { $said }、ほか{ $count }人が入力中
doing-as-yapping = <b>{ $name }</b>がおしゃべり中
doing-as-scribing = <b>{ $name }</b>が執筆中
doing-as-pondering = <b>{ $name }</b>が熟考中
doing-as-waffling = <b>{ $name }</b>がだらだら語り中
doing-as-spilling-tea = <b>{ $name }</b>が暴露中
doing-as-ranting = <b>{ $name }</b>が熱弁中
doing-as-cooking = <b>{ $name }</b>が仕込み中
doing-as-scheming = <b>{ $name }</b>が悪だくみ中
doing-as-strongly-debating = <b>{ $name }</b>が激論中
doing-as-daydreaming = <b>{ $name }</b>が妄想中
doing-as-overthinking = <b>{ $name }</b>が考えすぎ中
doing-as-typing-with-paws = <b>{ $name }</b>が肉球で入力中
doing-words-typing = 入力中
doing-words-yapping = おしゃべり中
doing-words-scribing = 執筆中
doing-words-pondering = 熟考中
doing-words-waffling = だらだら語り中
doing-words-spilling-tea = 暴露中
doing-words-ranting = 熱弁中
doing-words-cooking = 仕込み中
doing-words-scheming = 悪だくみ中
doing-words-strongly-debating = 激論中
doing-words-daydreaming = 妄想中
doing-words-overthinking = 考えすぎ中
doing-words-typing-with-paws = 肉球で入力中
doing-own-hint = 復讐を計画中
doing-preview-recording = ボイスメッセージを録音中…
doing-preview-file = ファイルを送信中…
doing-preview-image = 画像を送信中…
doing-preview-video = 動画を送信中…
doing-preview-audio = 音声ファイルを送信中…
doing-preview-voice = ボイスメッセージを送信中…

hidden-blocked = ブロックしたメッセージ
hidden-unauthorized = 投稿権限のないユーザー
hidden-no-send = 送信権限のない場所への投稿
hidden-timed-out = タイムアウト中の投稿
hidden-blocked-run = { $count ->
   *[other] ブロックしたメッセージ{ $count }件
}
hidden-hide = { $what } · 隠す

system-left = <b>{ $name }</b>が退出しました
system-joined = <b>{ $name }</b>が参加しました
system-joined-via = <b>{ $name }</b>が{ $link }から参加しました
system-removed = <b>{ $name }</b>がコミュニティから外されました
system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b>が壁紙を変更しました
   *[other] <b>{ $name }</b>が壁紙を{ $count }回変更しました
}
system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b>が壁紙を削除しました
   *[other] <b>{ $name }</b>が壁紙を{ $count }回削除しました
}
system-pins-modified = { $count ->
    [1] <b>{ $name }</b>がピン留めを変更しました
   *[other] <b>{ $name }</b>がピン留めを{ $count }回変更しました
}
system-hide-title = { $count ->
    [1] このシステムメッセージを非表示にしますか？
   *[other] { $count }件のシステムメッセージを非表示にしますか？
}
system-hide-text = コミュニティの全員に対して、システムメッセージを完全に非表示にします。この操作は元に戻せません。
system-timer-set = <b>{ $name }</b>が自動消去タイマーを{ $duration }に設定しました
system-timer-off = <b>{ $name }</b>が自動消去タイマーをオフにしました
system-via-tip = { $name }の招待リンク

compose-lock-blocked = メッセージを送るには、ブロックを解除してください
compose-lock-dissolved = このコミュニティは解散されました。
compose-lock-no-permission = このチャンネルではメッセージを送信できません
compose-lock-key-pending = ここに投稿するための鍵が届くのを待っています
compose-lock-timed-out = { $until }までタイムアウトされています

chat-end-blocked = ブロック中です。この相手からの新しいメッセージは届きません
chat-end-dissolved = このコミュニティはオーナーによって解散されました。
chat-end-dissolved-named = { $name }はオーナーによって解散されました。

wallpaper-remove-title = 壁紙を削除しますか？
wallpaper-remove-text = 壁紙を削除して、デフォルトのテーマに戻します。この変更は、相手と自分の他の端末にも反映されます。
wallpaper-uploading = アップロード中…
wallpaper-uploading-percent = アップロード中… { $percent }%

block-user-title = ユーザーをブロック
block-user-text = このユーザーをブロックしますか？今後、この相手からのDMは届かなくなります。

chat-notify-failed = 通知設定
chat-mute-failed = ミュート

unread-jump-syncing = 同期中…
unread-jump-syncing-percent = 同期中… { $percent }%
unread-jump-unreachable = 最初の未読メッセージに移動できませんでした。

emoji-unavailable-title = 絵文字を表示できません
emoji-unavailable-text = この絵文字を読み込めませんでした。配信元がオフラインか、ファイルが削除された可能性があります。
emoji-unavailable-why = この絵文字を読み込めませんでした（{ $why }）。

block-user-done = ユーザーをブロックしました
unblock-user-done = ブロックを解除しました
unblock-user-title = ブロック解除
unblock-user-text = { $name }のブロックを解除しますか？
request-accept-failed = 承認できませんでした
wallpaper-remove-failed = 壁紙を削除できませんでした
self-destruct-share-failed = 自動消去タイマーは変更されていません
self-destruct-unshared = { $name }の最新のメッセージには、自動消去が設定されていません。相手のアプリがまだタイマーの共有に対応していない可能性があります。
wallpaper-processing = 画像を処理中…
wallpaper-bad-image = この画像は使えません
wallpaper-edit-mode = 編集モードがオンです。
wallpaper-static-title = 壁紙に使えるのは静止画のみです
wallpaper-static-text = Vectorの壁紙は動きません。代わりに、画像の最初のコマを使いました。
wallpaper-hidden-title = 背景の壁紙
wallpaper-hidden-text = 壁紙を設定しました。表示するには、<b>設定 → 表示 → 背景の壁紙</b>をオンにしてください。
wallpaper-not-sent = 壁紙を送信できませんでした

chat-notes = メモ
chat-notes-subtitle = 自分だけの暗号化メモ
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
chat-start-channel-alone = ここがチャンネルの一番最初です。あいさつしてみましょう！👋
chat-start-limited = 履歴はここから始まります。
chat-start-notes = メモはここから始まります。
chat-start-dm = 会話はここから始まります。
unread-jump-lots = 未読の履歴がたくさんあります。続けて読み込みますか？
unread-jump-count = 新着メッセージ{ NUMBER($count) }件以上

request-title = メッセージリクエスト
request-load-pictures = 承認するとメディアとプロフィールが表示されます
request-load = 承認するとメディアが表示されます
request-block = ブロック
request-accept = 承認
emoji-why-cancelled = キャンセルされました
emoji-why-not-found = 見つかりません
emoji-why-invalid = 画像が正しくありません
emoji-why-too-large = 画像が大きすぎます
emoji-why-no-cache = キャッシュ用のフォルダがありません
emoji-why-bad-url = 絵文字のURLが正しくありません
emoji-why-integrity = 画像が破損しているか、改変されています
wallpaper-blur = ぼかし
wallpaper-brightness = 明るさ

react-by-1 = { $a }がリアクション
react-by-2 = { $a }、{ $b }がリアクション
react-by-3 = { $a }、{ $b }、{ $c }がリアクション
react-by-more = { $count ->
   *[other] { $a }、{ $b }、{ $c }ほか{ $count }人がリアクション
}
react-details = 右クリックで詳細を表示

jump-present = 最新のメッセージへ
jump-new = { $count ->
   *[other] 新着メッセージ{ $count }件
}
jump-new-many = 新着メッセージ99件以上
share-choose-chat = 転送先のチャットを選択
