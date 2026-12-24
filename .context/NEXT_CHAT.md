# RummikubAI — 새 세션 인수인계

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

- `core/weights/value.bin`은 1차 학습의 `l60`이다. 외부 공개 벤치마크를 찾지 못했다. SOTA는 주장하지 않는다.

### 진행 중·다음 단계

1. [2차 학습](https://github.com/oyueo-mm/RummikubAI/actions/runs/51568443173)(l80에서 시작), 4차 학습(l60에서 시작, 150분, 빨라진 코드. 3차는 느린 코드라 취소) 결과를 `node scripts/harness/runs.mjs <run id>`로 확인.
2. 더 강한 후보가 있으면 `arena.json`에 `weights_run`과 새 시드를 적어 확정 평가하고, `export`로 가중치를 받아(`scripts/harness/fetch-weights.mjs`) `core/build.sh` 실행.
3. 탐색은 롤아웃 정책을 exact-max에서 가치망으로 바꾼 뒤 다시 비교한다. 지금 `belief-net`은 가치망 단독보다 약할 가능성이 높다.
4. PR 10을 구현하지 않은 검증자가 확인했다(4f272495, 차단 0건, 별도 시드 120판 116승). 그 뒤 코어 오류 때 Strategic+로 넘기는 처리만 추가했다.

- 학습 재실행: `core/experiments/run.json` 수정 후 푸시(공개 저장소 무료 러너, 예약 없음).
- 네이티브 빌드는 `RUSTFLAGS="-C target-cpu=native"`.

- 2026-11-24까지의 기록은 [HISTORY.md](HISTORY.md)에 있다.
