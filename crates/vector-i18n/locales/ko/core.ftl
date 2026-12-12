### ko: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = 업로드가 멈췄어요: { $server }이(가) { $seconds }초 동안 아무것도 받지 않았어요 ({ $total }바이트 중 { $sent }바이트 전송)
core-upload-stalled-received-all-bytes = 업로드가 멈췄어요: { $server }이(가) { $total }바이트를 모두 받았지만 { $seconds }초 동안 응답이 없어요
core-upload-request-failed = 업로드 요청 실패: { $error }
core-upload-no-upload-attempts-were = 업로드를 시도하지 않았어요
core-upload-accepted-upload-but-blob = { $server } 서버가 업로드를 받았지만 파일을 다시 가져올 수 없어요
core-upload-no-media-server-configured = 설정된 미디어 서버가 없어요.
core-upload-accept-files = { $host } 서버는 { $kind } 파일을 받지 않아요.
core-upload-refused-files-before = { $host } 서버가 전에 { $size } 크기의 파일을 거부한 적이 있어요.
core-upload-today-upload-allowance-used = { $host } 서버의 오늘 업로드 허용량({ $limit })을 모두 썼어요 (지금까지 { $used } 업로드). UTC 자정에 초기화돼요.
core-upload-today-s-upload-allowance-on-is = { $host } 서버의 오늘 업로드 허용량을 모두 썼어요. UTC 자정에 초기화돼요.
core-upload-storage-full-delete-some = { $host } 서버의 저장 공간이 가득 찼어요 ({ $limit } 중 { $used } 사용). 그곳의 파일을 일부 삭제하거나 다른 서버를 사용해 주세요.
core-upload-storage-full = { $host } 서버의 저장 공간이 가득 찼어요.
core-upload-allows-files-up-account = { $host } 서버는 내 계정에 최대 { $limit }까지의 파일을 허용해요.
core-upload-accept-file-large = { $host } 서버는 이렇게 큰 파일을 받지 않아요.
core-upload-accept-kind-file = { $host } 서버는 이런 종류의 파일을 받지 않아요.
core-upload-only-takes-uploads-from = { $host } 서버는 인식하는 Vector 계정의 업로드만 받아요. { $detail }
core-upload-rate-limiting-try-again = { $host } 서버가 요청을 제한하고 있어요. { $seconds }초 후에 다시 시도해 주세요.
core-upload-is-rate-limiting-you-try-again = { $host } 서버가 요청을 제한하고 있어요. 잠시 후 다시 시도해 주세요.
core-upload-out-space = { $host } 서버의 공간이 부족해요.
core-upload-blocked-file = { $host } 서버가 이 파일을 차단했어요.
core-upload-vector-checking-time-relays = Vector가 릴레이와 시간을 확인하는 중이에요. 잠시 후 다시 시도해 주세요.
core-upload-turn-decentralised-clock-settings = 설정에서 탈중앙 시계를 켜거나, 이 기기의 시계를 자동으로 맞추도록 설정해 주세요.
core-upload-rejected-upload-signature-timestamp = { $host } 서버가 업로드 서명의 타임스탬프를 거부했어요. 이 기기의 시계가 틀렸을 수 있어요.
core-upload-rejected-upload-authorization = { $host } 서버가 업로드 인증을 거부했어요 ({ $detail }).
core-upload-hit-internal-error = { $host } 서버에 내부 오류가 발생했어요.
core-upload-refused-vector-upload-signature = { $host } 서버가 Vector의 업로드 서명을 거부했어요 ({ $detail }).
core-upload-having-trouble-http = { $host } 서버에 문제가 있어요 (HTTP { $status }).
core-upload-request-failed-short = 업로드 요청 실패
core-upload-cancelled = 업로드 취소됨
core-upload-stalled = 업로드가 멈췄어요
core-upload-stopped-accepting-file-mid = { $host } 서버가 파일을 받다가 중간에 멈췄어요.
core-upload-could-not-reached = { $host } 서버에 연결할 수 없어요.
core-upload-altered-file-instead-storing = { $host } 서버가 파일을 저장하지 않고 변경했어요.
core-upload-no-media-server-is-configured-add = 설정된 미디어 서버가 없어요. 설정 → 네트워크에서 추가해 주세요.
core-upload-no-media-server-accepted = 파일을 받은 미디어 서버가 없어요:
core-upload-i2p-only-media-servers = I2P 전용이 켜져 있어서 미디어 서버가 꺼져 있어요.
core-upload-take-uploads-from-account = { $host } 서버는 이 계정의 업로드를 받지 않아요.
core-upload-allows-files-up = { $host } 서버는 최대 { $bytes }까지의 파일을 허용해요.
core-upload-invalid-server-url = 잘못된 서버 URL: { $error }
core-upload-clock-slow = { $host } 서버에 따르면 이 기기의 시계가 약 { $span } 느려요. { $hint }
core-upload-clock-fast = { $host } 서버에 따르면 이 기기의 시계가 약 { $span } 빨라요. { $hint }
core-span-seconds = { $count ->
   *[other] { $count }초
}
core-span-minutes = { $count ->
   *[other] { $count }분
}
core-span-hours = { $count ->
   *[other] { $count }시간
}
core-span-days = { $count ->
   *[other] { $count }일
}

core-media-server-url-cannot-empty = URL을 입력해 주세요
core-media-server-url-must-use-https = URL은 https:// 또는 http://로 시작해야 해요
core-media-server-url-must-include-host = URL에 호스트가 있어야 해요
core-media-server-invalid-url = 잘못된 URL: { $error }

core-reaction-message-reached-reaction-limit = 이 메시지는 반응 한도에 도달했어요
core-reaction-used-all-new-reactions = 이 메시지에 달 수 있는 새 반응을 모두 썼어요

core-call-calls-not-available = 통화를 사용할 수 없어요
core-call-voice-available-platform-yet = 이 플랫폼에서는 아직 음성을 사용할 수 없어요
core-call-not-available-platform = 이 플랫폼에서는 사용할 수 없어요
core-call-not-valid-npub = 올바른 npub이 아니에요
core-call-leave-voice-channel-first = 먼저 음성 채널에서 나가 주세요
core-call-already-call = 이미 통화 중이에요
core-call-no-incoming-call-accept = 받을 수 있는 수신 전화가 없어요
core-call-no-call = 통화 없음
core-call-they-cannot-receive-video = 상대방이 영상을 받을 수 없어요
core-call-screen-recording-off-vector = 시스템 설정에서 Vector의 화면 녹화가 꺼져 있어요

core-voice-not-call = 이 통화에 참여 중이 아니에요
core-voice-unavailable = 음성을 사용할 수 없어요: { $error }
core-voice-end-call-first = 먼저 통화를 끝내 주세요
core-voice-channel = 음성 채널이 아니에요
core-voice-channel-key-hasn-arrived = 이 채널의 키가 아직 도착하지 않았어요
core-voice-connect-channel = 이 채널에 연결할 수 없어요
core-voice-share-video-channel = 이 채널에서는 영상을 공유할 수 없어요
core-voice-not-in-that-call = 그 통화에 참여 중이 아니에요
core-voice-moderator-muted-call = 운영자가 이 통화에서 나를 음소거했어요
core-voice-moderator-deafened-call = 운영자가 이 통화에서 내 소리를 껐어요
core-voice-video-ready-call-yet = 이 통화의 영상이 아직 준비되지 않았어요
core-voice-they-share-video-here = 여기서는 영상을 공유할 수 없어요
core-voice-no-such-channel = 해당 채널이 없어요

