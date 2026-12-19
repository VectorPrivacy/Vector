### zh-Hant: machine-drafted, awaiting review by native speakers.

invite-label-title = 為此連結加上標籤
invite-label-text = 選填。標籤可讓你看出大家是透過哪個連結加入的（例如「Reddit」、「Twitter」）。留空即可略過。
invite-label-create = 建立連結
invite-label-placeholder = 標籤（選填）

## Progress

invite-creating = 正在建立連結…
invite-revoking = 正在撤銷…
invite-privatizing = 正在將社群設為私密
invite-privatized = 社群現已設為私密
invite-privatize-failed = 無法設為私密

## Making a community public or private through its links

invite-public-title = 要將社群設為公開嗎？
invite-public-text = 建立邀請連結後，此社群將變為<b>公開</b>：任何持有連結的人都能加入。之後只要撤銷所有連結，即可再次設為私密。
invite-public-confirm = 設為公開
invite-private-title = 要將社群設為私密嗎？
invite-private-text = 撤銷最後一個邀請連結後，此社群會再次變為<b>私密</b>。這可能需要幾秒鐘。
invite-private-confirm = 設為私密

## Inviting people directly

invite-sending = { $count ->
   *[other] 正在邀請 { $count } 人…
}
invite-sent = { $count ->
   *[other] 已邀請 { $count } 人！
}
invite-partial = 已邀請 { $ok } 人，{ $failed } 人失敗。

## A community link's visibility tag. Shown in capitals.

invite-public = 公開
invite-private = 私密

## The invite screen

invite-public-tip = 任何持有連結的人都能加入
invite-private-tip = 僅限受邀者，沒有公開連結
invite-view-others = { $count ->
   *[other] 查看另外 { $count } 個邀請
}
invite-member-links = { $count ->
   *[other] { $name } 有 { $count } 個有效的邀請連結
}
invite-none-yet = 還沒有有效的連結。建立一個即可開始邀請。
invite-none-own = 你還沒有自己的連結。建立一個即可開始邀請。
invite-links-title = 邀請連結
invite-links-text = 任何持有連結的人都能加入。撤銷所有連結即可再次設為私密。
invite-link-unlabelled = 邀請 · { $tail }
invite-link-joins = { $count ->
   *[other] 已有 { $count } 位成員透過此連結加入
}
invite-copy-link = 複製連結
invite-revoke-link = 撤銷連結
invite-creating-short = 建立中…
invite-create-link = 建立邀請連結
invite-title = 邀請加入 { $name }
invite-lead = 邀請大家加入你的社群。
invite-direct-title = 直接邀請
invite-direct-text = 選擇要邀請的聯絡人，或貼上 npub 來新增新朋友。
invite-send = 邀請 { $count } 人
invite-done = 完成
