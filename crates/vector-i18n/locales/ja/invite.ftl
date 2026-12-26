### ja: machine-drafted, awaiting review by native speakers.

invite-label-title = このリンクにラベルを付ける
invite-label-text = 任意です。ラベルを付けると、どのリンクから参加したかがわかります（例：「Reddit」「Twitter」）。不要なら空欄のままにしてください。
invite-label-create = リンクを作成
invite-label-placeholder = ラベル（任意）

invite-creating = リンクを作成中…
invite-revoking = 無効化中…
invite-privatizing = コミュニティを非公開に変更中
invite-privatized = コミュニティを非公開にしました
invite-privatize-failed = 非公開にできませんでした

invite-public-title = コミュニティを公開しますか？
invite-public-text = 招待リンクを作成すると、このコミュニティは<b>公開</b>になり、リンクを知っている人なら誰でも参加できます。あとからすべてのリンクを無効にすれば、非公開に戻せます。
invite-public-confirm = 公開する
invite-private-title = コミュニティを非公開にしますか？
invite-private-text = 最後の招待リンクを無効にすると、このコミュニティは再び<b>非公開</b>になります。数秒かかることがあります。
invite-private-confirm = 非公開にする

invite-sending = { $count ->
   *[other] { $count }人を招待中…
}
invite-sent = { $count ->
   *[other] { $count }人を招待しました！
}
invite-partial = { $ok }人を招待しました。{ $failed }人は招待できませんでした。

invite-public = 公開
invite-private = 非公開

invite-public-tip = リンクがあれば誰でも参加できます
invite-private-tip = 招待制（公開リンクなし）
invite-view-others = { $count ->
   *[other] 他の招待{ $count }件を表示
}
invite-member-links = { $count ->
   *[other] { $name }の有効な招待リンク：{ $count }件
}
invite-none-yet = 有効なリンクはまだありません。リンクを作成して招待しましょう。
invite-none-own = 自分のリンクはまだありません。リンクを作成して招待しましょう。
invite-links-title = 招待リンク
invite-links-text = リンクがあれば誰でも参加できます。すべてのリンクを無効にすると、非公開に戻ります。
invite-link-unlabelled = 招待 · { $tail }
invite-link-joins = { $count ->
   *[other] このリンクから{ $count }人が参加
}
invite-copy-link = リンクをコピー
invite-revoke-link = リンクを無効にする
invite-creating-short = 作成中…
invite-create-link = 招待リンクを作成
invite-title = { $name }に招待
invite-lead = コミュニティに人を迎えましょう。
invite-direct-title = 直接招待
invite-direct-text = 招待する連絡先を選ぶか、npubを貼り付けて新しい人を追加してください。
invite-send = { $count }人を招待
invite-done = 完了