core-preset-one-message = 한 메시지에서 { $count ->
   *[other] { $count }회 감지
}
core-preset-window = 기간 내 { $count ->
   *[other] { $count }회 감지
}
core-preset-trips = 작동 기준: { $thresholds }.
core-preset-list-matched-whole-words = 목록에 있는 단어 { $count ->
   *[other] { $count }개. *로 감싸지 않으면 단어 전체가 일치할 때만 감지해요.
}
core-preset-link-domains = 링크 도메인
core-preset-blocked-subdomains-included = { $count ->
   *[other] 도메인 { $count }개를 차단해요. 하위 도메인도 포함돼요.
}
core-preset-same-message-repeated = 같은 메시지 반복
core-preset-one-account-posting-same = 한 계정이 { $minutes ->
   *[other] { $minutes }분
} 안에 같은 내용을 계속 올려요. 대소문자, 구두점, 숫자는 무시하므로 바꿔도 소용없어요.
core-preset-one-account-posting-the-same-thing = 한 계정이 같은 내용을 계속 올려요. 대소문자, 구두점, 숫자는 무시하므로 바꿔도 소용없어요.
core-preset-posting-too-fast = 너무 빠른 게시
core-preset-one-account-messages-counted = 내용과 상관없이 한 계정의 메시지를 { $seconds ->
   *[other] { $seconds }초
} 동안 세어요.
core-preset-mass-tagging = 대량 멘션
core-preset-how-many-distinct-people = 한 메시지가 서로 다른 사람을 몇 명 언급하는지예요. 같은 사람을 여러 번 언급해도 한 번으로 세요.
core-preset-many-accounts-one-line = 여러 계정, 같은 문장
core-preset-more-separate-accounts-posting = 서로 다른 계정 { $count }개 이상이 같은 시간에 같은 문장을 올려요. 레이드의 전형적인 모습이에요.
core-preset-join-flood = 대량 가입
core-preset-more-joins-within-minutes = { $minutes ->
   *[other] { $minutes }분
} 안에 { $count }명 이상 가입해요.
core-preset-new-account = 새 계정
core-preset-joined-less-than-hours = 가입한 지 { $hours ->
   *[other] { $hours }시간
}이 안 됐어요.
core-preset-barely-posted = 거의 글을 안 씀
core-preset-posted-most = 메시지를 { $count ->
   *[other] 최대 { $count }개
}만 보냈어요.
core-preset-someone-posts-word-from = 누군가 목록에 있는 단어를 올려요.
core-preset-words-catch = 감지할 단어
core-preset-one-per-line-use = 한 줄에 하나씩 입력해요. 더 긴 단어 안에서도 찾으려면 *단어*로 써 주세요.
core-preset-someone-posts-link-domain = 누군가 목록에 있는 도메인의 링크를 올려요.
core-preset-domains-block = 차단할 도메인
core-preset-one-per-line-matches = 한 줄에 하나씩 입력해요. 해당 도메인과 하위 도메인이 일치해요.
core-preset-one-account-posting-same-thing-over-over = 한 계정이 30분 안에 같은 내용을 계속 올려요. 대소문자, 구두점, 숫자는 무시하므로 바꿔도 소용없어요.
core-preset-one-message-naming-crowd = 여러 사람을 한꺼번에 언급하는 메시지예요. 서로 다른 사람 수를 세므로, 한 사람에게 스무 번 멘션해도 한 명으로 세요. 귀찮긴 해도 레이드는 아니에요.
core-preset-one-account-posting-faster = 한 계정이 내용과 상관없이 사람이 입력할 수 있는 것보다 빠르게 올려요. 매번 다르게 보이도록 글을 살짝 바꾸는 스패머를 잡아내요.
core-preset-over-how-many-seconds = 몇 초 동안
core-preset-span-counts-within-10 = 횟수를 세는 기간이에요. 10은 순간적인 폭주를, 60은 계속되는 도배를 잡아내요.
core-preset-separate-accounts-posting-same = 서로 다른 계정이 같은 시간에 같은 문장을 올려요. 레이드의 전형적인 모습이에요.
core-preset-vector-defaults = Vector 기본값
core-preset-raid-detection-running-here = 이미 여기서 작동 중인 레이드 감지예요. 열어서 모든 규칙을 읽거나 내 버전으로 저장할 수 있어요.
core-preset-swarm-fresh-accounts-posting = 새 계정 무리가 같은 문장을 올려요
core-preset-built-anti-raid-policy = 기본 제공 레이드 방지 정책: 레이드를 미리 감지하고 의심 목록과 함께 알려 줘서 빠르게 처리할 수 있어요.
core-preset-what-these-rules-do = 이 규칙이 하는 일
core-preset-every-rule-runs-here = 여기서 작동하는 모든 규칙이에요. 순서대로 적용돼요.
core-preset-how-much-takes-trip = 규칙이 작동하는 기준과 결과의 신뢰도예요.
core-preset-scam-links = 사기 링크
core-preset-blocks-link-shorteners-redirectors = 사기에 숨겨 쓰는 링크 단축기와 리다이렉터를 차단해요.
core-preset-claim-airdrop-bit-ly = bit.ly/…에서 에어드롭을 받으세요
core-preset-only-catches-shorteners-bundled = 기본 목록에 있는 단축기와 직접 추가한 도메인만 감지해요.
core-preset-also-block-these-domains = 이 도메인도 차단
core-preset-one-per-line-bundled = 한 줄에 하나씩 입력해요. 기본 단축기 목록은 항상 포함돼요.
core-preset-never-flag-these-domains = 감지하지 않을 도메인
core-preset-own-links-docs-anything = 내 링크, 문서 등 믿을 수 있는 것들이에요.
core-preset-no-spam = 스팸 금지
core-preset-same-message-over-over = 한 계정이든 여러 계정이든 같은 메시지를 계속 올려요.
core-preset-same-pitch-twelve-times = 같은 홍보 문구를 열두 번
core-preset-counts-shapes-not-words = 단어가 아니라 형태를 세요. 대소문자, 구두점, 숫자를 바꿔도 스패머에게 도움이 되지 않아요.
core-preset-word-filter = 단어 필터
core-preset-any-list-words-choose = 직접 고른 단어 목록이에요. 채널별 예외도 설정할 수 있어요.
core-preset-spoilers-slurs-scam-phrase = 스포일러, 비하 표현, 사기 문구
core-preset-whole-words-default-filtering = 기본적으로 단어 전체가 일치할 때만 걸러요. 그래서 "art"를 걸러도 "start"는 그대로예요.
core-preset-allowed-these-channels = 이 채널에서는 허용
core-preset-filter-ignores-these-channels = 필터가 이 채널은 완전히 무시해요.
core-preset-mass-tagging-name = 대량 멘션
core-preset-one-message-names-crowd = 한 사람이 아니라 여러 사람을 언급하는 메시지예요.
core-preset-post-tagging-twelve-people = 열두 명을 한꺼번에 멘션한 글
core-preset-counts-distinct-people-per = 메시지당 서로 다른 사람 수를 세요. 한 사람을 스무 번 멘션해도 한 명으로 세요.
core-preset-announcement-channels-where-tagging = 모두를 멘션하는 게 목적인 공지 채널이에요.
core-preset-rate-limit = 속도 제한
core-preset-too-many-messages-too = 한 계정이 내용과 상관없이 너무 많은 메시지를 너무 빨리 보내요.
core-preset-twelve-messages-ten-seconds = 10초에 메시지 열두 개
core-preset-counts-messages-not-content = 내용이 아니라 메시지 수를 세요. 활발한 채널에서 타자가 빠른 사람이 걸릴 수 있으니 켜기 전에 미리 확인해 보세요.
core-preset-start-from-scratch = 처음부터 시작
core-preset-empty-policy-name-add = 비어 있는 정책이에요. 이름을 정하고 원하는 규칙을 추가한 다음, 적용하기 전에 미리 확인하세요.
core-preset-whatever-community-actually-needs = 이 커뮤니티에 정말 필요한 무엇이든
core-preset-policy-no-rules-catches = 규칙이 없는 정책은 아무것도 잡아내지 못해요. 미리보기에서도 알려 줘요.
core-preset-policy-name = 정책 이름
core-preset-what-will-see-list = 목록에 표시되는 이름이에요.
core-preset-add-many-like-any = 원하는 만큼 추가하세요. 하나만 해당돼도 처리돼요.
core-preset-these-channels-ignored-entirely = 이 채널은 완전히 무시해요.
core-preset-new-policy = 새 정책
core-preset-words = 단어
core-preset-patterns = 패턴
core-preset-rules = 규칙
core-preset-expressions = 각 메시지와 대조하는 정규식 { $count ->
   *[other] { $count }개예요.
}
core-preset-hits = { $count ->
   *[other] { $count }회 감지
}
core-preset-then = { $first }, 그다음 { $next }

