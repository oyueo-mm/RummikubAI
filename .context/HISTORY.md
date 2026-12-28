# 과거 인수인계 기록

> 2026-11-24까지의 `NEXT_CHAT.md` 원문이다. 현재 상태가 아니므로 필요한 구간만 찾아 읽는다.

# RummikubAI — 새 채팅 인수인계 (2026-11-24 최신)

> **최신 PR #9 연구 변경을 먼저 확인한다.** 2026-11-23 문단은 과거 이력이며 이 섹션이 우선이다.

## 2026-11-24 — PR #9 병합·배포 및 독립 실험 확인

- [PR #9](https://github.com/oyueo-mm/RummikubAI/pull/9) **main 병합 완료** (`592dffe1`). [Pages 성공](https://github.com/oyueo-mm/RummikubAI/actions/runs/45230449969). main 배포 URL https://oyueo-mm.github.io/RummikubAI/.
- [독립 실험 40판×5조합 성공](https://github.com/oyueo-mm/RummikubAI/actions/runs/45229516628): Global Cover vs Strategic+ **22:18 (55.0%)**, Belief UCT(24회) **22:18 (55.0%)**, Belief PUCT(20회, trained prior) **19:21 (47.5%)**, Apprentice(trained) **19:21 (47.5%)**. Belief PUCT vs Global Cover **15:25 (37.5%)**. 모든 조합마다 다른 독립 시험 시드; 각 20 시드쌍, 자리 교환.
- Global Cover vs Strategic+ 95% seed-pair CI **[45%,65%]**, UCT **[37.5%,72.5%]**. 두 구간 모두 50% 포함, **성능 우월 입증 불가**. 동일 시간 예산 미강제. 기본 AI는 Strategic+ 유지.
- 완전한 방법론 구현 수준과 정량 결과는 [AI_RESEARCH.md](AI_RESEARCH.md) 및 [RESEARCH_PHASES.md](RESEARCH_PHASES.md) 참고.

## 2026-11-24 — 5계열 연구 작업

- [PR #9](https://github.com/oyueo-mm/RummikubAI/pull/9)에 **Global Cover β, Belief UCT β, Belief PUCT β, Apprentice β** 4개 모델을 추가해 합계 **10개**. [연구별 구현 수준](RESEARCH_PHASES.md) 참조.
- 전체 보드 물리 타일을 대상으로 하는 **노드 제한 전역 Cover**, 공개 정보만으로 상대 패/더미를 샘플링하는 **루트 UCT/PUCT**, 한 차례 UCT 교사 모방 **경량 정책 증류**. 완전 Global SOTA solver, 다층 ISMCTS, ExIt 반복 self-play는 아니다.
- **관측에서 원본 seed를 제거**하여 같은 seed로 실제 상대 손패를 역산하지 못하도록 수정. 새로운 연구 행동은 실제 엔진의 합법성 검사 재통과.
- policy 계수는 [CI 45228856235](https://github.com/oyueo-mm/RummikubAI/actions/runs/45228856235)의 독립 시드 학습/검증을 거쳐 업데이트. 16개 학습 게임/6개 홀드아웃 게임, 다중 행동 샘플 89/34개, 홀드아웃 교사 행동 일치율 64.7%. 승률 증명이 아님.
- Deep CFR/ReBeL은 축소된 공개신념 payoff matrix와 regret matching만, MuZero는 단일 다음상태 대리 예측 모델만 구현. **완전 Deep CFR/ReBeL/MuZero는 미구현**.
- Pages workflow는 research/*.js 복사를 포함하도록 수정, PR #9 병합 후 실제 Pages 성공 확인(상단 링크).
- 초기 12판 실험은 구형 UCT/PUCT와 학습 전 가중치의 과거 기록임. 상단 새 40판 독립 실험 결과를 우선 참고.

> 다음 채팅에서는 이 문서를 먼저 읽고, 이후 `STATUS.md`, `BACKLOG.md`, `ROADMAP_2P_SOTA.md`, `AI_RESEARCH.md`, `DECISIONS.md`, `AGENTS.md`를 확인한다. 19:53 이전의 상태·체크리스트 서술과 충돌하면 **아래 검증 완료 상태**를 우선한다.

## 목표

- **표준 2인전 루미큐브 AI의 최종 승률 최대화 및 검증 가능한 SOTA급 연구.** 외부 표준 SOTA 기준은 미확인; 현재 AI가 SOTA라는 표현은 금지.
- 타일 106개, 첫 손패 14개, 첫 등록 30점. 실제 공식 조커 회수/교체·더미 고갈 등 상세 판본 검증은 미완료.
- 3~4인·온라인 매칭은 우선 범위 밖. 사람 2인 플레이는 동일 기기 로컬 교대.

## 2026-11-23 이번 채팅에서 실제 병합·배포한 변경

| 항목 | 상태 및 증거 |
| --- | --- |
| PR #7 UI/관전 수정 | **병합** `f86b2e5e`, [PR #7](https://github.com/oyueo-mm/RummikubAI/pull/7), [PR CI 성공](https://github.com/oyueo-mm/RummikubAI/actions/runs/45162575812), [Pages 성공](https://github.com/oyueo-mm/RummikubAI/actions/runs/45162819788) |
| PR #8 AI 관측·벤치마크 | **병합** `ffa99aef`, [PR #8](https://github.com/oyueo-mm/RummikubAI/pull/8), [PR CI 성공](https://github.com/oyueo-mm/RummikubAI/actions/runs/45163338241), [Pages 성공](https://github.com/oyueo-mm/RummikubAI/actions/runs/45163717983) |

### 구현된 부분 (정적/Node CI 확인; 실브라우저 E2E는 별도)

- AI 관전: `root.innerHTML` 전체 교체 대신 살아 있는 관전 DOM을 부분 갱신; 모델·속도 select DOM과 스크롤 컨테이너 보존. **네이티브 select가 실제 열려 있는 중의 안정성은 아직 브라우저 검증 전.**
- 새로 뽑은 타일은 기존 손패 맨 끝으로 누적. 턴마다 강제 자동 정렬하지 않고, 사용자가 한 정렬·배치 순서를 드로우 전에 보존. 손패 초기 생성 시만 정렬.
- 관전 양쪽 AI 손패 기본 공개(실제 인간 플레이는 상대 손패 숨김). 물리 타일 ID별 랙/보드 위치 이전·이후, 뽑은 타일 및 타임라인, 과거 턴 seek, FLIP 이동 애니메이션 초안. **선택→집기→운반→놓기의 세밀한 사건 연출은 미완성.**
- `playerObservation(g,p)`로 자기 손패·공개 보드·상대 장수/더미 개수 등을 불변 스냅샷으로 제한하고 기존 AI의 후보 생성에 연결. 시뮬레이터의 원본 상태 변경 경로는 남아 있으므로 정식 순수 행동 API 완성으로 보고하지 않는다.
- 시드 쌍 paired bootstrap(2,000회, 95% 구간), 모델별 실제 누적·평균 추론시간 측정, 시드별 승패 기록. **동일 추론시간 강제는 아직 없다.**

## 이번 새 CI에서 다시 확인한 참고 결과 (아직 공정 시간제한 아님)

- Strategic+ vs Strategic v1.1, seed 10000~10019, 좌석 교환 40판: **24승 16패, 60.0%, paired bootstrap 95% [47.5%, 72.5%]**.
- 평균 AI 턴 계산: Strategic+ **10.90ms**, Strategic **5.35ms** (동일 CI 러너, 같은 시간 제한은 아님). 이 기록만으로 동등시간 승률 우위/SOTA 판정 불가.
- 기존 별도 200판 결과: Strategic+ 127승 73패(63.5%, seed12000~12099), 추론시간 불균형 통제 전.

## 남은 개발 우선순위

1. **P0 실제 브라우저 E2E**: 열린 dropdown/focus, 페이지·보드 스크롤, 모바일, 타일 이동 애니메이션, 턴 seek/재생·일시정지/배속을 Playwright 등으로 시각 검증. 현재 Node CI 통과를 E2E로 오인하지 않는다.
2. **P0 공식 룰과 행동/정보 경계**: Joker 교체/재활용 규칙, 타일 보존 속성 검사, 숨은 상대 손패 및 더미 순서 누출 방지, AI 정책/시뮬레이터·행동 생성/적용 분리.
3. **P0 공정 성능 평가**: 같은 CPU/메모리, 턴당 0.3s/1s/3s, anytime 취소, paired-seed 95% CI, 학습·검증·최종 독립 시드.
4. **P1 전역 Exact Solver**: Exact Cover/ILP/CP-SAT/B&B, 상위 K개 합법 보드 구성 및 조커·동형 타일 처리, 시간 상한.
5. **P2 공개 정보 기반 belief sampling + ISMCTS/POMCP**, Strategic+ 대비 동등시간 A/B; **P3 ExIt/정책·가치/PUCT**, **P4 Deep CFR/ReBeL/MuZero**는 이후 게이트.
6. UI 미완성: AI가 타일 선택·집기·운반·놓기, 기존 테이블 재배열 과정을 실제 움직임으로 구분하고 효과음 타이밍 동기화.

## 재현 링크

- [저장소](https://github.com/oyueo-mm/RummikubAI) · [배포](https://oyueo-mm.github.io/RummikubAI/) · [Actions](https://github.com/oyueo-mm/RummikubAI/actions)
- `npm test`, `npm run benchmark`, `node bench/matchup.mjs 40 10000 strategic-plus strategic`.
- 다음 PR마다 `.context/STATUS.md`, `.context/BACKLOG.md`, `.context/DECISIONS.md` 변경 기록을 함께 갱신하고 GitHub Actions CI/Pages 성공 여부를 확인한다.

# 2026-12-24~27의 인수인계 (2026-12-28에 옮김)

## 2026-12-24 — Rust/WASM 코어 (최신)

- **브랜치:** `claude/project-thread-ow4sqk` (이전 `claude/dazzling-shannon-mmvfnf`를 이어받음).
- **핵심 관찰:** 첫 등록 후에는 재배열이 자유로우므로 테이블은 타일 개수만 의미가 있다. 턴 문제는 값 1~13 DP로 정확히 풀린다(van Rijn 외, arXiv 1604.07553 기반, 조커·선택 타일·30점 첫 등록 확장).
- **코드:** `core/src/solver.rs`(정확 솔버), `game.rs`(시뮬레이터·후보 수), `net.rs`·`policy.rs`(가치망·1수 정책, 일부러 뽑기 포함), `search.rs`(신념 표본+롤아웃), `wasm.rs` ↔ `research/rummi-core.js`. 웹 빌드는 `core/build.sh`가 `research/rummi-data.js`를 생성.
- **새 모델 3종:** `exact-max`, `value-net`, `belief-net` (합계 13종). 기본 AI는 `value-net`.
- **솔버 검증:** 무작위 3,000 국면에서 독립 전수 탐색과 일치. 한 색에서 같은 값에 런 3개가 겹치는 경우(조커 필요)는 모델링하지 않음.

### 측정 결과

| 비교 | 시드 | 판 | 점수율 | 비고 |
| --- | --- | ---: | ---: | --- |
| exact-max vs strategic-plus | 300000~300299 | 600 | 83.0% (498승 102패) | 100쌍 묶음별 95% CI 하한 77~79.5%, 턴 약 0.8ms vs 26ms |
| exact-max vs strategic-plus | 200000~, 200100~ | 120 | 81.7% | 첫 확인 |
| 가치망(중간본, 2회 학습) vs exact-max | 5000000~ | 3000 | 54.0% [52.4, 55.6] | 네이티브 arena |
| 탐색(중간본) vs 가치망(중간본) | 5200000~ | 50 | 52% [37.6, 66.4] | **결론 불가**, 표본 부족 |
| **l60** vs strategic-plus (웹 엔진) | 62000000~, 62000100~, 62000200~, 62000300~ | 400 | **95.0% [93.0, 97.0]** | 확정, 수당 둘 다 약 15ms |
| l80 vs exact-max | 50000000~ | 6000 | 74.9% [73.8, 75.9] | 확정 |
| **l60** vs exact-max | 51000000~ | 6000 | **86.8% [85.9, 87.6]** | 확정, 수당 18.7ms vs 0.05ms |
| l60 vs l80 | 51100000~ | 6000 | 73.7% [72.6, 74.8] | 확정 |
| 탐색(48세계, 지평선 1) vs l60 | 44000000~ | 600 | 39.3% [35.4, 43.3] | **탐색이 더 약함**. 롤아웃 상대가 exact-max라서 모으는 전략을 과소평가하는 것으로 추정 |
| **r2l60** vs l60 | 52000000~ | 6000 | **70.2% [69.0, 71.3]** | 확정, [실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51597840556) |
| **r2l60** vs exact-max | 52100000~ | 6000 | **93.3% [92.7, 93.9]** | 확정 |
| **r2l60** vs strategic-plus (웹 엔진) | 63000000~, +100, +200, +300 | 400 | **97.0% [95.4, 98.6]** | 확정, 수당 약 15ms vs 20ms |
| **safe**(r2l60 + 끝내기 확률) vs r2l60 | 53000000~ | 3000 | **58.4% [56.8, 60.0]** | 확정, [실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51619751886) |
| **safe** vs hoarder / patient / greedy | 53100000~ / 53200000~ / 53300000~ | 각 3000 | **51.8% [50.0, 53.6] / 50.2% [48.5, 52.0] / 96.8% [96.2, 97.4]** | 확정. r2l60만으로는 patient 상대 24.7% |
| **safe** vs strategic-plus (웹 엔진) | 65000000~, +100, +200, +300 | 400 | **97.8% [96.3, 99.2]** | 확정, 수당 약 19ms vs 17ms |
| **r5half** vs safe(r2l60) (직전 기본 AI) | 54000000~ | 3000 | **70.0% [68.4, 71.7]** | 확정, [실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51641053802) |
| **r5half** vs patient / hoarder / greedy | 54100000~ / 54200000~ / 54300000~ | 각 3000 | **80.0% / 94.0% / 99.6%** | 확정, 같은 실행 |
| r5half vs r5all | 54400000~ | 3000 | 77.7% [76.2, 79.1] | 같은 실행 |
| **safe(r5half)** vs r5half | 54500000~ | 3000 | **63.6% [62.3, 65.0]** | 확정. 끝내기 확률 계산은 새 가중치에서도 도움이 된다 |
| **safe(r5half)** (배포판) vs patient / hoarder / greedy | 55100000~ / 55200000~ / 55300000~ | 각 2000 | **94.2% [93.2, 95.2] / 94.7% [93.7, 95.7] / 99.7%** | 확정, [실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51653807180) |
| **safe(r5half)** vs strategic-plus (웹 엔진) | 66000000~, +100, +200, +300 | 400 | **100% (400승)** | 확정, 수당 약 34ms vs 12ms |
| **safe(r5half)** vs 외부 AI 6종 | 74000000~ | 6200 | **m5 90.9% / tactician99 93.8% / hoarder99 95.4% / 나머지 99.5~100%** | 확정, [표](../bench/external/README.md) |
| **safe(r6pool) + 내다보기** (배포판) vs 외부 AI 6종 | 75000000~ | 6200 | **hoarder99 96.0% / tactician99 96.5% / m5 97.9% / 나머지 99.5%** | 확정, [표](../bench/external/README.md) |
| **safe(r6pool)** vs safe(r5half) | 56000000~ | 3000 | **58.1% [56.5, 59.7]** | 확정, [실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51669016720) |
| 내다보기를 넣은 AI vs 같은 AI(r5half, 내다보기 없음) | 33600000~ | 1000 | **67.5% [65.1, 69.9]** | 선별. 한 수 더(8-3) 보면 69.0% [65.8, 72.2], 시간은 2.6배, [실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51672287706) |
| **직전 배포판: r6pool + 내다보기 + 패스 수정** vs 직전 배포판 safe(r5half) | 56700000~ | 3000 | **72.1% [70.7, 73.6]** | 확정, [실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51676730257) |
| **직전 배포판** vs strategic-plus (웹 엔진) | 67000000~, +100, +200, +300 | 400 | **99.8% [98.6, 100] (399승, Wilson)** | 확정, 수당 약 23ms vs 11ms |
| **직전 배포판** vs patient / hoarder / greedy | 56800000~ / 56900000~ / 57000000~ | 각 2000 | **98.0% [97.4, 98.6] / 94.8% [93.8, 95.8] / 99.5% [99.1, 99.8]** | 확정, 로컬 |
| **배포판: r6pool+r10+r14 평균** vs 직전 배포판 | 57100000~ | 3000 | **57.6% [56.1, 59.2]** | 확정, [실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51870249123) |
| **배포판** vs miser (직전 배포판은 같은 시드에서 81.4%) | 57200000~ | 3000 | **81.3% [80.0, 82.6]** | 확정, 같은 실행. 기준에 0.1%p 모자랐고 호호의 결정으로 배포 |
| **배포판** vs patient / hoarder / greedy | 57400000~ / 57300000~ / 57500000~ | 각 2000 | **97.5% / 98.0% / 99.6%** | 확정, 같은 실행 |
| **배포판** vs strategic-plus (웹 엔진) | 68000000~, +100, +200, +300 | 400 | **99.5% (398승, Wilson [98.2, 99.9])** | 확정 |

- 웹 `value-net`은 `Agent::choose_safe`(상위 8수, 상대 패 64개)이고, 더미가 비면 `endgame::look_ahead`(상위 8수에 대한 상대의 응수까지, 계산량 상한 있음)다.
- `core/weights/value.bin`은 신경망 3개(r6pool, r10fleet, r14fleet)를 한 파일에 담은 것이고(`core/src/bin/bundle.rs`), 엔진이 채점을 평균 낸다. 직전 배포판 `r6pool`은 `core/weights/r6pool.bin`이다(r2l60에서 시작해 절반은 자기 자신, 절반은 greedy·hoarder·patient와 약 8만 판). 그 앞의 `r5half`는 `core/weights/r5half.bin`에 비교용으로 둔다. 첫 등록도 미루고(중앙값 43턴) 손패를 20~45장까지 모았다가 한 번에 끝낸다. 이전 `r2l60`은 커밋 c09a50d에 있다.

### 진행 중·다음 단계

1. 진행 중(모두 r5half에서 시작): 7차 `run.json` r7safe·r7plain·r7self([실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51657362570)), 8차 `modal.json` r8l60·r8l85([실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51660217309)), 9차 `fleet.json` r9fleet([실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51660703875)). 10차 `fleet.json` r10fleet은 r6pool에서 시작(실행은 Actions의 "Train on many runners"). 비교할 때는 `safe:PATH:64:8:8`(마지막 8이 내다보기)을 배포판으로 쓴다.  `choose_safe`·`look_ahead`·`decide`를 바꾸면 대국 리뷰(`core/src/review.rs`)도 같은 계산으로 맞춘다. 8차 r8l60·r8l85는 배포판 상대 48.7%·47.9%(선별 각 1,000판). 9차 r9fleet은 직전 배포판을 68.8%로 이겼지만 r6pool 상대 45.9% [41.4, 50.3], hoarder 87.0%라 채택하지 않았다. 같은 상대에게 더 잘한다고 서로 붙었을 때 이기는 것은 아니니, 후보는 반드시 지금 배포판과 직접 붙인다. 6차 r6teach는 patient 87.2%, hoarder 87.1%, r2l60 77.6%로 r5half보다 약하다.
   신경망 크기 비교(`research/net_size`, 코랩 T4): 작은 망(10만)과 비교해 63만은 -0.0001 ± 0.0006, 891만은 0.0005 ± 0.0006으로 차이 없음. 축 방향 Transformer는 측정 중.
2. 더 강한 후보가 있으면 `arena.json`에 `weights_run`과 새 시드를 적어 확정 평가하고, 암호화된 결과물을 `gh run download`로 받아 `seal.sh open`으로 연 뒤 `core/build.sh` 실행.
3. 탐색은 롤아웃 정책을 exact-max에서 가치망으로 바꾼 뒤 다시 비교한다. 지금 `belief-net`은 가치망 단독보다 약할 가능성이 높다.
4. PR 10을 구현하지 않은 검증자가 확인했다(109a1d93, 차단 0건, 별도 시드 120판 116승). 그 뒤 코어 오류 때 Strategic+로 넘기는 처리만 추가했다.

- 학습 재실행: `core/experiments/run.json` 수정 후 푸시(공개 저장소 무료 러너, 예약 없음).
- 네이티브 빌드는 `RUSTFLAGS="-C target-cpu=native"`.
