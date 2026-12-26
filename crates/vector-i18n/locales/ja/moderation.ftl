### ja: machine-drafted, awaiting review by native speakers.

moderation-title = モデレーション
moderation-unnamed = コミュニティ
moderation-epoch = 鍵の世代：{ $epoch }
moderation-close = 閉じる
moderation-tab-members = メンバー
moderation-tab-policies = モデレーションルール
moderation-search = メンバーを検索…

moderation-ago-unknown = 不明
moderation-ago-seconds = { $count }秒
moderation-ago-minutes = { $count }分
moderation-ago-hours = { $count }時間
moderation-ago-days = { $count }日
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }年

moderation-raid = レイドの疑い：{ $count }件のアカウントを検出しました。
moderation-raid-cohort = { $count }件が「{ $sample }」と投稿しました。
moderation-raid-burst = { $count }件が{ $span }のうちに続けて参加しました。
moderation-raid-unticked = 最初からチェックが外れていて、このまま進めると削除されます。
moderation-publishing = 送信中です。終わるまでこの画面を開いたままにしてください。

moderation-stat-members = メンバー
moderation-stat-trusted = 信頼済み
moderation-stat-staff = スタッフ
moderation-stat-flagged = 要注意

moderation-filter-all = すべて
moderation-filter-removing = 削除する人
moderation-filter-staying = 残す人
moderation-kept-note = 最初は全員が残る設定です。チェックを外した人は、次に鍵を更新したときに締め出されます。
moderation-no-match = 該当するメンバーはいません。
moderation-protected = 保護対象
moderation-badge-owner = オーナー
moderation-badge-you = あなた
moderation-badge-staff = スタッフ
moderation-badge-regular = 常連
moderation-badge-check = 要確認
moderation-meta-here = 参加から<b>{ $age }</b>
moderation-meta-age-unknown = 参加時期不明
moderation-meta-messages = <b>{ $count }</b>件
moderation-meta-distinct = 重複を除いて<b>{ $count }</b>件
moderation-meta-via = { $label }から参加

moderation-staying = <b>{ $count }</b>人を残す
moderation-removing = <b>{ $count }</b>人を削除
moderation-banlist = BANリスト { $count }/{ $max }
moderation-revoke = 招待リンク{ $count }件を無効にする
moderation-no-invites = 招待リンクなし
moderation-remove-rotate = { $count }人を削除して鍵を更新
moderation-rotate = 鍵を更新
moderation-ban-rotate-count = { $count }人をBANして鍵を更新
moderation-ban-rotate = BANして鍵を更新
moderation-banlist-full = BANリストの上限は{ $max }人で、空きはあと{ $room }人分です。代わりに、人数に上限のない鍵の更新を使ってください。

moderation-revoke-title = すべての招待リンクを無効にする
moderation-revoke-text = 公開中の招待リンク{ $count }件をすべて無効にしますか？リンクを持っている人は参加できなくなります。今いるメンバーには影響しません。
moderation-remove-title = メンバーを削除して鍵を更新
moderation-remove-text = { $count }人をコミュニティから削除し、残りの{ $kept }人だけに新しい鍵を渡します。削除された人は全員のメンバー一覧から消え、コミュニティを見られなくなりますが、BANはされません。
moderation-remove-slow = 削除は1人ずつ送信するため、{ $count }人だと時間がかかります。
moderation-rotate-title = 鍵を更新
moderation-rotate-text = 今コミュニティにいる全員に新しい鍵を渡します。招待リンクは流出したけれど、メンバーに怪しい人はいない、というときに使ってください。
moderation-links-live = まだ有効な招待リンクが{ $count }件あります。リンクを持っている人は、このあとすぐに再参加できてしまいます。先に無効にしてください。
moderation-ban-title = BANして鍵を更新
moderation-ban-text = { $count }人をBANし、残るメンバーの鍵を更新します。対象の人はBANリストに追加され、ロールをすべて失い、BANが解除されるまで再参加できません。

moderation-revoking = 招待リンクを無効にしています…
moderation-revoked = 招待リンク{ $count }件を無効にしました
moderation-revoked-some = { $count }件を無効にしました。{ $failed }件は無効にできませんでした
moderation-revoke-failed = 無効にできませんでした
moderation-banning = { $count }人をBANしています…
moderation-removing-progress = 削除中 { $done }/{ $total }
moderation-removing-percent = { $percent }%：終わるまでこの画面を開いたままにしてください。
moderation-rotating = 鍵を更新中…
moderation-banned = { $count }人をBANし、鍵を更新しました。
moderation-removed = { $count }人を削除し、鍵を更新しました。
moderation-removed-refused = { $count }人を削除し、鍵を更新しました。{ $refused }人は削除できませんでした。
moderation-rotated = 鍵を更新しました。
moderation-ban-failed = BANできませんでした
moderation-ban-unrotated = BANはしましたが、鍵を更新できていません
moderation-ban-unrotated-text = { $count }人をBANしたので、投稿はできなくなりました。ただし今の鍵をまだ持っているため、鍵を更新するまではメッセージを読めてしまいます。「鍵を更新」を実行してください。
moderation-remove-failed = 削除を最後まで終えられませんでした
moderation-no-data = モデレーションのデータはありません。