core-policy-posted-same-message-other = 다른 멤버 { $count ->
   *[other] { $count }명
}과 같은 메시지를 올렸어요 — “{ $quoted }”
core-policy-joined-burst = { $count }명이 한꺼번에 가입했어요
core-policy-barely-posted = 글을 거의 올리지 않았어요
core-policy-repeated-one-message-times = 한 메시지를 { $count ->
   [1] 한 번
   *[other] { $count }번
} 반복했어요
core-policy-posted-flagged-link = 의심 링크 { $count ->
   *[other] { $count }개
}를 올렸어요
core-policy-posted-flagged-link-s = 의심 링크 { $count ->
   *[other] { $count }개
}를 올렸어요: { $domains }
core-policy-used-time = { $name }을(를) { $count ->
   [1] (한 번)
   *[other] ({ $count }번)
} 사용했어요
core-policy-matched-rule = 일치한 규칙: { $rule }
core-policy-long-standing-member = 오래된 멤버
core-policy-sent-messages = { $seconds }초 동안 메시지 { $count ->
   *[other] { $count }개
}를 보냈어요

core-raid-community-owner = 커뮤니티 소유자
core-raid-holds-role = 역할 보유
core-raid-posted-same-message-other = 다른 멤버 { $count ->
   *[other] { $count }명
}과 같은 메시지를 올렸어요
core-raid-joined-last-24h = 최근 24시간 이내에 가입
core-raid-never-posted = 글을 올린 적 없음
core-raid-only-message = 메시지 { $count ->
   *[other] { $count }개
}뿐이에요
core-raid-repeats-one-message = 한 메시지를 반복해요
core-raid-long-standing-active-member = 오래되고 활동적인 멤버
core-raid-varied-conversation-history = 다양한 대화 기록

