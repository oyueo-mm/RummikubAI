# RummikubAI

[![CI](https://github.com/oyueo-mm/RummikubAI/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/oyueo-mm/RummikubAI/actions/workflows/ci.yml)
[![Pages](https://github.com/oyueo-mm/RummikubAI/actions/workflows/pages.yml/badge.svg?branch=main)](https://oyueo-mm.github.io/RummikubAI/)

**참았다가 한 번에 끝낼 줄 아는 루미큐브 AI**와 브라우저에서 바로 둘 수 있습니다. 설치와 가입이 필요 없습니다.

### [▶ 지금 플레이하기](https://oyueo-mm.github.io/RummikubAI/)

자신 있다면 [매우 어려움에 바로 도전](https://oyueo-mm.github.io/RummikubAI/?hard)해 보세요.

[할 수 있는 것](#할-수-있는-것) · [얼마나 강한가](#얼마나-강한가) · [수를 고르는 방법](#수를-고르는-방법) · [조작법](#조작법) · [직접 실행하기](#직접-실행하기)

<!-- story:start -->
![Value Net과 Strategic+의 대국. Value Net이 손패를 모으다가 65턴에 42개를 한 번에 내려놓고 이긴다.](docs/readme/spectate.gif)

아래쪽이 이 저장소의 기본 AI인 Value Net입니다. 낼 수 있는데도 29번 뽑았고, 65턴에 남은 42개를 한 번에 내려놓고 이겼습니다.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/story-dark.svg">
  <img src="docs/readme/story-light.svg" width="600" alt="한 대국에서 두 AI의 손패 수. Value Net은 42개까지 모은 뒤 65턴에 0개가 된다.">
</picture>
<!-- story:end -->

루미큐브에서는 많이 내는 것이 늘 좋은 수는 아닙니다. 낸 타일은 상대도 쓸 수 있기 때문입니다. 이 AI는 사람의 기보 없이 자기 자신, 그리고 끝까지 참는 규칙 봇과 약 31만 판을 두면서, 언제 내고 언제 참을지를 배웠습니다.

## 할 수 있는 것

- **AI와 플레이:** 쉬움, 보통, 어려움, 매우 어려움 중에서 고릅니다. AI는 사람처럼 잠깐 생각하고 조합을 하나씩 놓습니다. 하던 대국은 나중에 이어서 할 수 있습니다. 처음이라면 홈의 **규칙 보기**에서 타일 그림으로 규칙을 익힐 수 있습니다.
- **사람과 플레이:** 한 기기에서 두 사람이 번갈아 둡니다. 차례가 바뀔 때 손패를 가립니다.
- **지난 대국 다시 보기:** 끝난 판을 한 턴씩 되짚어 봅니다. 최근 30판이 기기에 남습니다.
- **판 보내기:** 끝난 판을 링크로 보내면 받은 사람이 다시 보거나 같은 패로 둘 수 있습니다. 기보 파일로도 저장할 수 있습니다.
- **AI 대국 관전:** 두 AI의 손패를 모두 보면서 대국을 지켜봅니다. 신경망 AI라면 스스로 예측한 승률도 나옵니다.
- **AI 비교:** 모델 13종 가운데 둘을 골라 20·40·100판을 붙여 봅니다.

## 얼마나 강한가

기본 AI인 Value Net이 각 상대와 둔 결과입니다. 같은 패로 자리를 바꿔 두 판씩 뒀습니다. 점수율은 승리를 1점, 무승부를 0.5점으로 계산하고, 가로 막대는 95% 신뢰구간입니다.

<!-- results:start -->
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/results-dark.svg">
  <img src="docs/readme/results-light.svg" width="600" alt="Value Net의 점수율. tactician 상대 100.0%, rummi-online 상대 99.8%, filiphalys02 상대 99.5%, hoarder99 상대 95.4%, tactician99 상대 93.8%, m5 상대 90.9%, Strategic+ 상대 99.8%, Exact Max 상대 99.5%, Hoarder 상대 94.8%, Patient 상대 98.0%">
</picture>

<details>
<summary>대국 수, 계산 시간, 시드 보기</summary>

**다른 사람이 만든 AI**

| 상대 | 점수율 | 95% 신뢰구간 | 대국 수 | 수당 평균 시간 (Value Net / 상대) |
| --- | ---: | ---: | ---: | ---: |
| tactician | 100.0% | 99.4–100.0% | 600판 | 19ms / 0.4ms |
| rummi-online | 99.8% | 99.3–100.0% | 400판 | 23ms / 20ms |
| filiphalys02 | 99.5% | 98.8–100.0% | 400판 | 22ms / 38ms |
| hoarder99 | 95.4% | 94.5–96.3% | 2,000판 | 26ms / 3ms |
| tactician99 | 93.8% | 92.8–94.8% | 2,000판 | 21ms / 4ms |
| m5 | 90.9% | 88.9–93.0% | 800판 | 50ms / 12ms |

직전 버전(r5half)의 결과입니다. 새 버전의 재대결을 진행하고 있습니다. 네이티브, 시드 74000000부터. tactician은 전승이라 구간은 Wilson 방식입니다. 상대가 3~4배 오래 생각하게 해도 m5 상대 87.2%, rummi-online 상대 99.8%였습니다. 상대의 출처, 규칙 차이, 재현 방법은 [외부 AI와 대결](bench/external/README.md)에 있습니다.

**이 저장소의 AI**

| 상대 | 점수율 | 95% 신뢰구간 | 대국 수 | 수당 평균 시간 (Value Net / 상대) |
| --- | ---: | ---: | ---: | ---: |
| Strategic+ | 99.8% | 98.6–100.0% | 400판 | 23ms / 11ms |
| Exact Max | 99.5% | 99.1–99.8% | 2,000판 | 20.4ms / 0.01ms |
| Hoarder | 94.8% | 93.8–95.8% | 2,000판 | 38ms / 0.1ms |
| Patient | 98.0% | 97.4–98.6% | 2,000판 | 29ms / 0.2ms |

Strategic+는 웹 엔진, 시드 67000000·67000100·67000200·67000300부터 각 100판(399승 1패)이고 구간은 Wilson 방식입니다. 나머지는 네이티브, 시드 56800000·56900000·57000000부터입니다. 네 상대 중 Strategic+를 뺀 셋은 학습 때도 만난 상대입니다. 직전 버전과의 대결은 72.1% [70.7, 73.6], 3,000판([실행 기록](https://github.com/oyueo-mm/RummikubAI/actions/runs/51676730257))입니다.

기록 갱신일: 2026-12-25

</details>
<!-- results:end -->

- **직전 버전이 다른 사람이 만든 AI 6종을 모두 이겼습니다.** 새 버전은 그 직전 버전을 72.1%로 이겼고, 6종과는 다시 대결하는 중입니다. 가장 어려운 상대는 신경망 AI인 m5였습니다. 한 수를 우리보다 4배 오래 생각하게 해도 800판에서 87.2%를 이겼습니다.
- **가장 강한 AI라고 말할 근거는 아직 없습니다.** 공개된 모든 AI와 붙어 본 것이 아니고, 사람을 상대로 한 실력도 재지 않았습니다.

Node.js 20 이상이 있으면 Strategic+와의 첫 50판을 직접 재현할 수 있습니다. 2분쯤 걸리고, 50승이 나옵니다.

```bash
node bench/matchup.mjs 50 67000000 value-net strategic-plus
```

## 수를 고르는 방법

AI가 보는 것은 자기 손패, 테이블, 상대의 타일 수처럼 사람도 볼 수 있는 정보뿐입니다.

```mermaid
flowchart TD
    A["내 손패와 테이블"] --> B["정확 솔버<br/>낼 수 있는 후보"]
    A --> D["뽑기<br/>나올 타일마다 평균"]
    B --> C["가치망<br/>이길 확률 예측"]
    D --> C
    C --> F["끝내기 검사<br/>상대가 다음 차례에 끝낼 확률"]
    F --> E["가장 유리한 수"]
```

1. **낼 수 있는 수를 찾습니다.** 정확 솔버가 테이블 전체를 다시 짜는 경우까지 따져, 가장 많이 내는 수와 특정 타일을 아끼는 수 등을 후보로 만듭니다.
2. **이길 확률을 예측합니다.** 작은 신경망(가중치 약 10만 개)이 각 수를 둔 뒤의 승률을 냅니다. 뽑기도 하나의 수로 보고, 나올 수 있는 타일마다 승률을 구해 평균 냅니다.
3. **상대가 끝낼 위험을 뺍니다.** 유력한 8수마다 상대의 손패를 64가지로 가정해, 다음 차례에 전부 낼 수 있는 비율만큼 승률을 깎습니다.
4. **더미가 비면 상대의 다음 수까지 봅니다.** 그때는 보이지 않는 타일이 모두 상대의 손패이므로, 상대의 가장 좋은 응수까지 계산합니다.

솔버와 신경망은 Rust로 작성했고, 브라우저 안에서 WebAssembly로 돌아갑니다.

<details>
<summary>모델 13종 보기</summary>

| 모델 | 방식 |
| --- | --- |
| **Value Net** (매우 어려움) | 정확 솔버의 후보를 신경망이 평가하고, 상대가 끝낼 위험을 반영 |
| Exact Max (어려움) | 테이블 전체를 재배열해 매 턴 가장 많은 타일을 배치 |
| Belief Net | Value Net에 상대 손패 추론과 탐색을 추가한 실험 모델. Value Net보다 강하다고 확인되지 않음 |
| Strategic+ v1 (보통) | 테이블 일부의 재배열을 최대 48개 문제까지 탐색 |
| Strategic v1.1 | 같은 방식으로 최대 16개 문제까지 탐색 |
| Global Cover β | 테이블 전체 재배열을 제한된 횟수 안에서 탐색 |
| Belief UCT β | 상대 손패를 표본으로 추측해 UCT로 탐색 |
| Belief PUCT β | Belief UCT에 정책 예측을 추가 |
| Apprentice β | Belief UCT의 선택을 모방한 가벼운 정책 |
| Exact Small | 타일이 적은 테이블에서만 전체 재배열 |
| Joker Guard | 조커를 아끼는 규칙 기반 모델 |
| Greedy (쉬움) | 손패에서 최대한 많이 배치 |
| Random | 합법적인 조합을 무작위로 선택 |

</details>

## 조작법

![AI와 플레이하는 화면. 위쪽에 테이블, 아래쪽에 내 손패가 있다.](docs/readme/play.png)

| 하고 싶은 것 | 방법 |
| --- | --- |
| 타일 내려놓기 | 테이블의 빈 곳이나 기존 조합으로 드래그 |
| 여러 타일 함께 옮기기 | 하나씩 눌러 선택한 뒤 드래그하거나, 놓을 곳을 누르기 |
| 이어진 타일 한꺼번에 집기 | 첫 타일을 길게 누르기. 오른쪽에 이어진 조합까지 집습니다. |
| 되돌리기 / 다시 실행 | `Ctrl`+`Z` / `Ctrl`+`Y` (Mac은 `Cmd`+`Z` / `Cmd`+`Shift`+`Z`) |
| 힌트 보기 | `H` 또는 **힌트** 버튼. **놓아 보기**를 누르면 배치까지 해 줍니다. |
| 타일 뽑기 / 턴 완료 | `D` / `Enter` |
| 관전 재생 / 이전·다음 턴 | `Space` / `←` `→` |

배치하는 동안에는 미완성 조합을 두어도 됩니다. **완료**를 누를 때 테이블 전체와 첫 등록 30점을 검사합니다.

<details>
<summary>적용한 규칙</summary>

- 1~13 숫자 타일 네 가지 색이 두 벌씩, 조커 2개로 모두 106개입니다. 14개씩 받고 시작합니다.
- 같은 숫자의 서로 다른 색 3~4개, 또는 같은 색의 연속된 숫자 3개 이상이 조합입니다.
- 첫 등록은 손패만으로 30점 이상이어야 하고, 그 전에는 테이블의 타일을 움직일 수 없습니다.
- 손패를 먼저 비우면 이깁니다. 더미가 떨어지고 둘 다 낼 수 없으면 남은 숫자의 합이 작은 쪽이 이깁니다(조커는 30점).

</details>

## 둔 판의 기록

웹에서 끝낸 판은 AI 학습에 쓰기 위해 이 프로젝트의 데이터베이스로 보냅니다. 6턴 이상 두고 그만둔 판도 포함됩니다.

- **보내는 것:** 나눠 받은 패, 둔 수, 걸린 시간, 힌트를 썼는지, 결과
- **보내지 않는 것:** 이름이나 계정 같은 개인 정보
- **끄는 방법:** 홈 화면의 **둔 판을 AI 학습용으로 보내기**를 해제하면 됩니다. 직접 실행한 버전에서는 보내지 않습니다.

지금 배포된 AI는 이 기록으로 학습하지 않았습니다.

## 직접 실행하기

빌드나 패키지 설치가 필요 없습니다. 웹 서버만 띄우면 됩니다.

```bash
git clone https://github.com/oyueo-mm/RummikubAI.git
cd RummikubAI
python3 -m http.server 8000   # http://localhost:8000
npm test                      # 웹 엔진 시험, Node.js 20 이상
npm run test:browser          # 화면 시험, Playwright 필요
```

<details>
<summary>AI 코어를 고치거나 다시 학습하기 (Rust 필요)</summary>

```bash
cd core
cargo test --release                       # 솔버를 전수 탐색과 대조
rustup target add wasm32-unknown-unknown
./build.sh                                 # research/rummi-data.js 다시 생성

# 60분 동안 반복마다 4,000판씩 자기대국하며 학습
RUSTFLAGS="-C target-cpu=native" LAMBDA=0.6 cargo run --release --bin train -- value.bin 60 4000
```

긴 학습과 대국은 GitHub Actions에서 돌립니다. [`core/experiments/`](core/experiments)의 설정을 고쳐 `claude/**` 또는 `research/**` 브랜치에 푸시하면 시작됩니다.

</details>

<details>
<summary>README의 차트와 이미지 갱신하기</summary>

- 성능 차트와 표: [`docs/readme/results.json`](docs/readme/results.json)을 고친 뒤 `node scripts/readme/results.mjs`
- 첫 대국의 설명과 손패 그래프: 기본 AI가 바뀌면 `node scripts/readme/story.mjs`
- 화면 영상과 이미지: `node scripts/readme/capture.mjs` (Playwright와 ffmpeg 필요)

</details>

### 저장소 구조

| 경로 | 내용 |
| --- | --- |
| [`app.js`](app.js), [`ui/`](ui), [`styles.css`](styles.css) | 화면과 조작 |
| [`engine.js`](engine.js) | 게임 규칙과 AI 모델 목록 |
| [`core/`](core) | Rust 솔버, 가치망, 탐색, 학습 |
| [`research/`](research) | WebAssembly 연결부와 이전 연구 모델 |
| [`bench/`](bench) | 모델끼리의 대국, 외부 AI와의 대국 |
| [`tests/`](tests), [`e2e/`](e2e) | 규칙과 AI 시험, 실제 브라우저 시험 |
| [`docs/research/`](docs/research/README.md) | 시도한 기법과 실험 결과, 실패한 것 포함 |
| [`.context/`](.context) | 연구 노트와 개발 인수인계 |

## 한계

- 2인 대국만 지원합니다. 온라인 대전과 3~4인 대국은 없습니다.
- 조커 회수처럼 판본마다 다른 규칙은 구현하지 않았습니다.
- 솔버는 한 색에서 같은 숫자를 지나는 연속 조합이 세 개 겹치는 드문 경우를 다루지 않습니다.

무엇을 시도했고 무엇이 실패했는지는 [연구 기록](docs/research/README.md), 앞으로의 연구 계획은 [2인전 로드맵](.context/ROADMAP_2P_SOTA.md), 지금까지의 변경은 [버전 기록](CHANGELOG.md)에 있습니다.

## 참고한 것

- 솔버는 [van Rijn 외, The Complexity of Rummikub Problems](https://arxiv.org/abs/1604.07553)의 동적 계획법에 조커와 30점 첫 등록을 더한 것입니다.
- 상대가 끝낼 위험을 계산하는 방법은 [ngh3651/rummikub-master](https://github.com/ngh3651/rummikub-master)의 `m5`를 참고했습니다.

## 라이선스

아직 라이선스를 정하지 않았으며 모든 권리는 작성자에게 있습니다. 공식 Rummikub 제품과 무관한 독립 연구 프로젝트입니다.
