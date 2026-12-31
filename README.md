<!-- hero:start -->
<p align="center"><a href="https://oyueo-mm.github.io/RummikubAI/"><picture><source media="(max-width: 600px)" srcset="docs/readme/art/hero-m.svg"><img src="docs/readme/art/hero.svg" width="100%" alt="RummikubAI. 루미큐브 SOTA 인공지능. 공개 AI 15종 상대 점수율 77.6~100.0%. 2인 대국, 같은 패로 자리를 바꿔 둔 11,000판. 그림은 실제 대국에서 손패를 45개까지 모은 뒤 71턴에 모두 내려놓고 이기는 장면이다."></picture></a></p>
<!-- hero:end -->

<!-- buttons:start -->
<p align="center">
<a href="https://oyueo-mm.github.io/RummikubAI/"><img src="docs/readme/art/btn-play.svg" width="232" alt="지금 플레이하기"></a>
<a href="https://oyueo-mm.github.io/RummikubAI/?hard"><img src="docs/readme/art/btn-hard.svg" width="232" alt="매우 어려움 도전"></a>
</p>
<!-- buttons:end -->

<p align="center">
<a href="https://github.com/oyueo-mm/RummikubAI/actions/workflows/ci.yml"><img src="https://github.com/oyueo-mm/RummikubAI/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
<a href="https://github.com/oyueo-mm/RummikubAI/actions/workflows/pages.yml"><img src="https://github.com/oyueo-mm/RummikubAI/actions/workflows/pages.yml/badge.svg?branch=main" alt="Pages"></a>
</p>

<p align="center"><b>직접 붙여 본 공개 AI 15종을 모두 이긴 2인용 최고 성능(SOTA) 루미큐브 인공지능입니다.</b><br>
브라우저에서 바로 둘 수 있고, 설치와 가입이 필요 없습니다.</p>

<p align="center"><a href="#-얼마나-강한가">얼마나 강한가</a> · <a href="#-수를-고르는-방법">수를 고르는 방법</a> · <a href="#-할-수-있는-것">할 수 있는 것</a> · <a href="#-조작법">조작법</a> · <a href="#-직접-실행하기">직접 실행하기</a></p>

<p align="center">읽을거리: <a href="https://oyueo-mm.github.io/RummikubAI/strategy/">루미큐브 잘하는 법</a> · <a href="https://oyueo-mm.github.io/RummikubAI/rules/">루미큐브 규칙</a> · <a href="https://oyueo-mm.github.io/RummikubAI/ai/">AI의 실력</a> · <a href="https://oyueo-mm.github.io/RummikubAI/en/">English</a></p>