core-community-svg-supported-community-icons = 커뮤니티 아이콘이나 배너에는 SVG를 쓸 수 없어요
core-community-relay-stopped-answering = 릴레이가 응답하지 않아요
core-community-still-connecting-wait-moment = { $network }에 아직 연결하는 중이에요. 잠시 기다렸다가 다시 시도해 주세요.
core-community-none-community-relays-reachable = 이 커뮤니티의 릴레이 중 { $network }에서 연결되는 것이 없어요.
core-community-no-relay-accepted-event = 이벤트를 받은 릴레이가 없어요
core-community-no-relay-accepted-the-event-within = { $seconds }초 안에 이벤트를 받은 릴레이가 없어요
core-community-only-community-staff-hold = 이 커뮤니티의 쓰기 키는 스태프만 갖고 있어요. 관리자에게 승격을 다시 보내 달라고 요청해 주세요
core-community-already-invite-link-labeled = “{ $label }” 라벨의 초대 링크가 이미 있어요. 다른 라벨을 골라 주세요.
core-community-needs-permission = { $action }에는 { $permission } 권한이 필요해요
core-community-category-needs-name = 카테고리에는 이름이 필요해요
core-community-holds-most-categories = 커뮤니티에는 카테고리를 최대 { $max }개까지 둘 수 있어요
core-community-no-room-another-category = 카테고리를 더 추가할 공간이 없어요
core-community-no-room-between-those = 해당 카테고리 사이에 공간이 없어요
core-community-no-room-between-those-channels = 해당 채널 사이에 공간이 없어요
core-community-category-sets-own-permissions = 이 카테고리는 자체 권한을 설정하므로, 그 안의 채널에서 권한을 바꾸려면 역할 관리 권한이 필요해요
core-community-duplicate-private-channel-read = 읽을 수 없는 비공개 채널은 복제할 수 없어요
core-community-channel-permissions-set-above = 이 채널에는 내 역할보다 높은 권한이 설정돼 있어서, 나보다 높은 사람만 복제할 수 있어요
core-community-channel-made-but-not = 채널은 만들었지만 일부 내용은 복사하지 못했어요: { $error }
core-community-no-room-order-these = 이 항목들을 정렬할 공간이 없어요
core-community-making-channel-private-needs = 채널을 비공개로 만들려면 커뮤니티가 새 역할 체계를 써야 해요
core-community-only-edit-private-channel = 읽을 수 있는 비공개 채널만 편집할 수 있어요
core-community-channel-public-every-member = 공개 채널이에요: 모든 멤버가 이미 읽을 수 있어요
core-community-channel-is-public-every-member-already = 공개 채널이에요 — 모든 멤버가 이미 읽을 수 있어요
core-community-not-authorized-manage-channel = 이 채널의 접근 권한을 관리할 수 없어요
core-community-channel-no-permission-less = 이 채널에는 부여할 권한 없는 접근 역할이 없어요
core-community-channel-public-there-no = 공개 채널이에요 — 회수할 접근 권한이 없어요
core-community-owner-supreme-cannot-removed = 소유자는 최상위라서 제거할 수 없어요
core-community-channel-access-role-not = 이 채널의 접근 역할이 아직 반영되지 않았어요 — 컨트롤 플레인이 제공되면 다시 시도해 주세요
core-community-we-hold-no-key = 이 채널의 키가 없어서 교체할 수 없어요
core-community-roster-read-whole-no = 멤버 명단을 전부 읽지 못해서 아직 교체된 채널이 없어요
core-community-the-roster-couldn-t-be-read = 멤버 명단을 전부 읽지 못해서 아직 교체된 채널이 없어요. 다음 동기화 때 다시 시도해요
core-community-too-many-invite-links = 동기화할 초대 링크가 너무 많아요. 먼저 일부를 취소하거나 만료되도록 두세요
core-community-private-channel-key-not = 이 비공개 채널의 키가 아직 도착하지 않았어요
core-community-copy-invite-list-read = 초대 목록의 사본을 읽지 못해서 덮어쓰지 않았어요: { $error }
core-community-channel-pins-sealed-under = 이 채널의 고정 메시지는 갖고 있지 않은 키로 봉인돼 있어요. 고정하면 지워질 거예요
core-community-channel-already-holds-pins = 이 채널에는 이미 고정 메시지가 { $max }개 있어요. 먼저 하나를 고정 해제해 주세요
core-community-message-not-found-device = 이 기기의 기록에서 메시지를 찾을 수 없어요
core-community-message-wrap-no-longer = 이 메시지의 래퍼를 커뮤니티 릴레이가 더 이상 제공하지 않아요
core-community-message-from-key-epoch = 이 기기에 더 이상 없는 키 에포크의 메시지예요
core-community-message-seal-form-cannot = 이 메시지의 봉인 형식은 고정할 수 없어요
core-community-message-proof-did-not = 이 메시지의 증명을 확인하지 못했어요
core-community-message-from-root-epoch = 이 기기에 더 이상 없는 루트 에포크의 메시지예요
core-community-no-invite-list-found = 취소할 초대 목록이 없어요
core-community-control-plane-read-whole = 컨트롤 플레인을 전부 읽지 못했어요
core-community-invite-expired = 이 초대가 만료됐어요
core-community-invite-link-been-revoked = 이 초대 링크가 취소됐어요
core-community-invite-bundle-not-found = 릴레이에서 초대 번들을 찾을 수 없어요
core-community-timed-out-here-until = { $time }까지 여기서 타임아웃 상태예요
core-community-not-authorized-kick-member = 이 멤버를 추방할 권한이 없어요
core-community-only-time-out-members = 멤버 타임아웃 권한으로 나보다 아래에 있는 멤버만 타임아웃할 수 있어요
core-community-nickname-hold-line-breaks = 닉네임에는 줄바꿈이나 제어 문자를 쓸 수 없어요
core-community-nickname-most-characters = 닉네임은 최대 { $max }자예요
core-community-change-nickname-here = 여기서는 닉네임을 바꿀 수 없어요
core-community-only-change-nicknames-members = 닉네임 관리 권한으로 나보다 아래에 있는 멤버의 닉네임만 바꿀 수 있어요
core-community-do-not-outrank-member = 이 멤버보다 높은 위치가 아니에요
core-community-rescuing-stranded-members-requires = 고립된 멤버를 구하려면 교체 권한(소유자 또는 멤버 밴 권한)이 필요해요
core-community-rescue-requires-split-community = 구조에는 분리된 커뮤니티가 필요해요 (제어 공개 키 없음)
core-community-dissolved-accepts-no-new = 이 커뮤니티는 해산됐어요 — 새 운영 조치를 받지 않아요
core-community-hide-message-channel = 이 채널에서는 그 메시지를 숨길 수 없어요
core-community-only-owner-dissolve-community = 소유자만 커뮤니티를 해산할 수 있어요
core-community-been-dissolved-cannot-founded = 이 커뮤니티는 해산돼서 다시 설립할 수 없어요
core-community-founding-requires-ban-permission = 재설립에는 멤버 밴 권한이 필요하고, 제거된 모든 멤버보다 높은 위치여야 해요
core-community-control-plane-too-deep = 이 커뮤니티의 컨트롤 플레인이 너무 깊어서 지금은 전부 읽을 수 없어요. 남는 멤버가 없도록 재설립을 중단했어요.
core-community-do-member = 이 멤버에게는 그렇게 할 수 없어요
core-community-move-them-voice-channel = 음성 채널로 옮겨 주세요
core-community-banned-from-community = 이 커뮤니티에서 밴됐어요
core-community-fragment-would-not-open = 조각 하나를 열 수 없는데 최신 사본일 수 있어서 쓰기를 거부해요
core-community-no-relay-we-write = 우리가 쓰는 릴레이 중 읽기에 응답한 곳이 없어요
core-community-hold-fragments-refusing-rewrite = 조각 { $total }개 중 { $count }개만 있어요 — 다 읽지 못한 세트는 다시 쓰지 않아요
core-community-tombstone-published-but-relays = 삭제 표식을 게시했지만 릴레이에는 없어요
core-community-admin-rights-synced-device = 이 기기에 관리자 권한이 아직 동기화되지 않았어요 — 커뮤니티를 다시 열고 다시 시도해 주세요
core-community-founded-mid-action-epoch = 작업 도중 커뮤니티가 재설립됐어요 (에포크 { $old } -> { $new }). 다시 시도해 주세요
core-community-hold-community-staff-write = 이 커뮤니티의 스태프 쓰기 키가 없어서 아직 스태프로 승격할 수 없어요
core-community-held-staff-write-key = 이 커뮤니티의 스태프 쓰기 키가 손상됐어요. 승격 전에 다시 동기화해 주세요
core-community-only-community-owner-grant = 커뮤니티 소유자만 @admin을 부여할 수 있어요
core-community-only-community-owner-revoke = 커뮤니티 소유자만 @admin을 회수할 수 있어요
core-community-managing-roles-needs-manage = 역할을 관리하려면 역할 관리 권한이 필요해요
core-community-role-current-state-could = 이 역할의 현재 상태를 가져오지 못했어요. 릴레이가 컨트롤 플레인을 제공하면 다시 시도해 주세요
core-community-holds-most-roles = 커뮤니티에는 역할을 최대 { $max }개까지 둘 수 있어요
core-community-there-no-room-beneath = 내 역할 아래에 새 역할을 둘 공간이 없어요. 먼저 역할 순서를 바꿔 주세요
core-community-give-role-permissions-hold = 내가 갖고 있지 않은 권한을 역할에 줄 수 없어요
core-community-only-edit-roles-beneath = 내 역할보다 아래에 있는 역할만 편집할 수 있어요
core-community-role-channel-changed-once = 역할의 채널은 만든 뒤에 바꿀 수 없어요
core-community-move-permissions-hold = "{ $role }" 역할을 옮길 수 없어요: 내가 갖고 있지 않은 권한이 있어요
core-community-still-uses-legacy-roster = 이 커뮤니티는 아직 예전 명단 방식을 써요
core-community-roles-read-try-again = 커뮤니티의 역할을 읽지 못했어요. 다시 시도해 주세요
core-community-no-room-left-bottom = 맨 아래에 남은 공간이 없어요. 먼저 역할 순서를 바꿔 주세요
core-community-only-move-roles-beneath = 내 역할보다 아래에 있는 역할만, 내 역할보다 아래 위치로 옮길 수 있어요
core-community-no-room-between-those-roles-move = 해당 역할 사이에 공간이 없어요. 먼저 옆의 역할을 옮겨 주세요
core-community-moving-there-would-take = "{ $role }" 역할을 그곳으로 옮기면 내가 부여할 수 없는 멤버에게서 역할이 사라져요
core-community-only-delete-roles-beneath = 내 역할보다 아래에 있는 역할만 삭제할 수 있어요
core-community-give-everyone-permissions-hold = 내가 갖고 있지 않은 권한을 모두에게 줄 수 없어요
core-community-only-channel-permissions-set = 채널별로는 채널 권한만 설정할 수 있어요
core-community-no-such-channel-category = 해당 채널이나 카테고리가 없어요
core-community-owner-holds-every-permission = 소유자는 모든 곳에서 모든 권한을 가져요
core-community-only-set-permissions-hold = 내가 가진 권한만, 나보다 아래에 있는 역할과 멤버에게 설정할 수 있어요
core-community-syncing-swaps-permissions-set = 동기화하면 내가 설정할 수 없는 권한이 바뀌어요. 설정할 수 있는 사람에게 요청해 주세요
core-community-change-who-see-private = 이 비공개 채널을 볼 수 있는 사람을 바꿀 수 없어요: 나 자신도 접근 권한이 없어요.
core-community-device-hold-channel-key = 이 기기에는 그 채널의 키가 없어요
core-community-active-signer-account = 활성 서명기가 이 계정이 아니에요
core-community-roster-read-whole-no-key-delivered = 멤버 명단을 전부 읽지 못해서 키가 전달되지 않았어요
core-community-only-owner-moves-community = 소유자만 커뮤니티를 새 역할 체계로 옮길 수 있어요
core-community-already-uses-new-roles = 이 커뮤니티는 이미 새 역할 체계를 써요
core-community-moves-new-roles-most = 채널이 최대 { $max }개일 때만 커뮤니티를 새 역할 체계로 옮길 수 있어요
core-community-too-many-roles-carry = 옮길 역할이 너무 많아요
core-community-the-control-plane-couldn-t-be = 컨트롤 플레인을 전부 읽지 못했어요. 아무것도 바뀌지 않았어요
core-community-member-holds-permissions-their = 이 멤버는 내게 없는 권한을 갖고 있어서 그 결정을 유지할 수 없어요. 해당 권한이 있는 사람에게 요청해 주세요
core-community-member-decided-more-than = 이 멤버의 결정이 한 기록에 담을 수 있는 양을 넘어요. 아무것도 바뀌지 않았어요
core-community-member-earlier-record-being = 이 멤버의 이전 기록이 제공되지 않고 있어요. 아무것도 바뀌지 않았으니 잠시 후 다시 시도해 주세요
core-community-only-owner-sets-owner = 소유자의 역할은 소유자만 설정할 수 있어요
core-community-owner-holds-roles-only = 소유자의 역할은 새 역할 체계에서만 가질 수 있어요
core-community-only-change-roles-members = 나보다 아래에 있는 멤버의 역할만 바꿀 수 있어요
core-community-grant-beneath-own-role = "{ $role }" 역할을 부여할 수 없어요: 내 역할보다 아래가 아니에요
core-community-remove-beneath-own-role = "{ $role }" 역할을 제거할 수 없어요: 내 역할보다 아래가 아니에요
core-community-member-holds-most-roles = 멤버는 역할을 최대 { $max }개까지 가질 수 있어요
core-community-give-opens-access-someone = { $what }을(를) 줄 수 없어요: 내가 접근할 수 없는 { $channels }이(가) 열려요. 접근 권한이 있는 사람이 하거나, 먼저 접근 권한을 얻어야 해요.
core-community-member-current-grant-could = 이 멤버의 현재 부여 상태를 가져오지 못했어요. 릴레이가 컨트롤 플레인을 제공하면 다시 시도해 주세요
core-community-editing-banlist-needs-ban = 밴 목록을 편집하려면 멤버 밴 권한이 필요해요
core-community-you-do-not-outrank-a-member = 이 밴 대상 중 나보다 높거나 같은 멤버가 있어요
core-community-private-channel-details-sealed = 이 비공개 채널의 정보가 이 기기에 없는 키로 봉인돼 있어요
core-community-history-read-full-try = 이 커뮤니티의 기록을 전부 읽지 못했어요. 잠시 후 다시 시도해 주세요

