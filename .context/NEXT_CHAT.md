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
| **r2l60** vs l60 | 52000000~ | 6000 | **70.2% [69.0, 71.3]** | 확정, [실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51597840556) |
| **r2l60** vs exact-max | 52100000~ | 6000 | **93.3% [92.7, 93.9]** | 확정 |
| **r2l60** vs strategic-plus (웹 엔진) | 63000000~, +100, +200, +300 | 400 | **97.0% [95.4, 98.6]** | 확정, 수당 약 15ms vs 20ms |
| **safe**(r2l60 + 끝내기 확률) vs r2l60 | 53000000~ | 3000 | **58.4% [56.8, 60.0]** | 확정, [실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51619751886) |
| **safe** vs hoarder / patient / greedy | 53100000~ / 53200000~ / 53300000~ | 각 3000 | **51.8% [50.0, 53.6] / 50.2% [48.5, 52.0] / 96.8% [96.2, 97.4]** | 확정. r2l60만으로는 patient 상대 24.7% |
| **safe** vs strategic-plus (웹 엔진) | 65000000~, +100, +200, +300 | 400 | **97.8% [96.3, 99.2]** | 확정, 수당 약 19ms vs 17ms |

- 웹 `value-net`은 `Agent::choose_safe`(상위 8수, 상대 패 64개)다.
- `core/weights/value.bin`은 2차 학습의 `r2l60`이다(l80 18만 판 + λ 0.6으로 5만 2천 판). 이전 `l60`은 커밋 b09c231에 있다. 외부 AI 6종 중 4종을 이기고 2종과는 우열 불분명([bench/external](../bench/external/README.md)). SOTA는 주장하지 않는다.

### 진행 중·다음 단계

1. 5차 학습([1부](https://github.com/oyueo-mm/RummikubAI/actions/runs/51604099214): r5half·r5all, 2부: `run.json`의 r5half40·r5self, 모두 r2l60에서 시작, 150분) 결과를 `runs.mjs`로 확인하고 exact-max, hoarder, r2l60 상대로 새 시드에서 확정. 4차는 75분 만에 취소(모두 l60 출발이라 hoarder를 만나지 못함. 배포가 밀린 주원인은 중복 실행이었음).
   6차([실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/51619751973)): greedy·hoarder·patient를 절반 섞음, r6teach는 처음에 patient의 수로 배움. 5차 2부는 취소했지만 가중치는 아티팩트로 남아 있음.
2. 더 강한 후보가 있으면 `arena.json`에 `weights_run`과 새 시드를 적어 확정 평가하고, `export`로 가중치를 받아(`scripts/harness/fetch-weights.mjs`) `core/build.sh` 실행.
3. 탐색은 롤아웃 정책을 exact-max에서 가치망으로 바꾼 뒤 다시 비교한다. 지금 `belief-net`은 가치망 단독보다 약할 가능성이 높다.
4. PR 10을 구현하지 않은 검증자가 확인했다(4f272495, 차단 0건, 별도 시드 120판 116승). 그 뒤 코어 오류 때 Strategic+로 넘기는 처리만 추가했다.

- 학습 재실행: `core/experiments/run.json` 수정 후 푸시(공개 저장소 무료 러너, 예약 없음).
- 네이티브 빌드는 `RUSTFLAGS="-C target-cpu=native"`.

- 2026-11-24까지의 기록은 [HISTORY.md](HISTORY.md)에 있다.
