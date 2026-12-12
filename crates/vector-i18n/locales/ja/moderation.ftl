### ja: machine-drafted, awaiting review by native speakers.

moderation-title = モデレーション
moderation-unnamed = コミュニティ
moderation-epoch = エポック { $epoch }
moderation-close = 閉じる
moderation-tab-members = メンバー
moderation-tab-policies = ポリシー
moderation-search = メンバーを検索...

moderation-ago-unknown = 不明
moderation-ago-seconds = { $count }秒
moderation-ago-minutes = { $count }分
moderation-ago-hours = { $count }時間
moderation-ago-days = { $count }日
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }年

moderation-raid = { $count ->
   *[other] レイド：{ $count }件のアカウントにフラグが付いています。
}
moderation-raid-cohort = { $count }件が「{ $sample }」を投稿しました。
moderation-raid-burst = { $count }件が{ $span }以内に参加しました。
moderation-raid-unticked = 最初はチェックが外れており、削除の対象になっています。
moderation-publishing = 公開中です。完了するまでこのまま開いておいてください。

moderation-stat-members = メンバー
moderation-stat-trusted = 信頼済み
moderation-stat-staff = スタッフ
moderation-stat-flagged = フラグ付き

moderation-filter-all = 全員
moderation-filter-removing = 削除
moderation-filter-staying = 残留
moderation-kept-note = 初期状態では全員が残ります。次のローテーションで締め出す人は、チェックを外してください。
moderation-no-match = 一致するメンバーがいません。
moderation-protected = 保護
moderation-badge-owner = オーナー
moderation-badge-you = あなた
moderation-badge-staff = スタッフ
moderation-badge-regular = 常連
moderation-badge-check = 要確認
moderation-meta-here = 参加から<b>{ $age }</b>
moderation-meta-age-unknown = 参加時期不明
moderation-meta-messages = { $count ->
   *[other] <b>{ $count }</b>件
}
moderation-meta-distinct = 異なる内容<b>{ $count }</b>件
moderation-meta-via = { $label }経由

moderation-staying = 残留<b>{ $count }</b>
moderation-removing = 削除<b>{ $count }</b>
moderation-banlist = BANリスト { $count }/{ $max }
moderation-revoke = { $count ->
   *[other] 招待{ $count }件を無効化
}
moderation-no-invites = 招待リンクなし
moderation-remove-rotate = { $count }人を削除してローテーション
moderation-rotate = 鍵をローテーション
moderation-ban-rotate-count = { $count }人をBANしてローテーション
moderation-ban-rotate = BANしてローテーション
moderation-banlist-full = { $room ->
   *[other] BANリストの上限は{ $max }件で、空きは{ $room }件のみです。代わりにローテーションを使ってください。上限はありません。
}

moderation-revoke-title = すべての招待リンクを無効化
moderation-revoke-text = { $count ->
   *[other] 公開招待リンク{ $count }件をすべて停止しますか？リンクを持っている人は参加できなくなります。既存のメンバーには影響しません。
}
moderation-remove-title = メンバーを削除してローテーション
moderation-remove-text = { $count ->
   *[other] コミュニティから{ $count }人のメンバーを削除し、残りの{ $kept }人だけが引き継げる新しいエポックを発行します。削除された人は全員のメンバーリストから外れ、アクセスを失いますが、BANはされません。
}
moderation-remove-slow = 1人ずつ削除を公開するため、{ $count }人では時間がかかります。
moderation-rotate-title = 鍵をローテーション
moderation-rotate-text = 現在コミュニティにいる全員のために新しいエポックを発行します。招待リンクが流出したものの、メンバーはすべて本物である場合に使用してください。
moderation-links-live = { $count ->
   *[other] 招待リンクが{ $count }件まだ有効です。リンクを持っている人は、この直後に再参加できます。先にリンクを無効化してください。
}
moderation-ban-title = BANしてローテーション
moderation-ban-text = { $count ->
   *[other] { $count }人のメンバーをBANし、その周囲で鍵をローテーションします。BANリストに追加され、すべてのロールが外され、BANが解除されるまで再参加できません。
}

moderation-revoking = 招待リンクを無効化中…
moderation-revoked = { $count ->
   *[other] 招待リンク{ $count }件を無効化しました
}
moderation-revoked-some = { $count }件を無効化、{ $failed }件は失敗
moderation-revoke-failed = 無効化できませんでした
moderation-banning = { $count }人をBAN中…
moderation-removing-progress = 削除中 { $done }/{ $total }
moderation-removing-percent = { $percent }% — 完了するまでこのまま開いておいてください。
moderation-rotating = 鍵をローテーション中…
moderation-banned = { $count }人をBANし、ローテーションしました。
moderation-removed = { $count }人を削除し、ローテーションしました。
moderation-removed-refused = { $count }人を削除し、ローテーションしました。{ $refused }件は拒否されました。
moderation-rotated = 鍵をローテーションしました。
moderation-ban-failed = BANできませんでした
moderation-ban-unrotated = BANしましたが、鍵はローテーションされていません
moderation-ban-unrotated-text = { $count ->
   *[other] { $count }件のアカウントをBANしたため、投稿はできません。ただし現在の鍵をまだ持っており、ローテーションが完了するまで読むことはできます。「鍵をローテーション」で完了してください。
}
moderation-remove-failed = 削除を完了できませんでした
moderation-no-data = モデレーションデータはありません。