core-move-relay-address = { $address }은(는) 릴레이 주소가 아니에요
core-move-community-needs-least-one = 커뮤니티에는 릴레이가 하나 이상 필요해요
core-move-community-lists-most-relays = 커뮤니티에는 릴레이를 최대 { $max }개까지 등록할 수 있어요
core-move-answer = { $relay }이(가) 응답하지 않았어요
core-move-account-changed-during-move = 이동하는 동안 계정이 바뀌었어요
core-move-accept-which-concord-community = { $relay }이(가) Concord 커뮤니티에 필요한 { $what }을(를) 받지 않아서 아무것도 바뀌지 않았어요. 응답: { $error }
core-move-rate-limiting-check-relay = 릴레이가 확인을 제한하고 있었어요. 부하가 걸리면 받은 내용을 버리는 릴레이는 바쁠 때 이 커뮤니티의 글을 잃게 돼요.
core-move-said-saved-test-but = { $relay }이(가) 테스트 { $what }을(를) 저장했다고 했지만 다시 제공하지 않아서 아무것도 바뀌지 않았어요.{ $load }
core-move-only-reached-over-device = { $relay }은(는) { $kind }(으)로만 연결할 수 있는데 이 기기는 지금 { $kind }을(를) 쓰지 않아서 확인하지 못했고 아무것도 바뀌지 않았어요.
core-move-checking = { $relay } 확인 중
core-move-checking-relays = 릴레이 { $count ->
   *[other] { $count }개
} 확인 중
core-move-copying-message-history-far = 메시지 기록 복사 중 (지금까지 { $count }개)
core-move-refused-some-message-history = { $relay }이(가) 일부 메시지 기록을 거부했어요 ({ $error })
core-move-catching-up-anything-posted = 그동안 올라온 내용을 따라잡는 중
core-move-channel-histories-read-whole = 이전 릴레이에서 채널 기록 { $count ->
   *[other] { $count }개
}를 전부 읽지 못해서 새 릴레이에 이전 글이 일부 빠졌을 수 있어요
core-move-reading-community-from-relays = 릴레이에서 커뮤니티를 읽는 중
core-move-none-relays-could-read = 읽을 수 있는 릴레이가 없어요
core-move-read-end = { $relay }을(를) 끝까지 읽지 못했어요
core-move-read-whole = 전부 읽지 못했어요
core-move-community-rules-read-full = 이 커뮤니티의 규칙을 전부 읽지 못해서 ({ $error }) 아무것도 바뀌지 않았어요.
core-move-parts-community-history-read = 이전 릴레이에서 커뮤니티 기록 { $count ->
   *[other] { $count }개
} 부분을 전부 읽지 못했어요
core-move-copying-community-structure = 커뮤니티 구조 복사 중
core-move-accept-all-community-events = { $relay }이(가) 커뮤니티 이벤트를 모두 받지 않아서 아무것도 바뀌지 않았어요. 응답: { $error }
core-move-confirming-holds = { $relay }에 저장됐는지 확인 중
core-move-accepted-community-events-but = { $relay }이(가) 커뮤니티 이벤트를 받았지만 전부 다시 제공하지 않아서 아무것도 바뀌지 않았어요.
core-move-announcing-move = 이동 알리는 중
core-move-community-no-longer-held = 더 이상 이 커뮤니티에 속해 있지 않아요
core-move-community-relays-changed-while = 이동하는 동안 커뮤니티 릴레이가 바뀌어서 아무것도 알리지 않았어요. 다시 시도해 주세요
core-move-none-current-relays-took = 현재 릴레이 중 공지를 받은 곳이 없어서 멤버들이 이동을 알 수 없고 아무것도 바뀌지 않았어요 ({ $error })
core-move-take-announcement = { $relay }이(가) 공지를 받지 않았어요 ({ $error })
core-move-updating-community-list = 커뮤니티 목록 업데이트 중

core-channel-join-calls-channel = 이 채널에서는 통화에 참여할 수 없어요
core-channel-only-channel-writers-post = 이 채널에는 작성 권한이 있는 사람만 글을 올릴 수 있어요

core-crypto-account-changed-before-write = 쓰기 전에 계정이 바뀌어서 해당 키의 잠금이 더 이상 해제된 상태가 아니에요
core-crypto-decryption-failed-wrong-key = 복호화하지 못했어요 (키가 틀렸거나 데이터가 손상됨)
core-crypto-account-key-derivation-from = 이 계정의 키 유도 방식은 더 최신 Vector의 것이에요. 업데이트해야 잠금을 풀 수 있어요
core-crypto-account-key-derivation-record = 이 계정의 키 유도 기록이 손상됐어요
core-crypto-account-encryption-changed-while = 잠금을 푸는 동안 이 계정의 암호화가 바뀌었어요. PIN을 다시 입력해 주세요
core-crypto-incorrect-password = 비밀번호가 맞지 않아요
core-crypto-encryption-failed = 암호화하지 못했어요: { $error }
core-crypto-file-too-large-encrypt = 파일이 너무 커서 하나의 첨부 파일로 암호화할 수 없어요 (64 GiB 초과)
core-crypto-refusing-download-name-outside = 다운로드 폴더 밖의 다운로드 이름은 허용하지 않아요
core-crypto-file-changed-while-being = 보내는 동안 파일이 바뀌었어요. 다시 첨부해서 보내 주세요.

core-delete-account-changed-before-deletion = 삭제 서명 전에 계정이 바뀌었어요

core-emoji-pack-not-found-any = 어떤 릴레이에서도 팩을 찾을 수 없어요
core-emoji-equip-most-packs-remove = 팩은 최대 { $max }개까지 장착할 수 있어요. 하나를 제거한 뒤 추가해 주세요.
core-emoji-pack-hold-most-emojis = 팩에는 이모지를 최대 { $max }개까지 담을 수 있어요.
core-emoji-cannot-delete-pack-own = 내 것이 아닌 팩은 삭제할 수 없어요
core-emoji-account-swapped-during-reorder = 순서를 바꾸는 중에 계정이 바뀌어서 중단했어요

core-send-too-large-send-once = 너무 커서 보낼 수 없어요: 암호화하면 { $size }인데 릴레이는 최대 64 KB까지만 받아요
core-send-read-file = 파일을 읽지 못했어요: { $error }
core-send-upload-failed = 업로드 실패:
core-send-upload-failed-error = 업로드 실패: { $error }
core-send-no-relay-accepted-message = 메시지를 받은 릴레이가 없어요.
core-send-failed-send-dm-after = { $max }번 시도했지만 DM을 보내지 못했어요 (기프트랩을 받은 릴레이가 없음)
core-send-invalid-npub = 잘못된 npub: { $error }

