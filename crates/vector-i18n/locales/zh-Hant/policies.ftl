### zh-Hant: machine-drafted, awaiting review by native speakers.

policies-relaxed = 寬鬆
    .desc = 同一則訊息要符合兩次才會觸發，判定標準較寬。
policies-balanced = 平衡
    .desc = 符合一次就會觸發，採用範本原本的判定標準。
policies-strict = 嚴格
    .desc = 符合一次就會觸發，判定結果必須更有把握。
policies-sensitivity = 靈敏度
policies-sensitivity-intro = 靈敏度決定條件有多容易觸發，以及判定結果要多有把握。
policies-sensitivity-relaxed = 寬鬆：同一則訊息要符合兩次，判定標準較寬。
policies-sensitivity-balanced = 平衡：符合一次即可，採用範本原本的判定標準。
policies-sensitivity-strict = 嚴格：符合一次即可，但判定結果必須更有把握。

policies-not-ready = 這個規則還沒準備好。
policies-no-rules = 請先新增至少一個條件，再預覽。
policies-no-domains = 有一個條件沒有填入任何網域。
policies-no-words = 有一個條件沒有填入任何字詞。
policies-invalid = 這個規則無效。
policies-save-failed = 無法儲存規則

policies-builtin = Vector 內建
policies-builtin-running = 正在留意大量帳號突襲 · 執行中
policies-builtin-replaced = 已改用下方你自己的版本。
policies-inspect = 查看條件
policies-active = { $count } 個條件 · 已啟用
policies-paused = { $count } 個條件 · 已暫停
policies-not-running = 未執行：{ $reason }
policies-not-running-invalid = 未執行：規則無效

policies-templates = 從範本開始
policies-catches = 會抓到：{ $example }
policies-after-another = 只有在其他條件觸發後才會生效
policies-no-channels = 這個社群沒有頻道。
policies-loading-channels = 正在載入頻道…
policies-words-placeholder = 每行一個字詞
policies-spoiler-placeholder = 防雷過濾

policies-preview-failed = 還沒準備好：{ $reason }
policies-preview-head = 如果過去 7 天就啟用這個規則，會標記 <b>{ $count }</b> 位成員，涉及 <b>{ $cited }</b> 則訊息。
policies-preview-nothing = 已檢查 { $count } 則訊息，沒有任何一則觸發這個條件。通常是好事，但也表示預覽看不出條件有沒有效。可以換成你確定有人用過的字詞試試。
policies-shielded-name = { $name }（{ $count } 則訊息）
policies-shielded = 有 { $count } 位信任的成員也符合這個條件，只是因為平常信譽良好才沒被標記：{ $names }。如果這個條件是用來防突襲，它現在連一般對話也抓到了。
policies-unchecked = 這裡沒有檢查：{ $rules }
policies-suspected = { $score } · 疑似
policies-provable = { $score } · 證據確鑿
policies-checking = 正在檢查實際的訊息記錄…
policies-preview = 用實際訊息記錄預覽
policies-enable = 啟用這個規則
policies-preview-first = 啟用前先預覽
