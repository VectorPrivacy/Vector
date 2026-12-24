### ko: machine-drafted, awaiting review by native speakers.

moderation-title = 운영
moderation-unnamed = 커뮤니티
moderation-epoch = 키 버전 { $epoch }
moderation-close = 닫기
moderation-tab-members = 멤버
moderation-tab-policies = 규칙
moderation-search = 멤버 검색…

moderation-ago-unknown = 알 수 없음
moderation-ago-seconds = { $count }초
moderation-ago-minutes = { $count }분
moderation-ago-hours = { $count }시간
moderation-ago-days = { $count }일
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }년

moderation-raid = 레이드: 의심 계정 { $count }개
moderation-raid-cohort = { $count }명이 “{ $sample }”라고 올렸어요.
moderation-raid-burst = { $span } 사이에 { $count }명이 들어왔어요.
moderation-raid-unticked = 처음부터 체크가 꺼져 있어서 내보낼 대상에 들어가요.
moderation-publishing = 처리 중이에요. 끝날 때까지 이 창을 닫지 마세요.

moderation-stat-members = 멤버
moderation-stat-trusted = 신뢰 멤버
moderation-stat-staff = 운영진
moderation-stat-flagged = 의심

moderation-filter-all = 전체
moderation-filter-removing = 내보낼 멤버
moderation-filter-staying = 남길 멤버
moderation-kept-note = 기본적으로 모두 남아요. 체크를 끈 멤버는 다음 키 교체 때 내보내져요.
moderation-no-match = 일치하는 멤버가 없어요.
moderation-protected = 보호됨
moderation-badge-owner = 소유자
moderation-badge-you = 나
moderation-badge-staff = 운영진
moderation-badge-regular = 일반 멤버
moderation-badge-check = 확인 필요
moderation-meta-here = 들어온 지 <b>{ $age }</b>
moderation-meta-age-unknown = 들어온 시기를 알 수 없음
moderation-meta-messages = { $count ->
   *[other] 메시지 <b>{ $count }</b>개
}
moderation-meta-distinct = 서로 다른 메시지 <b>{ $count }</b>개
moderation-meta-via = 초대 링크: { $label }

moderation-staying = <b>{ $count }</b>명 남음
moderation-removing = <b>{ $count }</b>명 내보냄
moderation-banlist = 밴 목록 { $count }/{ $max }
moderation-revoke = 초대 링크 { $count }개 취소
moderation-no-invites = 초대 링크 없음
moderation-remove-rotate = { $count }명 내보내고 키 교체
moderation-rotate = 키 교체
moderation-ban-rotate-count = { $count }명 밴하고 키 교체
moderation-ban-rotate = 밴하고 키 교체
moderation-banlist-full = 밴은 최대 { $max }명까지 할 수 있고, 이제 { $room }자리만 남았어요. 인원 제한이 없는 키 교체를 이용하세요.

moderation-revoke-title = 모든 초대 링크 취소
moderation-revoke-text = 공개 초대 링크 { $count }개를 모두 취소할까요? 링크를 가진 사람도 더 이상 들어올 수 없어요. 기존 멤버는 그대로예요.
moderation-remove-title = 멤버 내보내고 키 교체
moderation-remove-text = 멤버 { $count }명을 커뮤니티에서 내보내고, 남은 { $kept }명만 쓸 수 있는 새 키로 바꿔요. 내보낸 멤버는 멤버 목록에서 사라지고 커뮤니티를 더 이상 볼 수 없지만, 밴되지는 않아요.
moderation-remove-slow = 한 명씩 처리하기 때문에 { $count }명을 내보내려면 시간이 좀 걸려요.
moderation-rotate-title = 키 교체
moderation-rotate-text = 지금 커뮤니티에 있는 모든 멤버에게 새 키를 나눠 줘요. 초대 링크는 유출됐지만 수상한 멤버는 없을 때 쓰세요.
moderation-links-live = 초대 링크 { $count }개를 아직 쓸 수 있어요. 링크를 가진 사람은 키를 교체해도 바로 다시 들어올 수 있으니 먼저 링크를 취소하세요.
moderation-ban-title = 밴하고 키 교체
moderation-ban-text = 멤버 { $count }명을 밴하고, 이들을 뺀 나머지 멤버만 쓸 수 있는 키로 바꿔요. 밴된 멤버는 역할을 모두 잃고, 밴을 해제하기 전까지 다시 들어올 수 없어요.

moderation-revoking = 초대 링크 취소 중…
moderation-revoked = 초대 링크 { $count }개를 취소했어요
moderation-revoked-some = { $count }개를 취소했고, { $failed }개는 취소하지 못했어요
moderation-revoke-failed = 취소하지 못했어요
moderation-banning = { $count }명 밴 중…
moderation-removing-progress = { $done }/{ $total } 내보내는 중
moderation-removing-percent = { $percent }% · 끝날 때까지 이 창을 닫지 마세요.
moderation-rotating = 키 교체 중…
moderation-banned = { $count }명을 밴하고 키를 교체했어요.
moderation-removed = { $count }명을 내보내고 키를 교체했어요.
moderation-removed-refused = { $count }명을 내보내고 키를 교체했어요. { $refused }명은 내보내지 못했어요.
moderation-rotated = 키를 교체했어요.
moderation-ban-failed = 밴하지 못했어요
moderation-ban-unrotated = 밴은 했지만 키를 교체하지 못했어요
moderation-ban-unrotated-text = 계정 { $count }개를 밴해서 이제 글을 올릴 수 없어요. 하지만 아직 지금 키를 갖고 있어서, 키를 교체할 때까지 내용을 읽을 수 있어요. 키 교체를 눌러 마무리하세요.
moderation-remove-failed = 내보내기를 끝내지 못했어요
moderation-no-data = 표시할 운영 정보가 없어요.
