### ja: machine-drafted, awaiting review by native speakers.

policies-relaxed = ゆるめ
    .desc = 1件のメッセージに2回当てはまると反応します。確度は低めです。
policies-balanced = 標準
    .desc = 1回当てはまれば反応します。確度はテンプレートの設定どおりです。
policies-strict = 厳しめ
    .desc = 1回当てはまれば反応します。確度は高めです。
policies-sensitivity = 感度
policies-sensitivity-intro = 感度は、条件がどのくらいで反応するかと、結果の確度を決めます。
policies-sensitivity-relaxed = ゆるめ：1件のメッセージに2回当てはまると反応し、確度は低めです。
policies-sensitivity-balanced = 標準：1回当てはまれば反応し、確度はテンプレートの設定どおりです。
policies-sensitivity-strict = 厳しめ：1回当てはまれば反応し、確度は高めです。

policies-not-ready = このモデレーションルールの設定は、まだ終わっていません。
policies-no-rules = プレビューする前に、条件を1つ以上追加してください。
policies-no-domains = ドメインが入っていない条件があります。
policies-no-words = 単語が入っていない条件があります。
policies-invalid = このモデレーションルールは、設定に誤りがあります。
policies-save-failed = モデレーションルールを保存できませんでした

policies-builtin = Vectorの標準ルール
policies-builtin-running = レイドを監視中 · 動作中
policies-builtin-replaced = 下にある、自分で編集したものに置き換えられています。
policies-inspect = 条件を見る
policies-active = 条件{ $count }件 · 有効
policies-paused = 条件{ $count }件 · 一時停止中
policies-not-running = 動作していません：{ $reason }
policies-not-running-invalid = 動作していません：設定に誤りがあります

policies-templates = テンプレートから作成
policies-catches = 検出例：{ $example }
policies-after-another = 別の条件が反応したあとだけ
policies-no-channels = このコミュニティにはチャンネルがありません。
policies-loading-channels = チャンネルを読み込み中…
policies-words-placeholder = 1行に1つずつ単語を入力
policies-spoiler-placeholder = ネタバレフィルター

policies-preview-failed = 設定が終わっていません：{ $reason }
policies-preview-head = 直近7日間に当てはめると、<b>{ $count }</b>人のメンバーが対象になり、<b>{ $cited }</b>件のメッセージが該当していました。
policies-preview-nothing = { $count }件のメッセージを調べましたが、この条件に当てはまるものはありませんでした。普通はよい結果ですが、条件が正しく動くかどうかもこのプレビューではわかりません。誰かが使ったとわかっている単語で試してみてください。
policies-shielded-name = { $name }（{ $count }件）
policies-shielded = 信頼済みのメンバー{ $count }人もこの条件に当てはまりました。信頼済みなので対象から外れただけです：{ $names }。レイド対策用の条件なら、普通の会話まで拾ってしまっています。
policies-unchecked = ここでは調べていない条件：{ $rules }
policies-suspected = { $score } · 疑いあり
policies-provable = { $score } · 証拠あり
policies-checking = 実際の履歴を確認中…
policies-preview = 実際の履歴でプレビュー
policies-enable = このモデレーションルールを有効にする
policies-preview-first = 有効にする前にプレビュー
