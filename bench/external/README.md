# 외부 AI와 대결

`core/src/bin/versus.rs`가 심판이다. 외부 AI는 원본 저장소의 코드를 별도 프로세스로 실행하고, 차례마다 공개 정보(자기 패, 테이블, 상대 장수, 더미 장수, 지난 행동)만 받는다. 심판이 모든 수의 합법성을 검사하고, 같은 패를 좌석만 바꿔 두 번 둔다. 외부 코드는 이 저장소에 넣지 않는다.

| 이름 | 저장소와 커밋 | 방식 | 규칙 차이 |
| --- | --- | --- | --- |
| hoarder99, tactician99, tactician, m5 | [ngh3651/rummikub-master](https://github.com/ngh3651/rummikub-master) b0fd779 (MIT) | 규칙 봇 3종, 자기대국 가치망 + 상대 끝내기 위험 계산(`m5`, 웹에서 쓰는 설정) | 없음 |
| filiphalys02 | [filiphalys02/Rummikub-AI](https://github.com/filiphalys02/Rummikub-AI) 1faae78 | 정수계획 후보 + 자기대국 가치망 | 원본은 400수에서 끊음 |
| rummi-online | [roman-luraschi/rummikub](https://github.com/roman-luraschi/rummikub) 3e5d3dc, 난이도 `extreme` | 휴리스틱 + 몬테카를로, 한 수 최대 1초 | 원본은 12-13-1-2 연결을 허용하고 첫 등록에 조커를 못 쓰며 조커 벌점이 50점. 연결은 우리 규칙에 맞춰 껐고, 나머지는 봇의 판단에 남아 있어 이 봇에게 불리할 수 있음 |

확정 시드는 `run.sh`에 실행 전에 적었다. 선별·점검에는 70000000~70059999만 썼다.

준비: 위 저장소를 커밋 그대로 받고, `rummikub-master/rust`를 `maturin build --release`로 설치하고(numpy 필요), esbuild를 받은 뒤 `core`에서 `cargo build --release --bin versus`. 실행은 `bench/external/run.sh hoarder99 m5 ...`.

## 결과 · 2026-12-24, 기본 AI `r2l60`

| 상대 | 판 | 우리 점수율 [95% 신뢰구간] | 수당 평균 시간 (우리 / 상대) |
| --- | ---: | ---: | ---: |
| hoarder99: 첫 등록 뒤 한 번에 다 낼 수 있을 때까지 뽑기만 함 | 3,000 | **29.1%** [27.5, 30.7] | 5ms / 5ms |
| tactician99: 위에 조커 아끼기를 더함 | 3,000 | **29.5%** [27.9, 31.1] | 5ms / 11ms |
| m5: 자기대국 신경망 + 상대 끝내기 위험 계산 | 400 | **43.5%** [38.5, 48.5] | 39ms / 182ms |
| tactician: 3장 이상 낼 수 있을 때만 냄 | 1,000 | 86.2% [84.1, 88.3] | 9ms / 1ms |
| filiphalys02: 자기대국 신경망 | 400 | 87.8% [84.5, 91.1] | 11ms / 95ms |
| rummi-online `extreme`: 휴리스틱 + 몬테카를로 | 400 | 95.3% [93.0, 97.5] | 12ms / 46ms |

- 시드는 `run.sh`. 구간은 좌석을 바꾼 두 판을 한 묶음으로 계산했다. 1000수 상한에 걸린 판은 없었다. 시간은 두 대결을 함께 돌린 때도 있어 대략의 값이다.
- filiphalys02의 첫 확정 실행은 버렸다. 상대의 HiGHS가 고장 난 뒤 뽑기만 해서 우리 점수가 91.8%로 부풀었다. 판마다 새 솔버를 쓰게 고치고 같은 시드로 다시 돌렸다. 고친 뒤 솔버 오류가 남은 수는 1개, 가진 적 없는 타일을 내려 해 원본처럼 뽑기로 바꾼 수는 1개다.
- 살펴보고 붙이지 않은 곳: `mjpieters/rummikub-solver`(한 턴 최대 배치 계산기라 우리 exact-max와 같은 역할), `w3rr0/Rummikub-AI`(학습된 모델 파일 없음), `acacapcs-star/rummikub-ai-agent`(빌드에 필요한 수업용 파일이 공개되지 않음), `MonashDeepNeuron/Rummikub-Simulation-with-RL`(학습된 모델이 있으나 아직 연결하지 않음). 상용 앱의 봇은 재지 않았다.
