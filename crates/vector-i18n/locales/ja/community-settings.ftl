### ja: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = 概要
community-settings-page-relays = リレー
community-settings-page-roles = ロール
community-settings-page-bans = BAN
community-settings-page-audit = 監査ログ

community-settings-section-identity = アイコンと名前
    .keys = アイコン アバター ロゴ 画像 名前 タイトル 名称変更 icon avatar logo picture image name rename
community-settings-section-banner = バナー
    .keys = バナー カバー ヘッダー 背景 画像 banner cover header background image
community-settings-section-description = 説明
    .keys = 説明 概要 紹介 プロフィール description about bio
community-settings-section-system-messages = システムメッセージ
    .keys = システムメッセージ 参加 退出 ようこそ 歓迎 チャンネル system messages join leave welcome
community-settings-section-landing-channel = 最初に開くチャンネル
    .keys = 最初のチャンネル 開始 新規メンバー ルール 歓迎 認証 オンボーディング landing channel start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = ホスト用リレー
    .keys = リレー サーバー ホスティング ネットワーク relays servers hosting network nostr
community-settings-section-voice-relays = ボイスリレー
    .keys = ボイスリレー 音声リレー 通話 音声 voice relays iroh calls audio
community-settings-section-ban-list = BANされたメンバー
    .keys = BAN 追放 BAN解除 ブロック 削除 bans banned unban blocked removed
community-settings-section-audit-list = 監査ログ
    .keys = 監査ログ 履歴 変更 操作 誰が いつ 記録 audit log history changes actions

community-settings-relay-invalid = リレーのアドレスではありません。
community-settings-relay-scheme = wss://で始まるアドレスを入力してください。.onionまたは.i2pのアドレスにはws://も使えます。
community-settings-relay-listed = このリレーはすでに追加されています。
community-settings-voice-relay-scheme = ボイスリレーにはhttps://で始まるアドレスを入力してください。
community-settings-voice-relays-max = ボイスリレーは最大{ $count }件です。

community-settings-new = 新規
community-settings-add-banner = バナーを追加
community-settings-no-banner = バナーなし
community-settings-change-icon = アイコンを変更
community-settings-change-banner = バナーを変更
community-settings-remove = 削除
community-settings-remove-banner = バナーを削除
community-settings-name = コミュニティ名
community-settings-icon-hint = アイコンはコミュニティレールと招待に表示されます。正方形の画像がおすすめです。
community-settings-description-hint = どんなコミュニティかを紹介しましょう
community-settings-system-messages = 参加・退出メッセージ
community-settings-system-messages-hint = プライベートチャンネルに送る場合は、そのチャンネルを読めるメンバーだけに表示されます。
community-settings-landing = 新規メンバーが最初に見る場所
community-settings-landing-hint = 参加後、別のチャンネルを選ぶまで、このチャンネルが最初に開きます。
community-settings-landing-first = 読める最初のチャンネル
community-settings-system-messages-off = オフ

community-settings-auth-tip = AUTHとは？
community-settings-add = 追加
community-settings-no-relays = このコミュニティにはリレーが登録されていません。
community-settings-iroh-relays = n0が運営するirohの公開リレーを使用しています。
community-settings-learn-more = 詳しく見る
community-settings-relays-lede = このコミュニティのメッセージ、チャンネル、メンバー一覧は、すべてエンドツーエンドで暗号化されて、これらのリレーに保存されます。
community-settings-relays-hint = 移行の前に、新しいリレーを確認し、このコミュニティの全履歴をコピーします。移行先は、古いリレーからメンバーに伝わります。
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = ボイスチャンネルは、エンドツーエンドで暗号化されて、これらのリレーを経由します。各リレーには、通話参加者の接続元がわかります。

community-settings-no-matches = 見つかりませんでした。
community-settings-no-bans = このコミュニティでBANされている人はいません。
community-settings-select-all = すべて選択（{ $count }）
community-settings-deselect-all = すべて選択解除（{ $count }）
community-settings-select-matches = 検索結果をすべて選択（{ $count }）
community-settings-deselect-matches = 検索結果の選択を解除（{ $count }）
community-settings-bans-lede = BANされたメンバーは、BANが解除されるまで、このコミュニティのどこでも発言できず、再参加もできません。
community-settings-bans-count = { $count } / { $max }
community-settings-unban-all = すべてのBANを解除
community-settings-unban = { $count }人のBANを解除
community-settings-unbanning = { $count }人のBANを解除中…
community-settings-selected = { $count }人を選択中
community-settings-clear = 選択を解除

