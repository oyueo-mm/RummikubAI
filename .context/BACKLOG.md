# RummikubAI — 현재 백로그 (2026-11-24)

> [최신 인수인계](NEXT_CHAT.md)와 [상태](STATUS.md)를 참조. 아래 체크 표시는 구현 코드·CI 수준이며 실브라우저 E2E가 필요하면 별도 미완료로 남긴다.

## 구현·기본 CI 검증 완료

- [x] 106개 물리 타일, 첫 등록 30점, 기본 2인전, 로컬 인간 2인, 10종 AI, 비교·관전·시드 재현.
- [x] 관전 전체 DOM 교체 최소화·선택 컨트롤 노드 보존형 부분 갱신 (실브라우저 E2E 별도).
- [x] 새 뽑은 타일 끝에 추가, 사용자 재정렬/수동 정렬 순서 보존, 턴 경계 강제 자동 정렬 금지.
- [x] 양쪽 관전 AI 손패 기본 공개·큰 타일, 물리 ID별 보드/랙 이벤트·뽑기 기록·FLIP 애니메이션 초안, 턴별 기록/seek.
- [x] PlayerObservation 읽기 경계, 내부 불변 스냅샷 및 기본 비공개 테스트.
- [x] 시드 쌍 paired bootstrap 95% CI, 양쪽 AI 턴별 계산시간 계측 및 원시 시드 결과 출력.
- [x] [PR #7](https://github.com/oyueo-mm/RummikubAI/pull/7) 및 [PR #8](https://github.com/oyueo-mm/RummikubAI/pull/8) CI/Pages 성공 확인.

## 2026-12-24 연구

- [x] 정확 턴 솔버(Rust/WASM), 자기대국 가치망, 가치망을 기본 AI로 적용.
- [x] 2차 학습의 `r2l60`을 확정 평가하고 기본 AI로 교체.
- [ ] 5차 학습 결과를 새 시드로 평가하고 더 강하면 교체.
- [ ] 가치망을 이용한 탐색이 가치망 단독보다 강한지 확정 평가.
- [x] 외부 AI 6종과 직접 대결 (`bench/external/`). r2l60은 hoarder99·tactician99·m5에게 진다.
- [x] 5차 학습의 `r5half`로 기본 AI 교체 (2026-12-25).
- [x] 끝내기 확률 계산을 더한 기본 AI를 새 시드로 재대결. m5는 60.6%로 이기고, hoarder99·tactician99는 50.4%·51.8%로 우열 불분명.
- [x] 새 기본 AI `r5half`로 3차 재대결. 외부 AI 6종 모두 신뢰구간까지 50%를 넘겼다(최저 m5 90.9%).
- [x] 더미가 빈 뒤 타일 합으로 질 것이 확실한 마지막 패스를 두지 않기(`policy.rs`). 근거는 [bench/external](../bench/external/README.md) 3차.
- [x] 상대가 우리보다 오래 생각하게 한 대결. m5 87.2%(4배), rummi-online 99.8%(3배).
- [x] 새 기본 AI `r6pool`로 4차 재대결. 최저 hoarder99 96.0%, 시간을 더 준 m5 96.4%.
- [x] 공개 AI를 다시 찾아 9종과 5차 대결. 모두 이김, 최저 Adaptive Hoarder 81.0%.
- [x] 신경망 3개 평균으로 15종과 6·7차 재대결. 모두 이김, Adaptive Hoarder는 81.1%로 그대로.
- [x] 더미가 빈 뒤 승패를 정확히 푸는 증명기(`core/src/proof.rs`)를 웹 AI에 적용 (2026-12-29).
- [ ] Adaptive Hoarder 상대 점수를 올리기. 같은 시간(약 50ms)에서도 확실히 앞서기.

## 2026-12-26 서비스 준비

- [x] 오늘의 판, 실력 점수, 개인정보 안내.
- [ ] 사람이 둔 판이 모이면 실력 점수의 시작값(800)을 다시 정한다.
- [ ] 오늘의 판의 전체 분포(예: 상위 몇 %). 데이터베이스에서 합계만 읽게 하는 규칙이 필요하다.

## 2026-12-29 검색 노출

- [x] 안내 글 네 개, 사이트맵, 구조화 데이터, 네이버·Bing 자동 알림.
- [x] Google Search Console 등록, 사이트맵 제출, 첫 화면 색인 요청(2026-12-30).
- [ ] 네이버 서치어드바이저에 사이트맵 제출(호호의 계정 필요). 검색어가 모이면 제목과 글을 고친다.

## 2026-11-24 연구 완료(부분 기능에 한정)

- [x] 전역 물리 보드 타일 전부를 대상으로 하는 B&B 후보 생성 실험 — 38개 타일/노드/분기 제한이 있으므로 증명된 최적 솔버 아님.
- [x] 관측에서 시드 제거, 자기 손패·공개 보드 외 숨은 패를 새로 표본 추출하는 belief sampler와 root UCT/PUCT 초기형. 106타일 보존·합법 행동 자동 테스트.
- [x] 1차 ExIt 교사 행동 모방 학습 스크립트, 독립 홀드아웃 검증, 학습 가중치 정책 적용. 반복 자기대국·신경망은 미완료.
- [x] Deep CFR/ReBeL 정상형 축소 regret 분석과 MuZero 선행단계 단일 전이 예측 진단. **완전 알고리즘 구현 아님.**
- [x] [연구 보고서](RESEARCH_PHASES.md)와 [PR #9](https://github.com/oyueo-mm/RummikubAI/pull/9) main 병합 및 [Pages 배포 성공](https://github.com/oyueo-mm/RummikubAI/actions/runs/45230449969).
- [x] 신규 4종 모두 Strategic+ 상대 독립 40판×4조합 + PUCT vs Global 40판, 95% seed-pair bootstrap 및 턴 ms 측정. [로그](https://github.com/oyueo-mm/RummikubAI/actions/runs/45229516628); 우월성 입증에는 아직 불충분.

## P0 — 남은 인터페이스·엔진 신뢰성

- [x] 실제 브라우저 E2E(`e2e/ui.mjs`, CI `browser`): 포커스·노드 유지, 터치, 드래그, 한 판 완주, 이어하기, 화면 크기 8종.
- [x] 행동 시각화: 집기→자리 비우기→이동→놓기, 놓일 때 효과음.
- [x] AI가 조합별로 나눠 내기와 건너뛰기, 끝난 판 다시 보기, 기보 파일 저장·열기.
- [x] 대국 리뷰: 수마다 등급, 정확도, 예상 승률 그래프, AI라면 둔 수 보기.
- [ ] 예상 승률 보정(초반에 양쪽 합이 100%를 넘음). 보정하면 리뷰 등급의 기준도 다시 잰다.
- [x] 기보 자동 수집(Firebase, 추가 전용 규칙, 끄기).
- [ ] 모인 기보가 늘면 사람 상대 승률과 사람이 AI와 다르게 둔 자리 분석.
- [x] 처음 온 사람용 규칙 그림, 도구 이름, 링크 미리보기, Firefox·WebKit 자동 시험.
- [ ] 실제 iPhone·Android 기기 확인 (자동 시험은 Chromium·Firefox·WebKit 엔진).
- [ ] 오래 생각하는 AI(`belief-net` 등)의 대국 계산을 Worker로 옮기기. 비교 화면은 이미 Worker를 쓴다.
- [ ] 클래식 2인 공식 조커 반환/교체·남은 더미/종료/무승부 정확 규칙 버전·별도 오라클/속성 테스트.
- [ ] 완전한 FullState/PlayerObservation 런타임 경계와 순수 합법 행동 생성/적용 API; 게임 규칙 및 합법성 invariant.
- [ ] 추론시간 0.3s/1s/3s, 메모리 제한, anytime 및 결정적 복구, CPU/기계 로그.
- [ ] 독립 학습/검증/평가 seed 리그, seed-pair 신뢰구간·SPRT·회귀 성능 게이트.

## P1 — 수학적 글로벌 턴 솔버

- [ ] 전역 Exact Cover/ILP/CP-SAT/B&B 비교, 조커·물리 동형 타일 대칭 제거.
- [ ] 상위 K개의 서로 다른 완전 합법 최종 보드·잔여 손패 후보, 최적성·시간·후보 다양성 검증.
- [ ] Strategic+와 동일 계산시간에서 승률/속도 비교, 과적합 검증.

## P2 — 정보집합 게임 탐색

- [x] 공개 손패/보드와 106타일 보존 기반 단순 belief sampling 및 determinization. (과거 플레이 이력의 추론 제약은 미완료)
- [ ] ISMCTS/POMCP 정보집합별 탐색과 rollout/행동 추상화 ablation.
- [ ] 동일시간 Strategic+ 대비 독립 시드 승률/구간 비교.

## P3–P4 — 자기대국과 대안 연구

- [x] 단일 라운드 정책 증류 부트스트랩 + belief root PUCT 프로토타입.
- [ ] ExIt 반복 자기대국, 가치/정책 신경망 학습 및 완전 PUCT.
- [x] CFR 유사 정상형 regret matching · public-belief 행렬 및 learned dynamics 대리 검증.
- [ ] 실제 Deep CFR(신경망 regret), ReBeL(재귀적 공통신념), MuZero(잠재 전이+트리 탐색) 축소 게임과 실전 성능 비교.

## 완료 판정

게임 기능은 실제 브라우저 사용성, 합법/타일 보존, CPU 예산, 독립 시드 실험, PR CI 및 실제 Pages 성공 증거를 구분하여 보고한다. 외부 표준 기준 없이 SOTA라고 단정하지 않는다.