core-i2p-service-port-i2p-sam = { $port } 포트의 서비스는 I2P SAM 브리지가 아니에요.
core-i2p-sam-port = { $port } 포트의 SAM { $version }
core-i2p-not-answering = 응답 없음
core-i2p-building = 구성 중… { $seconds }초
core-i2p-off-i2p-only = 꺼짐 (I2P 전용)
core-i2p-no-outproxy-answering = 응답하는 아웃프록시 없음
core-i2p-through = { $name } 경유
core-i2p-not-used-yet = 아직 사용 안 함
core-i2p-reach-i2p-router-127 = 127.0.0.1:{ $port }의 I2P 라우터에 연결할 수 없어요.
core-i2p-router-open-session = 라우터가 세션을 열지 못했어요: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P 세션이 끊어졌어요. 다시 연결하는 중이에요.
core-i2p-refused-port = { $port } 포트가 거부됨 ({ $code })
core-i2p-busy = 사용 중 ({ $code })
core-i2p-router-closed-session = 라우터가 세션을 닫았어요
core-i2p-router-closed-connection = 라우터가 연결을 닫았어요
core-i2p-no-router-answered-port = { $port } 포트에서 응답한 라우터가 없어요
core-i2p-found-router-sam = 라우터를 찾았어요. SAM { $version }.
core-i2p-no-router-answered-on-this-port = 이 포트에서 응답한 라우터가 없어요.
core-i2p-port-sam-bridge = 이 포트는 SAM 브리지가 아니에요.
core-i2p-router-asks-sam-username = 라우터가 SAM 사용자 이름과 비밀번호를 요구해요.
core-i2p-router-turned-down-sam = 라우터가 SAM 사용자 이름 또는 비밀번호를 거부했어요.
core-i2p-router-sam-too-old = 라우터의 SAM 버전이 너무 낮아요. Vector에는 3.2 이상이 필요해요.
core-i2p-router-speaks-sam-vector = 라우터가 SAM { $version }을(를) 써요. Vector에는 3.2 이상이 필요해요.
core-i2p-looking = 찾는 중…
core-i2p-tunnels = 터널
core-i2p-ready = 준비됨
core-i2p-waiting = 대기 중…

core-image-svg-images-supported-use = SVG 이미지는 지원하지 않아요. PNG, JPEG, GIF, WebP를 사용해 주세요
core-image-not-image-vector-read = Vector가 읽을 수 없는 이미지예요 (PNG, JPEG, GIF, WebP만 가능)
core-image-read-strip-metadata = 이 { $format }에서 메타데이터를 제거하기 위해 읽지 못했어요
core-image-x-too-many-pixels = 이미지가 너무 커요 ({ $width }x{ $height }). 다시 인코딩하기엔 픽셀이 너무 많아요
core-image-brought-under-kb = 이 이미지는 { $size } KB 이하로 줄일 수 없어요
core-image-gif-declares-x-canvas = 이 GIF의 캔버스 크기: { $width }x{ $height }. 최대 4096x4096까지 가능해요

core-inbox-i2p-only-their-inbox = I2P 전용이 켜져 있어서 상대방의 받은 편지함 릴레이가 꺼져 있어요.
core-inbox-their-inbox-relays-only = 상대방의 받은 편지함 릴레이는 { $network }로만 연결할 수 있어요.
core-inbox-none-their-inbox-relays = 상대방의 받은 편지함 릴레이 중 이 네트워크에서 연결되는 것이 없어요.
core-inbox-i2p-only-vector-find = I2P 전용이 켜져 있어서 Vector가 상대방의 받은 편지함 릴레이를 찾을 수 없어요.
core-inbox-vector-find-their-inbox = Vector가 이 네트워크에서 상대방의 받은 편지함 릴레이를 찾을 수 없어요.

core-app-dms-no-per-message = DM에는 메시지별 만료가 없어요
core-app-only-own-author-withdraw = 반응은 단 본인만 철회할 수 있어요
core-app-empty-image-file = 비어 있는 이미지 파일이에요
core-app-no-blossom-servers-configured = 설정된 Blossom 서버가 없어요
core-app-not-vector-invite-link = Vector 초대 링크가 아니에요
core-app-community-been-dissolved-invite = 이 커뮤니티는 해산돼서 초대가 삭제됐어요
core-app-npub-hex-pubkey = { $bot }은(는) npub 또는 hex 공개 키가 아니에요
core-app-empty-file = 비어 있는 파일이에요
core-app-community-been-dissolved = 이 커뮤니티는 해산됐어요
core-app-reacted-message-not-found = 반응을 단 메시지를 찾을 수 없어요
core-app-message-not-found-already = 메시지를 찾을 수 없어요 (이미 삭제됐나요?)
core-app-no-such-channel-community = 이 커뮤니티에 해당 채널이 없어요
core-app-private-channel-no-key = 이 비공개 채널에는 아직 키가 없어요 (키 재발급 전달 대기 중)
core-app-moderation-tools-require-concord = 운영 도구는 Concord v2 커뮤니티에서만 쓸 수 있어요
core-app-policies-require-concord-v2 = 정책은 Concord v2 커뮤니티에서만 쓸 수 있어요
core-app-policy-exceeds-maximum-document = 정책이 최대 문서 크기를 넘었어요
core-app-none-relays-answered = 응답한 릴레이가 없어요
core-app-founding-requires-concord-v2 = 재설립은 Concord v2 커뮤니티에서만 할 수 있어요
core-app-kicking-requires-concord-v2 = 추방은 Concord v2 커뮤니티에서만 할 수 있어요
core-app-pins-only-available-concord = 고정은 Concord v2 커뮤니티에서만 쓸 수 있어요
core-app-message-not-pinned = 고정된 메시지가 아니에요
core-app-pin-carries-no-attachment = 이 고정 메시지에는 첨부 파일이 없어요
core-app-roles-need-concord-v2 = 역할은 Concord v2 커뮤니티에서만 쓸 수 있어요
core-app-new-roles-channel-access = 새 역할 체계에서는 채널 접근 권한을 채널에서 설정해요
core-app-needs-concord-v2-community = Concord v2 커뮤니티가 필요해요
core-app-rescuing-requires-concord-v2 = 구조는 Concord v2 커뮤니티에서만 할 수 있어요
core-app-community-image-url-refused = 커뮤니티 이미지 URL이 거부됐어요: { $error }
core-app-community-image-too-large = 커뮤니티 이미지가 너무 커요
core-app-community-image-failed-integrity = 커뮤니티 이미지가 무결성 검사를 통과하지 못했어요
core-app-relay-address = { $relay }은(는) 릴레이 주소가 아니에요
core-app-voice-relay-https-address = { $relay }: 음성 릴레이는 https:// 주소여야 해요
core-app-most-voice-relays = 음성 릴레이는 최대 { $max }개예요
core-app-join-leave-messages-go = 입장/퇴장 메시지는 채팅 채널로 가요
core-app-new-members-start-public = 새 멤버는 공개 텍스트 또는 포럼 채널에서 시작해요
core-app-send-uncompressed-share = { $error }. 그대로 공유하려면 압축하지 않고 보내 주세요
core-app-invalid-nsec = 잘못된 nsec: { $error }

core-media-file-changed-while-being = 가져오는 동안 파일이 바뀌었어요
core-media-keep-file = 파일을 보관하지 못했어요: { $error }

core-net-only-http-urls-allowed = HTTP(S) URL만 사용할 수 있어요
core-net-private-internal-ip-addresses = 사설/내부 IP 주소는 사용할 수 없어요
core-net-local-hostnames-not-allowed = 로컬 호스트 이름은 사용할 수 없어요
core-net-vector-open-local-proxy = Vector가 로컬 프록시를 열지 못했어요.
core-net-network-changed = 네트워크가 바뀌었어요.

core-embed-not-post-article-video = 게시물, 글, 영상 참조가 아니에요
core-embed-not-found-any-relay = 어떤 릴레이에서도 찾을 수 없어요
core-embed-repost-say-what-reposted = 이 리포스트에는 무엇을 리포스트했는지 나와 있지 않아요
core-embed-reposted-post-wasn-found = 리포스트한 게시물을 찾을 수 없어요
core-embed-unsupported-nostr-event-kind = 지원하지 않는 Nostr 이벤트예요 (kind { $kind })

core-notify-sent-message = 메시지를 보냈어요
core-notify-sent-you-a-message = 메시지를 보냈어요
core-notify-new-message = 새 메시지
core-notify-received-message = 메시지를 받았어요

core-pins-pin-up-chats-unpin = 채팅은 최대 { $max }개까지 고정할 수 있어요 — 먼저 하나를 고정 해제해 주세요
core-pins-chat-not-pinned = 고정된 채팅이 아니에요

core-profile-relays-one-vector-read = 릴레이에 있는 프로필을 Vector가 읽을 수 없는 형식이라 그대로 두었어요
core-profile-find-profile-relays = 릴레이에서 프로필을 찾지 못했어요
core-profile-read-profile-from-relays = 릴레이에서 프로필을 읽지 못했어요