> **English:** RummikubAI is a free, unofficial two-player Rummikub AI you can [play in your browser](https://oyueo-mm.github.io/RummikubAI/). We call it state of the art (SOTA) because it beat all 15 public Rummikub bots we could run, scoring 77.6–100.0% over 11,000 games. See [how it plays and the odds of a 30-point opening](https://oyueo-mm.github.io/RummikubAI/en/).

## <img src="docs/readme/art/h1.svg" height="30" align="top" alt=""> 얼마나 강한가

기본 AI인 Value Net이 각 상대와 둔 결과입니다. 같은 패로 자리를 바꿔 두 판씩 뒀습니다. 점수율은 승리를 1점, 무승부를 0.5점으로 계산하고, 막대 끝의 검은 선은 95% 신뢰구간입니다.

<!-- results:start -->
<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/readme/art/results-m-dark.svg"><source media="(max-width: 600px)" srcset="docs/readme/art/results-m-light.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/readme/art/results-dark.svg"><img src="docs/readme/art/results-light.svg" width="100%" alt="Value Net이 100판을 두면 이기는 판. adaptive-hoarder 상대 77.6%, lab-hoarder 상대 97.0%, tactician99 상대 98.0%, hoarder99 상대 98.0%, m5 상대 98.1%, monash 상대 99.5%, tactician 상대 99.7%, lab-hybrid 상대 99.8%, luvagu 상대 100.0%, kenequirosm 상대 100.0%, marcos-pimc 상대 100.0%, rummi-online 상대 100.0%, filiphalys02 상대 100.0%, marcos-saver 상대 100.0%, marcos-net 상대 100.0%, Patient 상대 97.0%, Hoarder 상대 97.9%, Exact Max 상대 99.8%, Strategic+ 상대 99.8%"></picture>

<details>
<summary>대국 수, 계산 시간, 시드 보기</summary>

**다른 사람이 만든 AI**

| 상대 | 점수율 | 95% 신뢰구간 | 대국 수 | 수당 평균 시간 (Value Net / 상대) |
| --- | ---: | ---: | ---: | ---: |
| adaptive-hoarder | 77.6% | 75.9–79.3% | 2,000판 | 235ms / 89ms |
| lab-hoarder | 97.0% | 95.5–98.5% | 400판 | 24ms / 0.9ms |
| tactician99 | 98.0% | 97.4–98.6% | 2,000판 | 21ms / 2ms |
| hoarder99 | 98.0% | 97.4–98.6% | 2,000판 | 16ms / 1.0ms |
| m5 | 98.1% | 97.2–99.0% | 800판 | 87ms / 9ms |
| monash | 99.5% | 98.5–100.0% | 200판 | 17ms / 238ms |
| tactician | 99.7% | 99.2–100.0% | 600판 | 15ms / 0.5ms |
| lab-hybrid | 99.8% | 99.3–100.0% | 400판 | 23ms / 3ms |
| luvagu | 100.0% | 99.0–100.0% | 400판 | 19ms / 19ms |
| kenequirosm | 100.0% | 99.0–100.0% | 400판 | 19ms / 5ms |
| marcos-pimc | 100.0% | 98.1–100.0% | 200판 | 19ms / 461ms |
| rummi-online | 100.0% | 99.0–100.0% | 400판 | 18ms / 18ms |
| filiphalys02 | 100.0% | 99.0–100.0% | 400판 | 18ms / 48ms |
| marcos-saver | 100.0% | 99.0–100.0% | 400판 | 14ms / 5ms |
| marcos-net | 100.0% | 99.0–100.0% | 400판 | 18ms / 2ms |

네이티브, 시드 99000000부터(6종)와 100000000부터(9종), [실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/52965810278). 전승한 상대의 구간은 Wilson 방식입니다. 웹의 신경망 10개 가운데 여럿은 adaptive-hoarder와 비슷하게 두는 연습 봇(Miser)과 함께 학습했으므로, 이 상대는 처음 보는 방식이 아닙니다. 상대의 출처, 규칙 차이, 재현 방법은 [외부 AI와 대결](bench/external/README.md)에 있습니다.

**이 저장소의 AI**

| 상대 | 점수율 | 95% 신뢰구간 | 대국 수 | 수당 평균 시간 (Value Net / 상대) |
| --- | ---: | ---: | ---: | ---: |
| Patient | 97.0% | 96.3–97.6% | 2,000판 | 29ms / 0.1ms |
| Hoarder | 97.9% | 97.2–98.6% | 2,000판 | 16ms / 0.1ms |
| Exact Max | 99.8% | 99.7–100.0% | 2,000판 | 18ms / 0.1ms |
| Strategic+ | 99.8% | 98.6–100.0% | 400판 | 35ms / 14ms |

Strategic+는 웹 엔진, 시드 69001400·69001500·69001600·69001700부터 각 100판이고 구간은 Wilson 방식입니다. 나머지는 네이티브, 시드 99640000·99650000·99660000부터입니다([실행](https://github.com/oyueo-mm/RummikubAI/actions/runs/52965810278)). 네 상대 중 Strategic+를 뺀 셋은 학습 때도 만난 상대입니다. 지금 AI는 바로 앞의 웹 AI와 맞붙어 52.0% [51.2, 52.8](2,394판)로 이겼습니다. 다만 이 표의 상대들에게는 전보다 덜 이깁니다([실험 기록](docs/research/EXPERIMENTS.md)).

기록 갱신일: 2026-12-31

</details>
<!-- results:end -->

- **SOTA라고 쓰는 기준:** 2인 대국에서, 우리가 찾아 직접 붙여 본 공개 AI 15종을 모두 이겼습니다. 가장 강한 adaptive-hoarder 상대로 77.6%, 나머지 14종 상대로는 97% 이상입니다.
- **점수가 내려간 까닭:** 2026-12-31에 웹의 AI를 바꿨습니다. 직전 AI는 adaptive-hoarder를 84.8%로 더 많이 이겼지만, 우리가 그 봇에 종반 증명기를 붙여 강하게 만든 상대에게는 44.9%로 졌습니다. 새 AI는 그 상대와 비기고(50.6% [49.0, 52.1]), 직전 AI를 52.0% [51.2, 52.8]로 이깁니다. 대신 원래의 adaptive-hoarder에게는 덜 이깁니다.
- **생각하는 시간:** adaptive-hoarder 상대로 우리가 한 수를 더 오래 생각했습니다(평균 235ms 대 89ms).
- **아직 재지 않은 것:** 공개되지 않은 AI, 상용 앱의 AI, 사람을 상대로 한 실력입니다. 찾았지만 붙이지 못한 공개 AI와 그 이유는 [외부 AI와 대결](bench/external/README.md)에 있습니다.

### 학습하며 강해진 과정

<!-- elo:start -->
<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/readme/art/elo-m-dark.svg"><source media="(max-width: 600px)" srcset="docs/readme/art/elo-m-light.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/readme/art/elo-dark.svg"><img src="docs/readme/art/elo-light.svg" width="100%" alt="학습 차수별 Elo. 1차 1,455, 2차 1,643, 5차 1,924, 6차 1,979, 8차 1,952, 9차 1,938, 10차 1,964, 11차 1,963, 12차 2,000, 13차 1,969, 14차 2,034, 15차 2,033, 16차 2,024, 17차 1,964, 18차 2,034, 19차 2,045, 20차 2,044. 지금 웹 2,153. 한 턴 최대 AI는 1,000, 가장 강한 외부 AI는 1,728이다."></picture>
<!-- elo:end -->

학습 차수마다 남긴 AI를 같은 탐색 조건에서 서로, 그리고 규칙 봇과 붙여 Elo를 매겼습니다. 100점 차이면 약 64%를 이긴다는 뜻입니다. 1차 1,455점에서 14차 2,034점까지 올랐습니다. 8차부터 11차까지는 6차를 넘지 못했고, 배우는 방법을 바꾼 14차가 6차를 처음 넘었습니다. 17차는 다시 6차 수준에 머물렀고, 18차(2,034점), 19차(2,045점), 20차(2,044점)는 14차와 오차 안입니다. 19차는 더미가 빈 뒤만 맡는 신경망이라, 그 전에는 6차, 10차, 14차 신경망의 평균을 함께 쓴 점수입니다. 지금 웹의 AI는 신경망 10개의 평균에 막는 수 찾기, 더 깊은 내다보기, 종반 규칙과 증명기를 더한 것으로 2,153점입니다. 직전 웹 AI의 2,170점보다 17점 낮습니다. 6차, 14차, 12월 26일과 28일의 웹 AI를 모두 이깁니다. 3, 4, 7차는 중간에 멈춰 점수가 없습니다.

점수는 상대 구성에 따라 달라지고, 체스 Elo나 사람의 실력과는 비교할 수 없습니다. 계산 방법과 한계는 [학습 차수별 Elo](docs/research/ELO.md)에, 종반과 실수까지 나누어 재는 성적표는 [AI의 실력을 재는 방법](docs/research/STRENGTH.md)에 있습니다.

### 직접 확인하기

Strategic+와의 첫 50판은 아래 명령으로 재현합니다. 2분쯤 걸리고, 50승이 나옵니다. 신경망 파일은 공개하지 않으므로 지금은 프로젝트 안에서만 돌릴 수 있고, 공개 사이트에서는 누구나 "매우 어려움"과 직접 둘 수 있습니다.

```bash
node bench/matchup.mjs 50 67000000 value-net strategic-plus
```

## <img src="docs/readme/art/h2.svg" height="30" align="top" alt=""> 수를 고르는 방법

루미큐브에서는 많이 내는 것이 늘 좋은 수는 아닙니다. 낸 타일은 상대도 쓸 수 있기 때문입니다. 이 AI는 사람의 기보 없이 자기 자신, 그리고 끝까지 참는 규칙 봇과 168만 판 넘게 두면서, 언제 내고 언제 참을지를 배웠습니다.

<!-- story:start -->
<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/readme/art/story-m-dark.svg"><source media="(max-width: 600px)" srcset="docs/readme/art/story-m-light.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/readme/art/story-dark.svg"><img src="docs/readme/art/story-light.svg" width="100%" alt="한 대국에서 두 AI의 손패 수. Value Net은 69턴에 44개 중 43개를 낼 수 있었지만 뽑았고, 71턴에 45개를 모두 내려놓았다. 상대는 10~20개 사이를 오간다."></picture>

맨 위 그림과 같은 대국입니다. Value Net은 낼 수 있는 차례에도 32번 뽑았습니다. 69턴에는 손패 44개 가운데 43개를 낼 수 있었는데도 뽑았고, 71턴에 남은 45개를 한 번에 내려놓고 이겼습니다.
<!-- story:end -->

<!-- think:start -->
<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/readme/art/think-m-dark.svg"><source media="(max-width: 600px)" srcset="docs/readme/art/think-m-light.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/readme/art/think-dark.svg"><img src="docs/readme/art/think-light.svg" width="100%" alt="69턴의 실제 국면. 손패 44개로 할 수 있는 수 66가지를 견준다. 뽑기는 이길 확률 99.5%, 3개 내기는 이길 확률 98.9%, 1개 내기는 이길 확률 98.9%, 43개 내기는 이길 확률 0.00%. AI는 뽑기를 고른다."></picture>
<!-- think:end -->

맨 위 대국의 69턴에 AI가 견준 수 가운데 네 가지입니다. 43개를 내면 이길 확률이 0.00%로 떨어진다고 보고, 한 장을 더 뽑는 쪽을 골랐습니다. AI가 보는 것은 자기 손패, 테이블, 상대의 타일 수처럼 사람도 볼 수 있는 정보뿐입니다.

1. **낼 수 있는 수를 찾습니다.** 정확 솔버가 테이블 전체를 다시 짜는 경우까지 따져, 가장 많이 내는 수와 특정 타일을 아끼는 수 등을 후보로 만듭니다.
2. **이길 확률을 예측합니다.** 작은 신경망 열 개가 각 수를 둔 뒤의 승률을 내고, 그 평균을 씁니다. 더미가 비면 그때만 맡는 열한 번째 신경망으로 바꿉니다(가중치 합계 약 178만 개). 뽑기도 하나의 수로 보고, 나올 수 있는 타일마다 승률을 구해 평균 냅니다.
3. **상대가 끝낼 위험을 뺍니다.** 유력한 8수마다 상대의 손패를 64가지로 가정해, 다음 차례에 전부 낼 수 있는 비율만큼 승률을 깎습니다.
4. **더미가 비면 끝까지 따집니다.** 그때는 보이지 않는 타일이 모두 상대의 손패입니다. 이기는 길을 증명할 수 있으면 그대로 두고, 아니면 남은 점수가 상대보다 적을 때 패스하고 많을 때 적게 내는 규칙을 따릅니다. 상대의 응수와 그다음 내 수까지 계산해 훨씬 나은 수가 보이면 그 수를 먼저 고릅니다.

솔버와 신경망은 Rust로 작성해 WebAssembly로 돌립니다. 솔버는 브라우저 안에서, 신경망은 서버에서 계산합니다. 학습한 신경망 파일은 공개하지 않습니다.

<details>
<summary>모델 13종 보기</summary>

| 모델 | 방식 |
| --- | --- |
| **Value Net** (매우 어려움) | 정확 솔버의 후보를 신경망이 평가하고, 상대가 끝낼 위험을 반영 |
| Exact Max (어려움) | 테이블 전체를 재배열해 매 턴 가장 많은 타일을 배치 |
| Belief Net | Value Net에 상대 손패 추론과 탐색을 추가한 실험 모델. Value Net보다 강하다고 확인되지 않음. 한 수에 오래 걸려 웹에서는 고를 수 없음 |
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

## <img src="docs/readme/art/h3.svg" height="30" align="top" alt=""> 할 수 있는 것

<!-- cards:start -->
<div align="center">

<a href="https://oyueo-mm.github.io/RummikubAI/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/art/card-ai-dark.svg"><img src="docs/readme/art/card-ai-light.svg" width="412" alt="AI와 플레이: 네 가지 난이도에서 고릅니다"></picture></a>
<a href="https://oyueo-mm.github.io/RummikubAI/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/art/card-watch-dark.svg"><img src="docs/readme/art/card-watch-light.svg" width="412" alt="AI 대국 관전: 두 AI의 손패와 예측 승률을 함께 봅니다"></picture></a>
<a href="https://oyueo-mm.github.io/RummikubAI/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/art/card-review-dark.svg"><img src="docs/readme/art/card-review-light.svg" width="412" alt="지난 대국 다시 보기: 한 턴씩 되짚고 AI의 리뷰를 봅니다"></picture></a>
<a href="https://oyueo-mm.github.io/RummikubAI/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/art/card-share-dark.svg"><img src="docs/readme/art/card-share-light.svg" width="412" alt="판 보내기: 링크를 받은 사람이 같은 패로 둡니다"></picture></a>
<a href="https://oyueo-mm.github.io/RummikubAI/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/art/card-two-dark.svg"><img src="docs/readme/art/card-two-light.svg" width="412" alt="사람과 플레이: 한 기기에서 손패를 가리며 번갈아 둡니다"></picture></a>
<a href="https://oyueo-mm.github.io/RummikubAI/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/art/card-compare-dark.svg"><img src="docs/readme/art/card-compare-light.svg" width="412" alt="AI 비교: AI 12종 중 둘을 골라 최대 100판을 붙입니다"></picture></a>

</div>
<!-- cards:end -->

![두 AI의 대국을 관전하는 화면. 아래쪽 Value Net이 손패를 모으다가 한 번에 내려놓고 이긴다.](docs/readme/spectate.gif)

AI는 사람처럼 잠깐 생각하고 조합을 하나씩 놓습니다. 하던 대국은 나중에 이어서 할 수 있고, 최근 30판은 기기에 남아 다시 볼 수 있습니다. 끝난 판은 **대국 리뷰**에서 매우 어려움 AI가 모든 수에 등급과 정확도를 매기고, 아쉬운 수에서는 AI라면 어떻게 뒀을지 테이블에 놓아 보여 줍니다. 기보는 파일로도 저장합니다. 루미큐브가 처음이라면 홈의 **규칙 보기**에서 타일 그림으로 규칙을 익힐 수 있습니다.

카드 속 승률 곡선은 맨 위 대국에서 AI가 예측한 값이고, AI 비교 결과는 시드 9000에서 실제로 둔 100판입니다.

## <img src="docs/readme/art/h4.svg" height="30" align="top" alt=""> 조작법

![AI와 플레이하는 화면. 위쪽에 테이블, 아래쪽에 내 손패가 있다.](docs/readme/play.png)

| 하고 싶은 것 | 방법 |
| --- | --- |
| 타일 내려놓기 | 테이블의 빈 곳이나 기존 조합으로 드래그 |
| 여러 타일 함께 옮기기 | 하나씩 눌러 선택한 뒤 드래그하거나, 놓을 곳을 누르기 |
| 이어진 타일 한꺼번에 집기 | 첫 타일을 길게 누르기. 오른쪽에 이어진 조합까지 집습니다. |
| 되돌리기 / 다시 실행 | `Ctrl`+`Z` / `Ctrl`+`Y` (Mac은 `Cmd`+`Z` / `Cmd`+`Shift`+`Z`) |
| 타일 뽑기 / 턴 완료 | `D` / `Enter` |
| 관전 재생 / 이전·다음 턴 | `Space` / `←` `→` |

배치하는 동안에는 미완성 조합을 두어도 됩니다. **완료**를 누를 때 테이블 전체와 첫 등록 30점을 검사합니다.

<details>
<summary>적용한 규칙</summary>

<!-- rules:start -->
<picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/readme/art/rules-m-dark.svg"><source media="(max-width: 600px)" srcset="docs/readme/art/rules-m-light.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/readme/art/rules-dark.svg"><img src="docs/readme/art/rules-light.svg" width="100%" alt="묶음: 같은 숫자, 다른 색 3~4개. 연속: 같은 색, 이어진 숫자 3개 이상. 첫 등록: 손패만으로 합이 30 이상"></picture>
<!-- rules:end -->

- 1~13 숫자 타일 네 가지 색이 두 벌씩, 조커 2개로 모두 106개입니다. 14개씩 받고 시작합니다.
- 같은 숫자의 서로 다른 색 3~4개, 또는 같은 색의 연속된 숫자 3개 이상이 조합입니다.
- 첫 등록은 손패만으로 30점 이상이어야 하고, 그 전에는 테이블의 타일을 움직일 수 없습니다.
- 손패를 먼저 비우면 이깁니다. 더미가 떨어지고 둘 다 낼 수 없으면 남은 숫자의 합이 작은 쪽이 이깁니다(조커는 30점).

</details>

## <img src="docs/readme/art/h5.svg" height="30" align="top" alt=""> 둔 판의 기록

웹에서 끝낸 판은 AI 학습에 쓰기 위해 이 프로젝트의 데이터베이스로 보냅니다. 6턴 이상 두고 그만둔 판도 포함됩니다.

- **보내는 것:** 나눠 받은 패, 둔 수, 걸린 시간, 상대, 둔 날짜와 시각, 오늘의 판 번호, 결과
- **보내지 않는 것:** 이름이나 계정 같은 개인 정보, 실력 점수
- **끄는 방법:** 홈 화면의 **둔 판을 이름 없이 AI 학습에 보내기**를 해제하면 됩니다. 직접 실행한 버전에서는 보내지 않습니다.

지금 배포된 AI는 이 기록으로 학습하지 않았습니다.

## <img src="docs/readme/art/h6.svg" height="30" align="top" alt=""> 직접 실행하기

빌드나 패키지 설치가 필요 없습니다. 웹 서버만 띄우면 됩니다. "매우 어려움"과 대국 리뷰는 공개 사이트에서만 됩니다. 학습한 신경망이 필요한 시험과 대국은 그 파일이 없으면 실행되지 않습니다.

```bash
git clone https://github.com/oyueo-mm/RummikubAI.git
cd RummikubAI
python3 -m http.server 8000   # http://localhost:8000
npm test                      # 웹 엔진 시험, Node.js 20 이상 (일부는 신경망 파일 필요)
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
- 학습 차수별 Elo: [`docs/research/ELO.md`](docs/research/ELO.md)의 표를 고친 뒤 `node scripts/readme/elo.mjs`
- 기본 AI가 바뀌면: `hero.mjs`(첫 그림), `story.mjs`(손패 그래프와 설명), `think.mjs`(수를 고르는 과정, Rust 필요), `cards.mjs`(기능 카드와 규칙)
- 색, 글자, 타일 모양: [`scripts/readme/art.mjs`](scripts/readme/art.mjs)에서 고친 뒤 위의 스크립트를 모두 실행
- 화면이 바뀌면: `node scripts/readme/capture.mjs` (Playwright, ffmpeg, 신경망 파일 필요)

</details>

### 저장소 구조

| 경로 | 내용 |
| --- | --- |
| [`app.js`](app.js), [`ui/`](ui), [`styles.css`](styles.css) | 화면과 조작 |
| [`pages/`](pages), [`scripts/pages.mjs`](scripts/pages.mjs) | 검색으로 들어오는 안내 글, 사이트맵 |
| [`engine.js`](engine.js) | 게임 규칙과 AI 모델 목록 |
| [`core/`](core) | Rust 솔버, 가치망, 탐색, 학습 |
| [`research/`](research) | WebAssembly 연결부와 이전 연구 모델 |
| [`bench/`](bench) | 모델끼리의 대국, 외부 AI와의 대국 |
| [`tests/`](tests), [`e2e/`](e2e) | 규칙과 AI 시험, 실제 브라우저 시험 |
| [`docs/research/`](docs/research/README.md) | 시도한 기법과 실험 결과, 실패한 것 포함 |
| [`.context/`](.context) | 연구 노트와 개발 인수인계 |

## <img src="docs/readme/art/h7.svg" height="30" align="top" alt=""> 한계

- 2인 대국만 지원합니다. 온라인 대전과 3~4인 대국은 없습니다.
- 조커 회수처럼 판본마다 다른 규칙은 구현하지 않았습니다.
- 솔버는 한 색에서 같은 숫자를 지나는 연속 조합이 세 개 겹치는 드문 경우를 다루지 않습니다.

무엇을 시도했고 무엇이 실패했는지는 [연구 기록](docs/research/README.md), 앞으로의 연구 계획은 [2인전 로드맵](.context/ROADMAP_2P_SOTA.md), 지금까지의 변경은 [버전 기록](CHANGELOG.md)에 있습니다.

## <img src="docs/readme/art/h8.svg" height="30" align="top" alt=""> 참고한 것

- 솔버는 [van Rijn 외, The Complexity of Rummikub Problems](https://arxiv.org/abs/1604.07553)의 동적 계획법에 조커와 30점 첫 등록을 더한 것입니다.
- 상대가 끝낼 위험을 계산하는 방법은 [ngh3651/rummikub-master](https://github.com/ngh3651/rummikub-master)의 `m5`를 참고했습니다.

<!-- invite:start -->
<p align="center"><a href="https://oyueo-mm.github.io/RummikubAI/?hard"><picture><source media="(max-width: 600px)" srcset="docs/readme/art/invite-m.svg"><img src="docs/readme/art/invite.svg" width="100%" alt="이제 여러분 차례입니다. 매우 어려움에 도전해 보세요."></picture></a></p>
<!-- invite:end -->

## <img src="docs/readme/art/h9.svg" height="30" align="top" alt=""> 라이선스

아직 라이선스를 정하지 않았으며 모든 권리는 작성자에게 있습니다. 공식 Rummikub 제품과 무관한 독립 연구 프로젝트입니다. 글꼴 [Pretendard와 Rubik](fonts)은 SIL Open Font License를 따릅니다.
