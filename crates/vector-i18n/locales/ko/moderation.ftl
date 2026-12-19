### ko: machine-drafted, awaiting review by native speakers.

moderation-title = 운영
moderation-unnamed = 커뮤니티
moderation-epoch = 에포크 { $epoch }
moderation-close = 닫기
moderation-tab-members = 멤버
moderation-tab-policies = 정책
moderation-search = 멤버 검색...

moderation-ago-unknown = 알 수 없음
moderation-ago-seconds = { $count }초
moderation-ago-minutes = { $count }분
moderation-ago-hours = { $count }시간
moderation-ago-days = { $count }일
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }년

moderation-raid = { $count ->
   *[other] 레이드: 계정 { $count }개 표시됨.
}
moderation-raid-cohort = { $count }명이 “{ $sample }” 글을 올렸어요.
moderation-raid-burst = { $span } 이내에 { $count }명이 가입했어요.
moderation-raid-unticked = 체크가 해제된 상태라 내보낼 대상이에요.
moderation-publishing = 게시 중이에요. 끝날 때까지 이 창을 열어 두세요.

moderation-stat-members = 멤버
moderation-stat-trusted = 신뢰
moderation-stat-staff = 운영진
moderation-stat-flagged = 표시됨

moderation-filter-all = 전체
moderation-filter-removing = 내보내기
moderation-filter-staying = 유지
moderation-kept-note = 기본적으로 모두 유지돼요. 다음 키 교체 때 내보내려면 체크를 해제하세요.
moderation-no-match = 일치하는 멤버가 없어요.
moderation-protected = 보호됨
moderation-badge-owner = 소유자
moderation-badge-you = 나
moderation-badge-staff = 운영진
moderation-badge-regular = 일반
moderation-badge-check = 확인 필요
moderation-meta-here = 가입 <b>{ $age }</b>
moderation-meta-age-unknown = 가입 기간 알 수 없음
moderation-meta-messages = { $count ->
   *[other] 메시지 <b>{ $count }</b>개
}
moderation-meta-distinct = 서로 다른 메시지 <b>{ $count }</b>개
moderation-meta-via = { $label } 경유

moderation-staying = <b>{ $count }</b>명 유지
moderation-removing = <b>{ $count }</b>명 내보내기
moderation-banlist = 밴 목록 { $count }/{ $max }
moderation-revoke = { $count ->
   *[other] 초대 { $count }개 취소
}
moderation-no-invites = 초대 링크 없음
moderation-remove-rotate = { $count }명 내보내고 키 교체
moderation-rotate = 키 교체
moderation-ban-rotate-count = { $count }명 밴하고 키 교체
moderation-ban-rotate = 밴하고 키 교체
moderation-banlist-full = { $room ->
   *[other] 밴 목록은 최대 { $max }명까지이고 { $room }자리만 남았어요. 한도가 없는 키 교체를 대신 사용하세요.
}

moderation-revoke-title = 모든 초대 링크 취소
moderation-revoke-text = { $count ->
   *[other] 공개 초대 링크 { $count }개를 모두 폐기할까요? 링크를 가진 사람은 더 이상 가입할 수 없어요. 기존 멤버에게는 영향이 없어요.
}
moderation-remove-title = 멤버 내보내고 키 교체
moderation-remove-text = { $count ->
   *[other] 멤버 { $count }명을 커뮤니티에서 내보낸 뒤, 남은 { $kept }명만 따라올 수 있는 새 에포크를 만들어요. 이들은 모두의 멤버 목록에서 사라지고 접근 권한을 잃지만, 밴되지는 않아요.
}
moderation-remove-slow = 멤버마다 제거 요청을 하나씩 게시하므로 { $count }명이면 시간이 걸려요.
moderation-rotate-title = 키 교체
moderation-rotate-text = 지금 커뮤니티에 있는 모든 멤버를 위해 새 에포크를 만들어요. 초대 링크가 유출됐지만 멤버는 모두 진짜일 때 사용하세요.
moderation-links-live = { $count ->
   *[other] 초대 링크 { $count }개가 아직 유효해요. 링크를 가진 사람은 교체 직후 다시 가입할 수 있어요. 먼저 취소하세요.
}
moderation-ban-title = 밴하고 키 교체
moderation-ban-text = { $count ->
   *[other] 멤버 { $count }명을 밴하고 이들을 제외한 키로 교체해요. 밴 목록에 추가되고 모든 역할을 잃으며, 밴이 해제되기 전에는 다시 가입할 수 없어요.
}

moderation-revoking = 초대 링크 취소 중…
moderation-revoked = { $count ->
   *[other] 초대 링크 { $count }개 취소됨
}
moderation-revoked-some = { $count }개 취소됨, { $failed }개 실패
moderation-revoke-failed = 취소하지 못했어요
moderation-banning = { $count }명 밴 중…
moderation-removing-progress = { $done }/{ $total } 내보내는 중
moderation-removing-percent = { $percent }% — 끝날 때까지 이 창을 열어 두세요.
moderation-rotating = 키 교체 중…
moderation-banned = { $count }명을 밴하고 키를 교체했어요.
moderation-removed = { $count }명을 내보내고 키를 교체했어요.
moderation-removed-refused = { $count }명을 내보내고 키를 교체했어요. { $refused }명은 거부했어요.
moderation-rotated = 키를 교체했어요.
moderation-ban-failed = 밴하지 못했어요
moderation-ban-unrotated = 밴했지만 키는 교체되지 않았어요
moderation-ban-unrotated-text = { $count ->
   *[other] 계정 { $count }개가 밴되어 글을 올릴 수 없어요. 하지만 아직 현재 키를 가지고 있어 키 교체가 반영되기 전까지 내용을 읽을 수 있어요. 키 교체로 마무리하세요.
}
moderation-remove-failed = 내보내기를 완료하지 못했어요
moderation-no-data = 운영 데이터가 없어요.
