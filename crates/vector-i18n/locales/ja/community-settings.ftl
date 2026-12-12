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
community-settings-section-landing-channel = 最初のチャンネル
    .keys = 最初のチャンネル 開始 新規メンバー ルール 歓迎 認証 オンボーディング landing channel start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = ホスティングリレー
    .keys = リレー サーバー ホスティング ネットワーク relays servers hosting network nostr
community-settings-section-voice-relays = 音声リレー
    .keys = 音声リレー 通話 音声 voice relays iroh calls audio
community-settings-section-ban-list = BANされたメンバー
    .keys = BAN 追放 BAN解除 ブロック 削除 bans banned unban blocked removed
community-settings-section-audit-list = 監査ログ
    .keys = 監査ログ 履歴 変更 操作 誰が いつ 記録 audit log history changes actions

community-settings-relay-invalid = リレーのアドレスではありません。
community-settings-relay-scheme = wss://を使用してください。.onionまたは.i2pのアドレスにはws://も使えます。
community-settings-relay-listed = このリレーはすでにリストにあります。
community-settings-voice-relay-scheme = 音声リレーはhttps://のアドレスです。
community-settings-voice-relays-max = 音声リレーは最大{ $count }件です。

community-settings-new = 新規
community-settings-add-banner = バナーを追加
community-settings-no-banner = バナーなし
community-settings-change-icon = アイコンを変更
community-settings-change-banner = バナーを変更
community-settings-remove = 削除
community-settings-remove-banner = バナーを削除
community-settings-name = コミュニティ名
community-settings-icon-hint = アイコンはレールと、すべての招待の横に表示されます。正方形の画像が最適です。
community-settings-description-hint = このコミュニティについて
community-settings-system-messages = 参加・退出メッセージ
community-settings-system-messages-hint = プライベートチャンネルでは、読めるメンバーにのみ表示されます。
community-settings-landing = 新しいメンバーの開始位置
community-settings-landing-hint = 参加後、別のチャンネルを選ぶまで、最初にこのチャンネルが開きます。
community-settings-landing-first = 読める最初のチャンネル
community-settings-system-messages-off = オフ

community-settings-auth-tip = AUTHとは
community-settings-add = 追加
community-settings-no-relays = このコミュニティのリレーは記録されていません。
community-settings-iroh-relays = n0が運営するirohの公開リレーを使用しています。
community-settings-learn-more = 詳しく見る
community-settings-relays-lede = このコミュニティのすべてのメッセージ、チャンネル、メンバーリストは、これらのリレーにエンドツーエンド暗号化されて保存されます。
community-settings-relays-hint = 新しいリレーは、誰かが移動する前に確認され、このコミュニティの全履歴が渡されます。古いリレーは、全員の移動先をメンバーに伝えます。
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = ボイスチャンネルは、エンドツーエンド暗号化されたこれらのリレーを通じて接続します。各リレーには、通話参加者の接続元が見えます。

community-settings-no-matches = 一致なし
community-settings-no-bans = このコミュニティでBANされている人はいません。
community-settings-select-all = すべて選択（{ $count }）
community-settings-deselect-all = すべて選択解除（{ $count }）
community-settings-select-matches = 一致を選択（{ $count }）
community-settings-deselect-matches = 一致を選択解除（{ $count }）
community-settings-bans-lede = BANされたメンバーは、このコミュニティ全体で発言できなくなり、BANが解除されるまで再参加できません。
community-settings-bans-count = { $count } / { $max }
community-settings-unban-all = すべてのBANを解除
community-settings-unban = { $count }人のBANを解除
community-settings-unbanning = { $count }人のBANを解除中...
community-settings-selected = { $count }人のメンバーを選択中
community-settings-clear = クリア

community-settings-audit-reading = このコミュニティの履歴を読み込み中…
community-settings-audit-empty = まだ何も起きていません。
community-settings-show-more = もっと見る
community-settings-audit-compacted = このデバイスが関わっていない鍵のローテーション以前の履歴の一部は、読み戻せません。
community-settings-sync-report = 同期レポート
community-settings-refresh = 更新
community-settings-audit-lede = このコミュニティへのすべての変更を、実行した人の署名付きで記録します。

community-settings-saving-progress = 保存中 { $percent }%
community-settings-saving = 保存中...
community-settings-save-before-closing = 閉じる前に変更を保存またはリセットしてください
community-settings-unsaved = 保存されていない変更があります
community-settings-reset = リセット
community-settings-save = 変更を保存

community-settings-unnamed = コミュニティ

community-settings-report-reading = コントロールプレーンを読み込み中…
community-settings-report-flagged = 要確認
community-settings-report-full = 完全なレポート
community-settings-report-lede = このデバイスがコミュニティをどう読み取っているかを示します。バージョンと短いIDのみで、共有しても安全です。
community-settings-report-close = 閉じる
community-settings-report-copy = レポートをコピー

community-settings-not-deleted = 削除されませんでした
community-settings-not-deleted-text = 名前が一致しなかったため、何も変更されていません。
community-settings-delete-failed = 削除に失敗しました
community-settings-leave-failed = 退出に失敗しました

community-settings-auth-title = このリレーはAUTHを使用します
community-settings-auth-text = AUTHリレーは、すべてのアプリにNostr鍵でのサインインを求めます。Vectorはあなたとしてサインインするため、接続するたびに、リレーがあなたのnpubとこのコミュニティを結び付けられます。AUTHがなければ、リレーはConcordの匿名鍵を通じてのみこのコミュニティを認識します。

    より高速な接続とプライバシーのために、AUTHのないリレーを使用してください。
community-settings-relays-max = リレーは最大{ $max }件です。
community-settings-relays-checking = 新しいリレーを確認中
community-settings-relay-refused = このリレーはコミュニティをホストできません
community-settings-relay-cant-hold = { $relay }はこのコミュニティを保持できません。
community-settings-move-title = コミュニティを移動する前に
community-settings-move-text = { $cautions }<br><br>それでも移動しますか？
community-settings-move-anyway = そのまま移動
community-settings-moving = 新しいリレーへ移動中
community-settings-moved = 全員が新しいリレーへコミュニティについていきます
community-settings-moved-gaps = 移動しましたが、一部欠けがあります
community-settings-unban-failed = BAN解除に失敗しました
community-settings-report-copied = 同期レポートをコピーしました
community-settings-report-unread = レポートを読み込めませんでした。
community-settings-audit-unread = 監査ログを読み込めませんでした。

community-settings-caution-throttled = { $relays }は、短時間に送ったテストイベントの処理を遅くしました。レート制限のあるリレー上のコミュニティは、混雑時に投稿が失われたり同期が外れたりすることがあります。
community-settings-caution-tor = { $relays }にはTor経由でしか接続できません。標準またはI2PでVectorを使っているメンバーは接続できません。
community-settings-caution-tor-last = { $relays }にはTor経由でしか接続できません。標準またはI2PでVectorを使っているメンバーは接続できず、他に残るリレーもないため、このコミュニティを失うことになります。
community-settings-caution-i2p = { $relays }にはI2P経由でしか接続できません。標準またはTorでVectorを使っているメンバーは接続できません。
community-settings-caution-i2p-last = { $relays }にはI2P経由でしか接続できません。標準またはTorでVectorを使っているメンバーは接続できず、他に残るリレーもないため、このコミュニティを失うことになります。

community-art-upload-stopped = アップロードが中断されました
community-art-icon-failed = アイコンを更新できませんでした
community-art-pick-icon = コミュニティのアイコンを選択
community-art-pick-image = 画像を選択
community-art-unreadable = その画像を読み込めませんでした
