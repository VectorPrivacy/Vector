### ja: machine-drafted, awaiting review by native speakers.

command-text-arg = 色を付けるメッセージ
command-message-arg = 前に付ける言葉
command-rainbow = メッセージをレインボーカラーで送信
command-gradient = メッセージの色をある色から別の色へグラデーションさせる
command-gradient-from = 開始色：名前または#hex
command-gradient-to = 終了色：名前または#hex
command-colour = メッセージを単色で送信
command-colour-arg = 色：名前または#hex
command-time = 全員が自分のタイムゾーンで見られる時刻
command-time-arg = “friday 8pm” や “in 2 hours” のように入力
command-face = メッセージに{ $face }を追加
command-coinflip = コインを投げる：表か裏か
command-coinflip-heads = 🪙 コイントス：**表**
command-coinflip-tails = 🪙 コイントス：**裏**

command-arg-too-long = 「{ $name }」が長すぎます（最大1024文字）
command-arg-whole-number = 「{ $name }」は整数にしてください
command-arg-number = 「{ $name }」は数値にしてください
command-arg-bool = 「{ $name }」はtrueまたはfalseにしてください
command-arg-user = 「{ $name }」はユーザー（npub）にしてください
command-arg-choice = 「{ $name }」は次のいずれかにしてください：{ $choices }
command-arg-colour = 「{ $name }」は色の名前または#hexにしてください
command-arg-missing = 必須の引数「{ $name }」がありません
command-unclosed-quote = /{ $command }の引用符が閉じられていません
command-error = /{ $command }：{ $error }

command-loading-bots = { $count ->
   *[other] ボット{ $count }個を読み込み中…
}
command-finding-bots = ボットを探しています…
command-recent = 最近使用
command-checking-updates = アップデートを確認中
command-using = <bot>{ $bot }</bot>で<b>{ $command }</b>を使用中