core-rail-arranged-newer-version-vector = 이 레일은 더 최신 버전의 Vector에서 정리됐어요
core-rail-holds-most-folders = 레일에는 폴더를 최대 { $max }개까지 둘 수 있어요
core-rail-no-such-folder = 해당 폴더가 없어요
core-rail-no-such-row = 해당 행이 없어요
core-rail-no-such-community = 해당 커뮤니티가 없어요

core-download-file-exceeds-maximum-download = 파일이 최대 다운로드 크기를 넘었어요
core-download-cancelled = 다운로드가 취소됐어요
core-download-failed-prepare-download = 다운로드를 준비하지 못했어요
core-download-failed-save-download = 다운로드를 저장하지 못했어요

core-expiry-message-already-expired = 그 메시지는 이미 만료됐어요

core-signer-network-changed-try-again = 네트워크가 바뀌었어요. 다시 시도해 주세요.
core-signer-connected-yet = 서명기가 아직 연결되지 않았어요.
core-signer-invalid-bunker-url = 잘못된 벙커 URL: { $error }

core-start-pinned = 고정할 수 없어요
core-start-pins-were-arranged-newer = 더 최신 Vector에서 고정 항목을 정리했어요. 바꾸려면 업데이트해 주세요
core-start-holds-up-pins = 시작 메뉴에는 고정 항목을 최대 { $max }개까지 둘 수 있어요

core-sync-archive-full-chats = 보관함이 가득 찼어요 (채팅 { $max }개)
core-sync-still-syncing-settings-try = 설정을 아직 동기화하는 중이에요. 잠시 후 다시 시도해 주세요
core-sync-list-full-would-no = 이 목록이 가득 찼어요. 더 이상 이벤트 하나에 담을 수 없어요

core-tor-exit-timed-out-reaching = Tor 출구가 이 서버에 연결하다 시간이 초과됐어요.
core-tor-timed-out-building-path = Tor가 경로를 만들다 시간이 초과됐어요. 다시 시도해 주세요.
core-tor-server-refused-connection-from = 이 서버가 Tor의 연결을 거부했어요.
core-tor-no-tor-exit-allows = 이 포트를 허용하는 Tor 출구가 없어요.
core-tor-exit-find-server = Tor 출구가 이 서버를 찾지 못했어요.
core-tor-exit-reach-server = Tor 출구가 이 서버에 연결하지 못했어요.
core-tor-server-closed-connection = 이 서버가 연결을 닫았어요.
core-tor-relays-busy-try-again = Tor 릴레이가 바빠요. 다시 시도해 주세요.
core-tor-onion-service-found = 이 어니언 서비스를 찾을 수 없어요.
core-tor-onion-service-online-right = 이 어니언 서비스가 지금 온라인이 아니에요.
core-tor-reach-onion-service = 이 어니언 서비스에 연결하지 못했어요.
core-tor-onion-service-answered-incorrectly = 이 어니언 서비스가 올바르지 않게 응답했어요.
core-tor-onion-service-needs-key = 이 어니언 서비스에는 Vector에 없는 키가 필요해요.
core-tor-onion-address-valid = 올바른 어니언 주소가 아니에요.
core-tor-reach-server = Tor가 이 서버에 연결하지 못했어요.
core-tor-needs-data-directories = Tor에는 데이터 디렉터리가 필요해요.
core-tor-timed-out-after = { $seconds }초 후 Tor 시간이 초과됐어요.
core-tor-closed-connection = Tor가 연결을 닫았어요.
core-tor-program-port-tor = 이 포트의 프로그램은 Tor가 아니에요.
core-tor-refused-vector-connection = Tor가 Vector의 연결을 거부했어요.
core-tor-answered-incorrectly = Tor가 올바르지 않게 응답했어요.
core-tor-exit-policy-refused-connection = Tor의 출구 정책이 이 연결을 거부했어요.
core-tor-exit-reach-server-network = Tor 출구가 이 서버의 네트워크에 연결하지 못했어요.
core-tor-onion-service-descriptor-invalid = 이 어니언 서비스의 디스크립터가 올바르지 않아요.
core-tor-waiting-tor-port-open = { $port } 포트의 Tor를 기다리는 중이에요. Tor 브라우저를 열거나 tor를 시작해 주세요.
core-tor-waiting-tor-open-tor = Tor를 기다리는 중이에요. Tor 브라우저를 열거나 tor를 시작해 주세요.
core-tor-vector-built-without-tor = 이 Vector는 `tor` 기능 없이 빌드됐어요.
core-tor-install-via-brew-install = `brew install obfs4proxy`로 설치해 주세요.
core-tor-install-via-apt-install = `apt install obfs4proxy`(또는 배포판의 패키지 관리자)로 설치해 주세요.
core-tor-download-obfs4proxy-exe-from = torproject.org에서 `obfs4proxy.exe`를 내려받아 PATH에 추가해 주세요.
core-tor-obfs4-supported-android-yet = Android에서는 아직 Obfs4를 지원하지 않아요.
core-tor-install-obfs4proxy-platform-add = 사용 중인 플랫폼용 `obfs4proxy`를 설치하고 PATH에 추가해 주세요.
core-tor-obfs4-bridges-configured-but = Obfs4 브리지가 설정됐지만 `obfs4proxy`(또는 `lyrebird`)를 찾을 수 없어요. { $hint }
core-tor-not-running = Tor가 실행 중이 아니에요

core-transfer-code-look-right-number = 코드가 올바르지 않아 보여요. 숫자 하나와 단어 세 개로 이루어져 있어요. 예: 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }"은(는) 코드 단어가 아니에요. 철자를 확인해 주세요.
core-transfer-account-no-key-device = 이 기기에는 옮길 수 있는 이 계정의 키가 없어요
core-transfer-newer-transfer-replaced-one = 더 새로운 전송이 이 전송을 대체했어요
core-transfer-no-transfer-running = 진행 중인 전송이 없어요
core-transfer-codes-match-check-code = 코드가 일치하지 않았어요. 코드를 확인하고 다시 시도해 주세요.
core-transfer-another-device-tried-use = 다른 기기가 이 코드를 사용하려 해서 전송이 중단됐어요. 새 코드로 다시 시작해 주세요.
core-transfer-both-devices-signed-new = 두 기기 모두 로그인돼 있어요. 새 기기의 로그인 화면에서 다른 기기로 로그인을 선택해 주세요.
core-transfer-neither-device-signed-signed = 두 기기 모두 로그인되어 있지 않아요. 로그인된 기기에서 설정을 열고 다른 기기에서 로그인을 선택해 주세요.
core-transfer-other-device-running-different = 다른 기기의 Vector 버전이 달라요. 두 기기 모두 업데이트한 뒤 다시 시도해 주세요.
core-transfer-declined-other-device = 다른 기기에서 전송을 거절했어요.
core-transfer-account-arrive-intact-nothing = 계정이 온전하게 도착하지 않아서 아무것도 저장하지 않았어요. 다시 시도해 주세요.
core-transfer-number-entered-wrong-too = 숫자를 너무 많이 잘못 입력했어요. 처음부터 다시 시작해 주세요.
core-transfer-something-went-wrong-between = 기기 사이에 문제가 생겼어요. 다시 시도해 주세요.
core-transfer-both-devices-same-side = 두 기기가 전송의 같은 쪽에 있어요. 한쪽은 로그인된 기기, 다른 쪽은 새 기기여야 해요.
core-transfer-the-number-was-entered-wrong-too = 다른 기기에서 숫자를 너무 많이 잘못 입력했어요. 처음부터 다시 시작해 주세요.
core-transfer-other-device-stopped-waiting = 다른 기기가 기다리기를 멈췄어요. 처음부터 다시 시작해 주세요.
core-transfer-cancelled-other-device = 다른 기기에서 전송을 취소했어요.
core-transfer-lost-connection-relays-check = 릴레이 연결이 끊어졌어요. 연결 상태와 기기의 시계가 맞는지 확인해 주세요.
core-transfer-nothing-happened-while-transfer = 한동안 아무 일도 없어서 전송이 중단됐어요. 준비되면 다시 시작해 주세요.
core-transfer-code-expired-start-again = 코드가 만료됐어요. 처음부터 다시 시작해서 새 코드를 받으세요.
core-transfer-reach-relays-check-connection = 릴레이에 연결하지 못했어요. 연결 상태를 확인하고 다시 시도해 주세요.

