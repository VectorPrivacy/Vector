### zh-Hant: machine-drafted, awaiting review by native speakers.

## The two ways to protect local data.

security-pin = PIN
security-password = 密碼
security-pin-desc = 6 位數字，方便又快速。
security-password-desc = 文字密碼，比較安全，但輸入較花時間。
security-continue = 繼續

## Checking the PIN or password you entered.

security-checking-pin = 正在檢查 PIN…
security-checking-password = 正在檢查密碼…
security-incorrect-pin = PIN 不正確，請再試一次。
security-incorrect-password = 密碼不正確，請再試一次。
security-locked-minutes = 錯誤次數太多，請在 { $count } 分鐘後再試。
security-locked-seconds = 錯誤次數太多，請在 { $count } 秒後再試。
security-verify-failed = 無法驗證

## Choosing a new PIN or password

security-pin-rules = 請輸入 6 位數 PIN。
security-password-rules = 請輸入密碼（至少 4 個字元）。
security-password-short = 太短了，至少要 4 個字元。
security-create-pin = 建立 PIN
security-create-password = 建立密碼
security-confirm-pin = 確認 PIN
security-confirm-password = 確認密碼
security-reenter-pin = 請再輸入一次 PIN。
security-reenter-password = 請再輸入一次密碼。
security-mismatch-pin = 兩次輸入的 PIN 不一致，請再試一次。
security-mismatch-password = 兩次輸入的密碼不一致，請再試一次。

## Turning encryption on

security-enable-title = 設定加密
security-enable-text = 選擇如何保護這台裝置上的資料。忘記的話，沒有任何方法可以救回！
security-enabling = 正在啟用加密
security-enabled = 已啟用加密
security-enable-failed = 加密失敗
security-enable-failed-text = 無法啟用加密：{ $error }

## Turning encryption off

security-disable-title = 要停用加密嗎？
security-disable-text = 這會解密這台裝置上的所有資料，並移除 PIN 保護。<br><br><b>你的訊息和金鑰將以明文儲存。</b><br><br>在自己的裝置上可以讓應用程式更快啟動，但裝置遺失或被偷時會比較不安全。
security-disable-enter-pin = 輸入 PIN
security-disable-enter-password = 輸入密碼
security-disable-lead-pin = 輸入 PIN 以關閉本機加密。
security-disable-lead-password = 輸入密碼以關閉本機加密。
security-disabling = 正在停用加密
security-disabled = 已停用加密
security-disable-failed = 解密失敗
security-disable-failed-text = 無法停用加密：{ $error }

## Changing the PIN or password

security-current-pin = 輸入目前的 PIN
security-current-password = 輸入目前的密碼
security-current-lead-pin = 請輸入目前的 PIN 以繼續。
security-current-lead-password = 請輸入目前的密碼以繼續。
security-change-pin = 變更 PIN
security-change-password = 變更密碼
security-change-text = 選擇新的解鎖方式，並設定 PIN 或密碼。
security-changing = 正在變更解鎖方式
security-changed = 已更新解鎖方式
security-change-failed = 無法重新加密
security-change-failed-text = 無法變更 PIN 或密碼：{ $error }

## While data is being encrypted or decrypted

security-preparing = 準備中…
security-phase-decrypting = 正在解密訊息… { $done } / { $total }
security-phase-encrypting = 正在加密訊息… { $done } / { $total }
security-phase-rekeying = 正在重新加密訊息… { $done } / { $total }
security-phase-finalizing = 快完成了…
security-dont-close = 過程中請不要關閉應用程式

## Showing your private keys

security-keys-ask = 要顯示私鑰嗎？
security-keys-title = 你的金鑰
security-keys-enter = 顯示私鑰
security-keys-lead-pin = 輸入 PIN 以顯示金鑰。
security-keys-lead-password = 輸入密碼以顯示金鑰。
security-keys-transfer = 在另一台裝置登入
security-keys-transfer-hint = 想在另一台裝置使用 Vector，請改用<b>{ $button }</b>。這樣更快，而且金鑰離開這台裝置時，別人也無法讀取。
security-keys-warning = 只有在離線備份，或要用於其他 Nostr 應用程式時，才需要顯示金鑰。看到金鑰的人都能讀取你的訊息，並冒用你的身分。
security-keys-proceed = 仍要顯示金鑰
security-keys-lead = 你的金鑰就是你的帳號。拿到金鑰的人都能讀取你的訊息，並以你的身分發言。<b>請抄在紙上妥善保管，絕對不要分享給別人。</b>
security-keys-seed = 助記詞
security-keys-nsec = 私鑰
security-keys-copy = 複製
security-keys-reveal = 點一下顯示
security-keys-done = 完成
security-keys-moving = 要換裝置嗎？改用代碼在新裝置登入
security-export-failed = 匯出失敗

## Why an encryption change or key export was refused

security-migration-running = 已經在變更加密設定了
security-wait-for-change = 請等加密設定變更完成
security-not-enabled = 還沒有啟用本機加密
security-already-enabled = 已經啟用加密了
security-account-changed = 帳號已切換，沒有變更任何內容
security-export-external = 這個帳號使用外部簽署器。你的身分金鑰只存放在簽署器應用程式中，從不在這台裝置上，所以這裡沒有可以匯出的內容。
security-export-account-changed = 帳號已切換，因此沒有匯出任何內容

## Changing how the account is encrypted

security-rekey-starting = 啟動中…
security-rekey-keep-open = 過程中請不要關閉應用程式

## The phone's fingerprint or screen lock as the only credential

security-biometric-offer-title = 要用生物辨識保護嗎？
security-biometric-offer-text = 用指紋、臉部或裝置 PIN 解鎖 Vector，不必另外記 Vector 的 PIN。<br><br>想改用 PIN 或密碼，請選擇「取消」。
security-use-biometrics = 使用生物辨識
security-biometric-warning-title = 繼續之前
security-biometric-warning-text = Vector 會由裝置的螢幕鎖定保護：指紋、臉部或裝置 PIN。<br><br><b>移除手機的螢幕鎖定之前，請先在 Vector 停用本機加密</b>，否則這台裝置將無法讀取已加密的資料，你也必須用金鑰重新登入。<br><br>變更 PIN 或新增指紋則不受影響。
security-biometric-rejected = 生物辨識硬體無法接受這把金鑰，請再試一次
security-biometric-failed = 無法啟用生物辨識
security-switch-credential-title = 改用 PIN 或密碼
security-switch-credential-text = 設定之後用來解鎖 Vector 的 PIN 或密碼。忘記的話，沒有任何方法可以救回！
security-switch-biometric-lead-pin = 輸入目前的 PIN，以改用生物辨識解鎖。
security-switch-biometric-lead-password = 輸入目前的密碼，以改用生物辨識解鎖。
security-now-biometric = 已改用生物辨識解鎖
security-switch-failed = 無法切換
