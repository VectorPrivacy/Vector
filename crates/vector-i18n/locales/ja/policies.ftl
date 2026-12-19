### ja: machine-drafted, awaiting review by native speakers.

policies-relaxed = ゆるめ
    .desc = 1通のメッセージで2回ヒットしたときのみ反応します。信頼度は低めです。
policies-balanced = 標準
    .desc = 1回のヒットで反応します。信頼度はこのテンプレート本来の値です。
policies-strict = 厳しめ
    .desc = 1回のヒットで反応します。信頼度は高めです。
policies-sensitivity = 感度
policies-sensitivity-intro = 感度は、ルールが反応する条件と、結果の信頼度を決めます。
policies-sensitivity-relaxed = ゆるめ：1通のメッセージで2回ヒット、信頼度は低め。
policies-sensitivity-balanced = 標準：1回のヒット、テンプレート本来の信頼度。
policies-sensitivity-strict = 厳しめ：1回のヒット、信頼度は高め。

policies-not-ready = このポリシーはまだ準備できていません。
policies-no-rules = プレビューの前に、ルールを1つ以上追加してください。
policies-no-domains = ドメインが空のルールがあります。
policies-no-words = 単語が空のルールがあります。
policies-invalid = このポリシーは無効です。
policies-save-failed = ポリシーを保存できませんでした

policies-builtin = Vectorの初期設定
policies-builtin-running = レイドの波を監視中・実行中
policies-builtin-replaced = 下のあなた自身のバージョンに置き換えられています。
policies-inspect = ルールを見る
policies-active = { $count ->
   *[other] ルール{ $count }件・有効
}
policies-paused = { $count ->
   *[other] ルール{ $count }件・一時停止中
}
policies-not-running = 実行されていません：{ $reason }
policies-not-running-invalid = 実行されていません：無効

policies-templates = テンプレートから開始
policies-catches = 検出例：{ $example }
policies-after-another = 別のルールが発動した後にのみ
policies-no-channels = このコミュニティにはチャンネルがありません。
policies-loading-channels = チャンネルを読み込み中…
policies-words-placeholder = 1行に1単語
policies-spoiler-placeholder = ネタバレフィルター

policies-preview-failed = 準備できていません：{ $reason }
policies-preview-head = 過去7日間では、{ $count ->
   *[other] <b>{ $count }</b>人のメンバー
}にフラグを付け、{ $cited ->
   *[other] <b>{ $cited }</b>件のメッセージ
}を引用していました。
policies-preview-nothing = { $count ->
   *[other] { $count }件のメッセージを確認しましたが、このルールに該当するものはありませんでした。通常は良いことですが、ルールが機能するかどうかはプレビューからは判断できません。誰かが使ったことがわかっている単語を試してみてください。
}
policies-shielded-name = { $count ->
   *[other] { $name }（{ $count }件）
}
policies-shielded = { $count ->
   *[other] 信頼済みメンバー{ $count }人もこのルールに該当しましたが、その実績のみにより対象外となりました：{ $names }。このルールがレイド対策用であれば、普通の会話を拾っています。
}
policies-unchecked = ここでは未確認：{ $rules }
policies-suspected = { $score }・疑い
policies-provable = { $score }・確証あり
policies-checking = 実際の履歴を確認中…
policies-preview = 実際の履歴でプレビュー
policies-enable = このポリシーを有効にする
policies-preview-first = 有効にする前にプレビュー