community-settings-audit-reading = このコミュニティの履歴を読み込み中…
community-settings-audit-empty = まだ記録はありません。
community-settings-show-more = もっと見る
community-settings-audit-compacted = この端末にない古い鍵で暗号化された履歴は、一部読み込めません。
community-settings-sync-report = 同期レポート
community-settings-refresh = 更新
community-settings-audit-lede = このコミュニティに加えられたすべての変更の記録です。変更した人の署名が付いています。

community-settings-saving-progress = 保存中{ $percent }%
community-settings-saving = 保存中…
community-settings-save-before-closing = 閉じる前に、変更を保存するかリセットしてください
community-settings-unsaved = 保存されていない変更があります
community-settings-reset = リセット
community-settings-save = 変更を保存

community-settings-unnamed = コミュニティ

community-settings-report-reading = コミュニティの設定情報を読み込み中…
community-settings-report-flagged = 確認が必要
community-settings-report-full = レポート全文
community-settings-report-lede = この端末から見たコミュニティの状態です。含まれるのはバージョンと短いIDだけなので、共有しても安全です。
community-settings-report-close = 閉じる
community-settings-report-copy = レポートをコピー

community-settings-not-deleted = 削除しませんでした
community-settings-not-deleted-text = 名前が一致しなかったため、何も変更していません。
community-settings-delete-failed = 削除できませんでした
community-settings-leave-failed = 退出できませんでした

community-settings-auth-title = このリレーはAUTHを使用しています
community-settings-auth-text = AUTHリレーは、接続するすべてのアプリにNostrの鍵でのログインを求めます。Vectorはこのアカウントでログインするため、接続のたびに、npubとこのコミュニティのつながりがリレーに知られる可能性があります。AUTHがなければ、リレーにはConcordの匿名の鍵しか見えません。

    より高速な接続とプライバシーのために、AUTHのないリレーを使用してください。
community-settings-relays-max = リレーは最大{ $max }件です。
community-settings-relays-checking = 新しいリレーを確認中
community-settings-relay-refused = このリレーではコミュニティをホストできません
community-settings-relay-cant-hold = { $relay }ではこのコミュニティをホストできません。
community-settings-move-title = コミュニティを移行する前に
community-settings-move-text = { $cautions }<br><br>それでも移行しますか？
community-settings-move-anyway = このまま移行
community-settings-moving = 新しいリレーへ移行中
community-settings-moved = メンバー全員が、自動的に新しいリレーへ移ります
community-settings-moved-gaps = 移行しましたが、一部欠けがあります
community-settings-unban-failed = BANを解除できませんでした
community-settings-report-copied = 同期レポートをコピーしました
community-settings-report-unread = 同期レポートを読み込めませんでした。
community-settings-audit-unread = 監査ログを読み込めませんでした。

community-settings-caution-throttled = { $relays }にテストデータを短時間に続けて送ったところ、処理が制限されました。こうしたリレーを使うと、混雑時に投稿が失われたり、同期がずれたりすることがあります。
community-settings-caution-tor = { $relays }にはTor経由でしか接続できません。Vectorを標準の接続またはI2Pで使っているメンバーは接続できません。
community-settings-caution-tor-last = { $relays }にはTor経由でしか接続できません。Vectorを標準の接続またはI2Pで使っているメンバーは、ほかにリレーがないため、このコミュニティを利用できなくなります。
community-settings-caution-i2p = { $relays }にはI2P経由でしか接続できません。Vectorを標準の接続またはTorで使っているメンバーは接続できません。
community-settings-caution-i2p-last = { $relays }にはI2P経由でしか接続できません。Vectorを標準の接続またはTorで使っているメンバーは、ほかにリレーがないため、このコミュニティを利用できなくなります。

community-art-upload-stopped = アップロードが途中で止まりました
community-art-icon-failed = アイコンを更新できませんでした
community-art-pick-icon = コミュニティのアイコンを選択
community-art-pick-image = 画像を選択
community-art-unreadable = この画像を読み込めませんでした
