### ko: machine-drafted, awaiting review by native speakers.

policies-relaxed = 느슨하게
    .desc = 한 메시지에서 두 번 걸려야 알리고, 신뢰도 기준이 낮아요.
policies-balanced = 보통
    .desc = 한 번만 걸려도 알리고, 템플릿 고유의 신뢰도 기준을 써요.
policies-strict = 엄격하게
    .desc = 한 번만 걸려도 알리고, 신뢰도 기준이 높아요.
policies-sensitivity = 민감도
policies-sensitivity-intro = 민감도는 규칙이 얼마나 쉽게 작동하는지와 결과의 신뢰도를 정해요.
policies-sensitivity-relaxed = 느슨하게: 한 메시지에서 두 번 걸려야 하고, 신뢰도 기준이 낮아요.
policies-sensitivity-balanced = 보통: 한 번 걸리면 작동하고, 템플릿 고유의 신뢰도 기준을 써요.
policies-sensitivity-strict = 엄격하게: 한 번 걸리면 작동하고, 신뢰도 기준이 높아요.

policies-not-ready = 이 정책은 아직 준비되지 않았어요.
policies-no-rules = 미리 보기 전에 규칙을 하나 이상 추가하세요.
policies-no-domains = 도메인이 없는 규칙이 있어요.
policies-no-words = 단어가 없는 규칙이 있어요.
policies-invalid = 올바르지 않은 정책이에요.
policies-save-failed = 정책을 저장하지 못했어요

policies-builtin = Vector 기본 정책
policies-builtin-running = 레이드 급증 감시 중 · 실행 중
policies-builtin-replaced = 아래의 내 버전으로 대체됐어요.
policies-inspect = 규칙 보기
policies-active = { $count ->
   *[other] 규칙 { $count }개 · 활성
}
policies-paused = { $count ->
   *[other] 규칙 { $count }개 · 일시중지
}
policies-not-running = 실행 안 됨: { $reason }
policies-not-running-invalid = 실행 안 됨: 올바르지 않음

policies-templates = 템플릿으로 시작
policies-catches = 감지 예시: { $example }
policies-after-another = 다른 규칙이 작동한 뒤에만
policies-no-channels = 이 커뮤니티에는 채널이 없어요.
policies-loading-channels = 채널 불러오는 중…
policies-words-placeholder = 한 줄에 한 단어
policies-spoiler-placeholder = 스포일러 필터

policies-preview-failed = 준비되지 않음: { $reason }
policies-preview-head = 지난 7일 동안 이 정책은 { $count ->
   *[other] 멤버 <b>{ $count }</b>명을
} 표시하고 { $cited ->
   *[other] 메시지 <b>{ $cited }</b>개를
} 근거로 들었을 거예요.
policies-preview-nothing = { $count ->
   *[other] 메시지 { $count }개를 검사했지만 이 규칙에 걸린 것이 없어요. 대개 좋은 소식이지만, 규칙이 제대로 작동하는지는 미리 보기로 알 수 없다는 뜻이기도 해요. 누군가 쓴 적 있는 단어를 시도해 보세요.
}
policies-shielded-name = { $count ->
   *[other] { $name } (메시지 { $count }개)
}
policies-shielded = { $count ->
   *[other] 신뢰하는 멤버 { $count }명도 이 규칙에 해당했지만 평판 덕분에만 제외됐어요: { $names }. 이 규칙이 레이드 대응용이라면 평범한 대화까지 잡고 있는 거예요.
}
policies-unchecked = 여기서 검사하지 않음: { $rules }
policies-suspected = { $score } · 의심
policies-provable = { $score } · 확실
policies-checking = 실제 기록 검사 중…
policies-preview = 실제 기록으로 미리 보기
policies-enable = 이 정책 켜기
policies-preview-first = 켜기 전에 미리 보기
