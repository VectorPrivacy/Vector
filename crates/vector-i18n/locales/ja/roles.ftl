### ja: machine-drafted, awaiting review by native speakers.

roles-section-role-list = ロール一覧
    .keys = ロール 一覧 順序 順位 作成 権限 roles role list order rank create permissions
roles-section-everyone-permissions = 権限
    .keys = 全員 ロール 権限 BAN キック 管理 everyone role permissions ban kick manage
roles-section-role-display = 表示
    .keys = ロール 名前 色 カラー アクセス チャンネル 範囲 role name colour color access channel scope
roles-section-role-permissions = 権限
    .keys = ロール 権限 BAN キック 管理 role permissions ban kick manage
roles-section-role-members = メンバー
    .keys = ロール メンバー 保持者 割り当て 付与 role members holders assign give

roles-perm-manage-community = コミュニティの管理
    .desc = コミュニティの名前、アイコン、説明を変更できます。
roles-perm-manage-channels = チャンネルの管理
    .desc = チャンネルの作成、名前変更、削除ができます。
roles-perm-manage-roles = ロールの管理
    .desc = 自分より下位のロールを作成・編集し、メンバーに付与できます。
roles-perm-create-invites = 招待の作成
    .desc = 招待リンクの作成や、直接の招待ができます。
roles-perm-view-audit-log = 監査ログの表示
    .desc = モデレーションと管理操作の記録を確認できます。
roles-perm-kick = メンバーをキック
    .desc = 自分より下位のメンバーを退出させられます。キックされたメンバーは再参加できます。
roles-perm-ban = メンバーをBAN
    .desc = 自分より下位のメンバーを追放し、発言を封じて完全に締め出せます。
roles-perm-manage-messages = メッセージの管理
    .desc = 自分より下位のメンバーのメッセージを非表示にできます。
roles-perm-pin = メッセージのピン留め
    .desc = メッセージをチャンネルにピン留めして、全員に見せられます。
roles-perm-timeout = メンバーをタイムアウト
    .desc = 自分より下位のメンバーを一定時間発言できなくできます。
roles-perm-manage-nicknames = ニックネームの管理
    .desc = 自分より下位のメンバーのニックネームを変更できます。
roles-perm-view-channels = チャンネルの表示
    .desc = チャンネルを表示し、投稿を読めます。
roles-perm-send = メッセージの送信
    .desc = チャンネルに投稿できます。
roles-perm-threads = スレッドで送信
    .desc = スレッドで返信できます。
roles-perm-attach = ファイルの添付
    .desc = 画像、動画、ファイルを共有できます。
roles-perm-react = リアクションの追加
    .desc = メッセージにリアクションできます。
roles-perm-history = メッセージ履歴の閲覧
    .desc = チャンネルが見えるようになる前の投稿を読めます。
roles-perm-connect = 接続
    .desc = 通話に参加できます。
roles-perm-speak = 発言
    .desc = 通話で話せます。
roles-perm-video = ビデオ
    .desc = 通話でカメラや画面を共有できます。
roles-perm-priority = 優先スピーカー
    .desc = 話している間、他の人より優先して聞こえます。
roles-perm-mute = メンバーをミュート
    .desc = 通話中、自分より下位のメンバーをミュートできます。
roles-perm-deafen = メンバーをスピーカーミュート
    .desc = 通話中、自分より下位のメンバーをスピーカーミュートできます。
roles-perm-move = メンバーを移動
    .desc = 自分より下位のメンバーを通話間で移動できます。
roles-perm-mention-everyone = @everyoneのメンション
    .desc = 全員に一度に通知したり、任意のロールをメンションしたりできます。
roles-perm-change-nickname = ニックネームの変更
    .desc = このコミュニティで使う名前を選べます。

roles-group-community = コミュニティ
roles-group-moderation = モデレーション
roles-group-channels = チャンネル
roles-group-voice = ボイス
roles-group-chat = チャット

roles-title = ロール
roles-loading = 読み込み中...
roles-private-channel = プライベートチャンネル
roles-owner = オーナー
roles-none = ロールはまだありません。作成して、メンバーに権限を付与しましょう。
roles-unnamed = 名前のないロール
roles-held = { $count }人のメンバー
roles-held-everyone = 全メンバー
roles-upgrade-title = 新しいロールが利用できます
roles-upgrade-text = @everyone、チャンネルとボイスの権限、削除できるロールが追加されます。すべてのロールは引き継がれ、プライベートチャンネルの閲覧権限も維持されます。
roles-upgrade = 切り替え
roles-create = ロールを作成
roles-lede = メンバーは、持っているすべてのロールの権限を得ます。ロールは自分より下位のロールのみ管理できるため、順序が重要です。ドラッグして並べ替えてください。
roles-count = { $max ->
   *[other] ロール{ $count } / { $max }件
}

roles-back = すべてのロール
roles-everyone-lede = ロールを持つ前に、すべてのメンバーが持っている権限です。ロールで追加はできますが、取り除くことはできません。
roles-custom-colour = カスタムカラー
roles-preview-unnamed = 新しいロール
roles-new = 新しいロール
roles-read-only = このロールはあなたのロール以上の順位にあるため、表示のみで変更できません。
roles-name = ロール名
roles-colour = ロールの色
roles-display-separately = メンバーを別枠で表示
    .desc = メンバーリストで、このロール名の下にメンバーを並べます。
roles-mentionable = 誰でもこのロールをメンションできるようにする
    .desc = オフの場合、@everyoneをメンションできるメンバーだけが通知できます。
roles-access = アクセス
roles-access-every-channel = すべてのチャンネル
roles-access-only = #{ $channel }のみ
roles-access-hint = プライベートチャンネルに限定したロールは、そのチャンネルのアクセスリストになります。持っている人だけがそこを読めます。ロールの作成後は変更できません。
roles-access-scoped = #{ $channel }のみ。このロールを持つ人がそのチャンネルを読めます。
roles-access-everywhere = すべてのチャンネル
roles-permissions-lede = 自分が持っている権限のみオンにできます。
roles-all-hold = 全員がすでにこのロールを持っています。
roles-no-matches = 一致なし
roles-cancel = キャンセル
roles-adding = 追加中...
roles-add = 追加
roles-add-count = { $count }人を追加
roles-nobody = このロールを持つ人はまだいません。
roles-remove = ロールから外す
roles-members = メンバー
roles-add-members = メンバーを追加
roles-delete = ロールを削除

roles-new-name = 新しいロール
roles-this-role = このロール
roles-delete-title = ロールを削除
roles-delete-text = { $holders ->
    [0] { $name }を削除しますか？この操作は元に戻せません。
    [one] { $name }を削除しますか？このロールを持つメンバーは、その権限を失います。この操作は元に戻せません。
   *[other] { $name }を削除しますか？このロールを持つ{ $holders }人のメンバーは、その権限を失います。この操作は元に戻せません。
}
roles-switch-title = 新しいロールに切り替え
roles-switch-text = @everyone、チャンネル権限、ロールの削除が追加されます。すべてのロールは引き継がれます。古いVectorを使っているメンバーは、切り替え前のロールのままで、アップデートするまで以降の変更は反映されません。
roles-switch = 切り替え
roles-name-required = ロールには名前が必要です
roles-change-failed = ロールを変更できませんでした
roles-holders-failed = このロールを持つ人を変更できませんでした