core-network-valid-server-address = 올바른 서버 주소가 아니에요.
core-network-enter-b32-i2p-address = .b32.i2p 주소를 입력해 주세요.
core-network-enter-onion-address = .onion 주소를 입력해 주세요.
core-network-addresses-supported-yet = { $kind } 주소는 아직 지원하지 않아요.
core-network-already-running = 네트워크가 이미 실행 중이에요.
core-network-add-up-8-outproxies = 아웃프록시는 최대 8개까지 추가할 수 있어요.
core-network-enter-name-up-32 = 이름을 32자 이내로 입력해 주세요.
core-network-enter-b32-i2p-i2p = .b32.i2p 또는 .i2p 주소를 입력해 주세요.
core-network-outproxy-already-list = 이 아웃프록시는 이미 목록에 있어요.
core-network-keep-one-outproxy-turn = 아웃프록시를 하나는 켜 두거나 I2P 전용을 켜 주세요.
core-network-save-applies-until-vector = 저장하지 못했어요. Vector를 다시 시작할 때까지만 적용돼요.
core-network-i2p-address = I2P 주소
core-network-vector-still-connecting = Vector가 아직 연결하는 중이에요.
core-network-still-connecting = { $network }에 아직 연결하는 중이에요.
core-network-cant-reach-tor = 127.0.0.1:{ $port }의 Tor에 연결할 수 없어요.
core-network-i2p-name-router-address = 이 I2P 이름이 라우터의 주소록에 없어요. .b32.i2p 주소를 사용해 주세요.
core-network-i2p-address-online-right = 이 I2P 주소가 지금 온라인이 아니에요.
core-network-outproxy-reach-server = { $name } 아웃프록시가 이 서버에 연결하지 못했어요.
core-network-no-outproxy-here-allows = { $port } 포트를 허용하는 아웃프록시가 없어요.
core-network-timed-out = 시간이 초과됐어요.
core-network-use-wss-ws-i2p = wss://를 쓰거나, .i2p 또는 .onion 주소에는 ws://를 써 주세요.
core-network-relay-url-must-include = 릴레이 URL에 호스트가 있어야 해요
core-network-server-only-reachable-over = 이 서버는 { $network }로만 연결할 수 있어요.
core-network-vector-reach-addresses-yet = Vector는 아직 { $network } 주소에 연결할 수 없어요.
core-network-i2p-only-server-off = I2P 전용이 켜져 있어서 이 서버가 꺼져 있어요.
core-network-i2p-reach-bare-ip = I2P는 IP 주소에 직접 연결할 수 없어요.
core-network-local-addresses-reachable-over = 로컬 주소는 I2P로 연결할 수 없어요.
core-network-blocked = 차단됨: { $detail }
core-network-inside = { $network } 내부
core-network-through = { $address } 경유
core-network-through-tor = Tor 경유
core-network-through-outproxy = { $name } 아웃프록시 경유
core-network-through-an-outproxy = 아웃프록시 경유
core-network-build-include = 이 빌드에는 { $network }이(가) 포함되어 있지 않아요.
core-network-look-up-i2p-only = I2P 전용 모드에서는 조회할 수 없어요.
core-network-relay-list = 이 릴레이는 { $noun }을(를) 등록하지 않았어요.
core-network-relay-lists = 이 릴레이는 { $noun }을(를) 등록했어요.
core-network-checked-serves = 확인했어요. { $host }을(를) 제공해요.
core-network-address-serve-vector-use = 이 주소는 { $host }을(를) 제공하지 않아요. Vector가 사용하지 않아요.
core-network-connect-check-address = 이 주소를 확인하려면 { $network }에 연결해 주세요.
core-network-server-no-yet = 이 서버에는 아직 { $address }이(가) 없어요.
core-network-cancelled = 취소됐어요.

core-wallpaper-image-too-large-mb = 이미지가 너무 커요 ({ $size } MB). 배경화면은 최대 { $max } MB예요.
core-wallpaper-wallpapers-must-image-files = 배경화면은 이미지 파일이어야 해요.
core-wallpaper-svg-too-complex-use = 이 SVG는 너무 복잡해서 배경화면으로 쓸 수 없어요.
core-wallpaper-no-wallpaper-preview-publish = 게시할 배경화면 미리보기가 없어요. 먼저 이미지를 골라 주세요.
core-wallpaper-upload-failed = 배경화면 업로드 실패: { $error }
core-wallpaper-send-wallpaper-check-relays = 배경화면을 보내지 못했어요. 나와 상대방이 함께 쓰는 릴레이에 연결할 수 있는지 확인하고 다시 시도해 주세요. ({ $error })
core-wallpaper-download-failed = 배경화면 다운로드 실패: { $error }
core-wallpaper-remove-wallpaper-check-relays = 배경화면을 제거하지 못했어요. 나와 상대방이 함께 쓰는 릴레이에 연결할 수 있는지 확인하고 다시 시도해 주세요. ({ $error })

core-permission-read-clipboard = 클립보드 읽기
core-permission-write-clipboard = 클립보드 쓰기
core-permission-autoplay-media = 미디어 자동 재생
core-permission-screen-capture = 화면 캡처
core-permission-midi-devices = MIDI 기기
core-permission-keep-screen = 화면 켜 두기
core-permission-speaker-selection = 스피커 선택
core-permission-light-sensor = 조도 센서
core-permission-access-microphone-voice-chat = 음성 채팅이나 녹음을 위해 마이크에 접근
core-permission-access-camera-video-calls = 영상 통화나 사진을 위해 카메라에 접근
core-permission-access-device-location = 기기 위치에 접근
core-permission-read-text-from-clipboard = 클립보드의 텍스트 읽기
core-permission-copy-text-clipboard = 클립보드에 텍스트 복사
core-permission-enter-fullscreen-mode = 전체 화면 모드로 전환
core-permission-automatically-play-audio-video = 오디오와 영상을 자동으로 재생
core-permission-capture-screen-window = 화면이나 창을 캡처
core-permission-connect-midi-instruments-controllers = MIDI 악기와 컨트롤러에 연결
core-permission-play-video-floating-window = 플로팅 창에서 영상 재생
core-permission-prevent-screen-from-sleeping = 화면이 꺼지지 않도록 유지
core-permission-choose-which-speaker-use = 오디오에 사용할 스피커 선택
core-permission-detect-device-acceleration-movement = 기기의 가속도와 움직임 감지
core-permission-detect-device-rotation-orientation = 기기의 회전과 방향 감지
core-permission-access-compass-magnetic-field = 나침반과 자기장 데이터에 접근
core-permission-detect-ambient-light-levels = 주변 밝기 감지
core-permission-connect-bluetooth-devices = 블루투스 기기에 연결
core-permission-camera = 카메라
core-permission-location = 위치
core-permission-fullscreen = 전체 화면
core-permission-accelerometer = 가속도계
core-permission-gyroscope = 자이로스코프
core-permission-magnetometer = 자력계
core-permission-bluetooth = 블루투스

## Mini Apps.

core-miniapp-listing-keeps-app-id = 등록 정보는 앱 ID를 유지해요
core-miniapp-only-publisher-edit-listing = 게시자만 이 등록 정보를 수정할 수 있어요
core-miniapp-realtime-unavailable = 실시간 기능을 사용할 수 없어요: { $error }
core-miniapp-not-community-channel = 커뮤니티 채널이 아니에요
core-miniapp-invalid-mini-app = 올바르지 않은 미니 앱: { $error }
core-miniapp-invalid-manifest-too-large = 올바르지 않은 매니페스트: 너무 커요
core-miniapp-invalid-manifest = 올바르지 않은 매니페스트: { $error }
core-search-prepare-failed = 검색어를 준비하지 못했어요: { $error }
core-search-query-failed = 검색을 실행하지 못했어요: { $error }
