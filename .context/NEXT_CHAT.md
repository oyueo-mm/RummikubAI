# RummikubAI — 새 세션 인수인계 (2026-12-28)

이 문서만 읽고 이어 갈 수 있게 썼다. 수치와 시드의 원본은 [실험 기록](../docs/research/EXPERIMENTS.md)이고, 필요한 구간만 찾아 읽는다. 그 전의 인수인계는 [HISTORY.md](HISTORY.md)에 있다.

## 지금 웹 AI ("매우 어려움", 12월 28일 배포)

- 더미가 빌 때까지: r6pool, r10fleet, r14fleet의 평균으로 채점하고 상위 8수에 상대가 끝낼 확률을 곱한다(`Agent::choose_safe`).
- 더미가 빈 뒤: 전용 신경망 r19b로 내 5수와 상대 응수 2개씩을 따라간 뒤 내 가장 좋은 수를 평가한다(`endgame::play_out`).
- 네 신경망이 `core/weights/value.bin` 하나에 있다. **대국기에서 웹과 똑같이 두는 설정은 `deep:weights/value.bin:5-2:300000`이다.** `safe:weights/value.bin:64:8:8`은 얕게 봐서 더 약하다.
- 직전 웹 AI는 `safe:pool/ship3.bin:64:8:8`. 새 AI가 54.4% [53.1, 55.7]로 이겼다(확정 2,400판). Miser에게는 84.6%.

## 최근 결과

| 학습 | 결과 |
| --- | --- |
| 18차 (가이드, 고르지 않은 수도 배움) | 직전 웹 AI에게 49.5%. 평균에 넣어도 이득 없음 |
| 19차 (더미가 빈 뒤 전용) | 가이드가 있는 r19b만 51.2% [50.4, 52.1]. 깊은 내다보기와 함께 배포 |
| 20차 r20a (배포판과 18차가 가이드) | 직전 웹 AI에게 48.2%. 이득 없음 |
| 20차 r20b (r16fleet에서 시작) | 직전 웹 AI에게 46.9% [44.8, 49.0], Miser에게 80.4%. 단독으로 이득 없음 |

## 다음에 할 일

0. **진행 중 (2026-12-28, 브랜치 `claude/project-thread-5qeya4`):** 21차 학습(run 52294786745, 10대, 240분)과 20차를 평균에 넣은 선별(두 번째 선별, `arena.json`, 시드 36720000~36725000). 새 종반 후보 `endgame::sheds`는 신경망 그대로는 50.7%로 이득이 없었다. 대국기에서 `web19:`는 이 후보 없이 지금 웹과 똑같이 두고, `deep:`는 후보를 넣어 둔다. GPT 답의 검증 결과는 실험 기록에 있다.
1. **20차를 평균에 넣어 재기.** 더미가 남은 구간의 신경망만 바꾼다. 예: `deep:pool/r14fleet.bin+pool/r18fleet.bin+pool/r20a.bin+pool/r20b.bin@pool/r19b.bin:5-2:300000`, `deep:pool/ship3.bin+pool/r20a.bin+pool/r20b.bin@pool/r19b.bin:5-2:300000`. 상대는 지금 웹 AI, 선별 시드 36700000~.
2. **21차: 종반 전용 신경망을 깊은 내다보기로 다시 가르치기.** 코드(`DEEP`, `Agent::exact`)와 설정은 준비됐고 짧은 시험까지 했다. 설정은 프로젝트 파일 `private-weights/next-fleet21.json`이고, `core/experiments/fleet.json`에 넣어 올리면 시작한다. 표본이 19차보다 약 3배 느리게 쌓이므로(로컬 측정) 서버 16대를 권한다. 기준: 웹 설정에서 종반 신경망만 바꿔 지금 웹 AI를 이기는가.
3. **GPT의 답.** 호호가 프로젝트 파일 `gpt/question-round21.md`를 GPT에 물어 답을 가져올 수 있다. 수치와 증명은 직접 확인한 뒤에 쓴다.
4. 그 뒤 후보: 더미가 5~15장 남은 구간을 종반 탐색의 값으로 가르치기, 6장·7장·임의 장수 조건을 후보 만들기와 타일 보유에 쓰기(아직 연구하지 않음), 17차가 약해진 까닭을 가이드만 바꿔 확인하기(지금은 추정).

이미 이득이 없던 것(다시 하기 전에 기록을 볼 것): 더미가 남았을 때의 탐색, 상대 패 추정, 색 바꾸기 평균, 뽑기 운 빼기, 가이드 없는 학습, 종반에서 넓게 보기.

## 실험하는 법

- 무거운 학습과 대국은 GitHub 무료 서버로 한다. `core/experiments/fleet.json`(학습)이나 `arena.json`(대국)을 고쳐 올리면 시작한다. **워크플로는 `claude/project-thread-ow4sqk`와 `research/**` 브랜치에서만 저절로 돈다.** 다른 브랜치에서 일하면 `research/이름`을 쓴다.
- 학습을 두 개 함께 돌리려면 두 번째 커밋 메시지에 `[fleet-test]`를 넣는다. 학습과 대국은 합쳐 16대까지.
- 결과: `node scripts/harness/runs.mjs <run id>`. 학습한 신경망은 실행마다 생기는 프리릴리스 `fleet-<run id>`에 서버별로 암호화돼 있다. 받아서 `seal.sh open`, `average`, `weights.sh close`를 거쳐 `core/pool`에 넣는다.
- 가중치를 열려면 `WEIGHTS_KEY`가 있어야 한다(AGENTS.md의 "가중치"). `core/pool`과 백업 `private-weights/`에 모든 차수가 있다.
- **다음에 쓸 시드:** 선별 36700000~, 확정 58700000~, 웹 엔진 69001000~, 로컬 49340000~, 학습 75000000000~(21차 설정은 74000000000).
- 웹 AI를 바꿀 때: 새 시드로 확정(기준을 먼저 적기) → 따로 맡긴 검증 → `bundle`로 `value.bin`을 만들고 `weights.sh close` → 엔진을 바꿨으면 `core/build.sh` → `npm test`, `npm run test:browser` → `main`. 그러면 서버 배포와 `server/check.mjs`의 대조가 저절로 돈다. `value.bin`에 종반 신경망이 들어 있으면 `bundle`에는 묶기 전의 파일들을 준다(`ship3.bin`과 `r19b.bin`).
- 더미가 빈 뒤 실제 서버의 가장 긴 응답은 4.8초였다. 페이지는 8초에 포기하므로 더 느리게 만들지 않는다.
