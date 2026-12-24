# RummikubAI

[![CI](https://github.com/oyueo-mm/RummikubAI/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/oyueo-mm/RummikubAI/actions/workflows/ci.yml)
[![Pages](https://github.com/oyueo-mm/RummikubAI/actions/workflows/pages.yml/badge.svg?branch=main)](https://oyueo-mm.github.io/RummikubAI/)

자기대국으로 학습한 2인용 루미큐브 AI입니다. 설치 없이 브라우저에서 바로 상대할 수 있고, AI끼리 두는 대국을 보거나 모델의 승률을 직접 비교할 수 있습니다.

### [▶ 웹에서 플레이](https://oyueo-mm.github.io/RummikubAI/)

[AI가 수를 고르는 방법](#ai가-수를-고르는-방법) · [성능](#성능) · [조작법](#조작법) · [직접 실행하기](#직접-실행하기) · [한계](#한계)

![Value Net과 Strategic+의 대국. Value Net이 손패를 모으다가 53턴에 23개를 한 번에 내려놓고 55턴에 이긴다.](docs/readme/spectate.gif)

*Value Net(아래쪽)은 낼 수 있어도 모으는 편이 유리하다고 보면 일부러 뽑습니다. 이 대국에서는 20번을 그렇게 참다가 53턴에 23개를 한 번에 내려놓고, 다음 차례에 이겼습니다.*

## 할 수 있는 것

| 메뉴 | 내용 |
| --- | --- |
| **AI와 플레이** | 쉬움·보통·어려움·최강 네 단계입니다. 기본값인 최강은 Value Net이 상대합니다. 다른 연구 모델 9종도 고를 수 있고, 하던 대국은 나중에 이어서 할 수 있습니다. |
| **사람과 플레이** | 한 기기에서 두 사람이 번갈아 둡니다. 차례가 바뀔 때 손패를 가립니다. |
| **AI 대국 관전** | 두 모델의 손패를 모두 보면서 0.5~8배속으로 재생하고, 원하는 턴으로 옮겨 가며 봅니다. |
| **AI 비교** | 같은 패로 자리를 바꿔 가며 20·40·100판을 두고 승률을 냅니다. |

모든 계산은 브라우저 안에서 이루어지며 서버나 API 키가 필요 없습니다.

## AI가 수를 고르는 방법

```mermaid
flowchart LR
    A["공개 정보<br/>내 손패, 테이블,<br/>상대 타일 수"] --> B["정확 솔버<br/>둘 수 있는<br/>후보 수 생성"]
    A --> D["타일 뽑기<br/>나올 수 있는<br/>타일별 평균"]
    B --> C["가치망<br/>각 수를 둔 뒤의<br/>승률 예측"]
    D --> C
    C --> E["승률이 가장<br/>높은 수 선택"]
```

1. **정확 솔버**가 테이블 전체를 재배열하는 경우까지 따져 후보를 만듭니다. 가장 많이 내는 수, 특정 타일을 아끼는 수, 특정 타일만 적게 내는 수가 들어갑니다. 타일 값 1~13을 차례로 훑는 동적 계획법이며, [van Rijn 외의 연구](https://arxiv.org/abs/1604.07553)에 조커와 30점 첫 등록을 더했습니다.
2. **가치망**이 각 수를 둔 뒤 이길 확률을 예측합니다. 입력 469개, 은닉층 192·32개, 가중치 약 9만 6천 개의 작은 신경망입니다.
3. **뽑기도 하나의 수로 비교합니다.** 아직 보이지 않은 타일을 하나씩 뽑았다고 가정해 승률을 평균 냅니다. 그래서 지금 내는 것보다 모으는 편이 유리하면 일부러 뽑습니다.

가치망은 사람의 기보 없이 자기 자신과 둔 약 23만 판으로 TD(λ) 학습했습니다. AI는 상대 손패와 더미 순서를 볼 수 없습니다. 솔버와 신경망은 Rust로 작성해 WebAssembly로 실행합니다.

<details>
<summary>모델 13종 보기</summary>

| 모델 | 방식 |
| --- | --- |
| **Value Net** (최강) | 정확 솔버의 후보를 자기대국으로 학습한 신경망이 평가 |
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

## 성능

두 모델이 같은 패로 자리를 바꿔 두 판씩 둔 결과입니다. 점수율은 승리 1점, 무승부 0.5점으로 계산합니다.

<!-- results:start -->
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/results-dark.svg">
  <img src="docs/readme/results-light.svg" width="800" alt="Value Net 대 Strategic+ 97.8%, Value Net 대 Exact Max 96.8%, Value Net 대 Hoarder 51.8%, Value Net 대 Patient 50.2%, Exact Max 대 Strategic+ 83.0%">
</picture>

| 모델 | 상대 | 점수율 | 95% 신뢰구간 | 대국 수 | 수당 평균 시간 (모델 / 상대) |
| --- | --- | ---: | ---: | ---: | ---: |
| Value Net | Strategic+ | **97.8%** | 96.3–99.2% | 400판 | 약 19ms / 약 17ms |
| Value Net | Exact Max | **96.8%** | 96.2–97.4% | 3,000판 | 10.6ms / 0.01ms |
| Value Net | Hoarder | **51.8%** | 50.0–53.6% | 3,000판 | 9.0ms / 0.4ms |
| Value Net | Patient | **50.2%** | 48.5–52.0% | 3,000판 | 12.2ms / 0.5ms |
| Exact Max | Strategic+ | **83.0%** | 80.2–85.7% | 600판 | 0.5ms / 14.9ms |

<details>
<summary>측정에 쓴 시드와 실행 환경</summary>

- **Value Net 대 Strategic+:** 웹 엔진, 시드 65000000·65000100·65000200·65000300부터 각 100판
- **Value Net 대 Exact Max:** 네이티브(ARM), 시드 53300000부터, [실행 기록](https://github.com/oyueo-mm/RummikubAI/actions/runs/51619751886)
- **Value Net 대 Hoarder:** 네이티브(ARM), 시드 53100000부터, [실행 기록](https://github.com/oyueo-mm/RummikubAI/actions/runs/51619751886). 첫 등록 뒤에는 한 번에 다 낼 수 있을 때까지 뽑기만 하는 규칙 봇
- **Value Net 대 Patient:** 네이티브(ARM), 시드 53200000부터, [실행 기록](https://github.com/oyueo-mm/RummikubAI/actions/runs/51619751886). Hoarder와 같되 더미가 비어도 기다리는 규칙 봇
- **Exact Max 대 Strategic+:** 웹 엔진, 시드 300000·300100·300200부터 각 200판
- 기록 갱신일: 2026-12-24

</details>
<!-- results:end -->

- 위 표의 상대는 모두 이 저장소에서 만든 AI입니다. 지금 버전을 다른 사람이 만든 AI 6종과도 새 시드로 붙였는데 4종은 이기고(61~96%), 참았다가 한 번에 끝내는 봇 2종과는 비겼습니다(50~52%, 우열 불분명). 자세한 결과는 [외부 AI와 대결](bench/external/README.md)에 있습니다. 사람과의 실력은 재지 않았으므로 최고 수준(SOTA)이라고 주장하지 않습니다.
- Exact Max와의 대국은 같은 계산 시간을 준 비교가 아닙니다. Value Net이 훨씬 더 오래 계산합니다.

Node.js 20 이상이 있으면 첫 번째 줄의 앞 100판을 그대로 재현할 수 있습니다. 1~2분 걸립니다.

```bash
node bench/matchup.mjs 100 63000000 value-net strategic-plus
```

인자는 대국 수(짝수), 시작 시드, 모델 A, 모델 B입니다. 모델 이름은 [`engine.js`](engine.js)의 `AI_MODELS`에 있습니다.

## 조작법

![AI와 플레이하는 화면. 위쪽에 테이블, 아래쪽에 내 손패가 있다.](docs/readme/play.png)

| 하고 싶은 것 | 방법 |
| --- | --- |
| 타일 내려놓기 | 테이블의 빈 곳이나 기존 조합으로 드래그 |
| 여러 타일 함께 옮기기 | 하나씩 눌러 선택한 뒤 드래그하거나, 놓을 곳을 누르기 |
| 이어진 타일 한꺼번에 집기 | 첫 타일을 길게 누르기. 오른쪽에 이어진 조합까지 집습니다. |
| 되돌리기 / 다시 실행 | `Ctrl`+`Z` / `Ctrl`+`Y` (Mac은 `Cmd`+`Z` / `Cmd`+`Shift`+`Z`) |
| 힌트 보기 | `H` 또는 전구 버튼. **놓아 보기**를 누르면 배치까지 해 줍니다. |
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
<summary>README의 표와 이미지 갱신하기</summary>

- 성능 표와 차트: [`docs/readme/results.json`](docs/readme/results.json)을 고친 뒤 `node scripts/readme/results.mjs`
- 화면 이미지: `node scripts/readme/capture.mjs` (Playwright와 ffmpeg 필요)

</details>

### 저장소 구조

| 경로 | 내용 |
| --- | --- |
| [`app.js`](app.js), [`ui/`](ui), [`styles.css`](styles.css) | 화면과 조작 |
| [`engine.js`](engine.js) | 게임 규칙과 AI 모델 목록 |
| [`core/`](core) | Rust 솔버, 가치망, 탐색, 학습 |
| [`research/`](research) | WebAssembly 연결부와 이전 연구 모델 |
| [`bench/`](bench) | 모델끼리 대국시키는 명령줄 도구 |
| [`tests/`](tests), [`e2e/`](e2e) | 규칙과 AI 시험, 실제 브라우저 시험 |
| [`.context/`](.context) | 연구 기록과 개발 인수인계 |

## 한계

- 2인 대국만 지원합니다. 온라인 대전과 3~4인 대국은 없습니다.
- 조커 회수처럼 판본마다 다른 규칙은 구현하지 않았습니다.
- 솔버는 한 색에서 같은 숫자를 지나는 연속 조합이 세 개 겹치는 드문 경우를 다루지 않습니다.

앞으로의 연구 계획은 [2인전 로드맵](.context/ROADMAP_2P_SOTA.md), 지금까지의 변경은 [버전 기록](CHANGELOG.md)에 있습니다.

## 라이선스

아직 라이선스를 정하지 않았으며 모든 권리는 작성자에게 있습니다. 공식 Rummikub 제품과 무관한 독립 연구 프로젝트입니다.
