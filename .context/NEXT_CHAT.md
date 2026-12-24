# RummikubAI — 새 세션 인수인계

## 2026-12-24 — Rust/WASM 코어 (최신)

- **브랜치:** `claude/dazzling-shannon-mmvfnf` (main 미병합, PR 없음).
- **핵심 관찰:** 첫 등록 후에는 재배열이 자유로우므로 테이블은 타일 개수만 의미가 있다. 턴 문제는 값 1~13 DP로 정확히 풀린다(van Rijn 외, arXiv 1604.07553 기반, 조커·선택 타일·30점 첫 등록 확장).
- **코드:** `core/src/solver.rs`(정확 솔버), `game.rs`(시뮬레이터·후보 수), `net.rs`·`policy.rs`(가치망·1수 정책, 일부러 뽑기 포함), `search.rs`(신념 표본+롤아웃), `wasm.rs` ↔ `research/rummi-core.js`. 웹 빌드는 `core/build.sh`가 `research/rummi-data.js`를 생성.
- **새 모델 3종:** `exact-max`, `value-net`, `belief-net` (합계 13종). 앱 기본 AI는 아직 바꾸지 않음.
- **솔버 검증:** 무작위 3,000 국면에서 독립 전수 탐색과 일치. 한 색에서 같은 값에 런 3개가 겹치는 경우(조커 필요)는 모델링하지 않음.

### 측정 결과

| 비교 | 시드 | 판 | 점수율 | 비고 |
| --- | --- | ---: | ---: | --- |
| exact-max vs strategic-plus | 300000~300299 | 600 | 83.0% (498승 102패) | 100쌍 묶음별 95% CI 하한 77~79.5%, 턴 약 0.8ms vs 26ms |
| exact-max vs strategic-plus | 200000~, 200100~ | 120 | 81.7% | 첫 확인 |
| 가치망(중간본, 2회 학습) vs exact-max | 5000000~ | 3000 | 54.0% [52.4, 55.6] | 네이티브 arena |
| 탐색(중간본) vs 가치망(중간본) | 5200000~ | 50 | 52% [37.6, 66.4] | **결론 불가**, 표본 부족 |

- `core/weights/value.bin`은 **2회만 학습한 중간본**이다. 학습 실행 결과로 교체해야 한다.
- 외부 공개 벤치마크를 찾지 못했다. SOTA는 주장하지 않는다.

### 진행 중·다음 단계

1. [학습 실행 51552082508](https://github.com/oyueo-mm/RummikubAI/actions/runs/51552082508): 변형 4종(`l80`,`l100`,`l60`,`l90slow`), 각 75분. 로그 끝에 exact-max 상대 8,000판 결과, 아티팩트 `value-<이름>`(30일 보관)에 가중치.
2. 최고 변형을 `core/weights/value.bin`에 넣고 `core/build.sh` 실행. 선택에 쓴 시드(30000000~)와 다른 시드로 다시 평가.
3. `core/experiments/arena.json`(`{"matches":[{"a","b","pairs","seed"}]}`)을 푸시해 `arena.yml`로 탐색 설정(지평선·세계 수·신념 on/off)을 비교. 에이전트 문법은 `core/src/bin/arena.rs` 상단.
4. 이긴 모델을 기본 AI로 정하고 문서·PR·Pages 배포. `belief-net`은 메인 스레드를 막으므로 웹 응답 시간 확인 필요.

- 학습 재실행: `core/experiments/run.json` 수정 후 푸시(공개 저장소 무료 러너, 예약 없음).
- 네이티브 빌드는 `RUSTFLAGS="-C target-cpu=native"`.

- 2026-11-24까지의 기록은 [HISTORY.md](HISTORY.md)에 있다.
