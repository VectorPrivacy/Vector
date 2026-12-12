### ko: machine-drafted, awaiting review by native speakers.

command-text-arg = 색을 입힐 메시지
command-message-arg = 앞에 붙일 말
command-rainbow = 메시지를 무지개 색으로 보내요
command-gradient = 메시지 색을 한 색에서 다른 색으로 서서히 바꿔요
command-gradient-from = 시작 색: 이름 또는 #hex
command-gradient-to = 끝 색: 이름 또는 #hex
command-colour = 메시지를 한 가지 색으로 보내요
command-colour-arg = 색: 이름 또는 #hex
command-time = 모두에게 각자의 시간대로 보이는 시간
command-time-arg = “friday 8pm”, “in 2 hours” 같은 형식
command-face = 메시지에 { $face } 추가
command-coinflip = 동전 던지기: 앞면 또는 뒷면
command-coinflip-heads = 🪙 동전 던지기: **앞면**
command-coinflip-tails = 🪙 동전 던지기: **뒷면**

command-arg-too-long = "{ $name }" 값이 너무 길어요 (최대 1024자)
command-arg-whole-number = "{ $name }" 값은 정수여야 해요
command-arg-number = "{ $name }" 값은 숫자여야 해요
command-arg-bool = "{ $name }" 값은 true 또는 false여야 해요
command-arg-user = "{ $name }" 값은 사용자(npub)여야 해요
command-arg-choice = "{ $name }" 값은 다음 중 하나여야 해요: { $choices }
command-arg-colour = "{ $name }" 값은 색 이름 또는 #hex여야 해요
command-arg-missing = 필수 인수 누락: "{ $name }"
command-unclosed-quote = /{ $command }: 닫히지 않은 따옴표가 있어요
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
   *[other] 봇 { $count }개 불러오는 중…
}
command-finding-bots = 봇을 찾는 중…
command-recent = 최근 사용
command-checking-updates = 업데이트 확인 중
command-using = <bot>{ $bot }</bot>의 <b>{ $command }</b> 사용 중
