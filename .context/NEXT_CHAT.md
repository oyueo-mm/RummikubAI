# RummikubAI — 새 세션 인수인계 (2026-12-28)

이 문서만 읽고 이어 갈 수 있게 썼다. 수치와 시드의 원본은 [실험 기록](../docs/research/EXPERIMENTS.md)이고, 필요한 구간만 찾아 읽는다. 그 전의 인수인계는 [HISTORY.md](HISTORY.md)에 있다.

## 지금 웹 AI ("매우 어려움", 12월 29일 배포)

- 더미가 빌 때까지: r6pool, r10fleet, r14fleet의 평균으로 채점하고 상위 8수에 상대가 끝낼 확률을 곱한다(`Agent::choose_safe`).
- 더미가 빈 뒤: 전용 신경망 r19b로 내 5수와 상대 응수 2개씩을 따라간 뒤 내 가장 좋은 수를 평가한다(`endgame::play_out`).
- **그 전에 증명기(`core/src/proof.rs`)가 묻는다.** 더미가 비고 둘 다 등록했으면 필승을 두고, 지는 것이 증명된 수를 피하고, 못 푼 것만 신경망이 둔다(`endgame::proven`). 12월 28일의 웹 AI에게 확정 2,400판 57.1% [55.8, 58.3]. 29일 오후에 한 수에 1,800만까지 계산을 더 쓰게 해(`EXTRA`) 그 직전 웹을 확정 2,400판 **52.5% [51.5, 53.5]**로 이겼다.
- 네 신경망이 `core/weights/value.bin` 하나에 있다. **대국기에서 웹과 똑같이 두는 설정은 `prove:weights/value.bin:5-2:300000:3000000:18000000`이다.** 29일 오전의 웹 AI는 끝의 `:18000000`이 없는 것이다. 증명기가 없는 28일의 웹 AI는 `web19:weights/value.bin:5-2:300000`(= `deep:`). `safe:weights/value.bin:64:8:8`은 얕게 봐서 더 약하다.
- 그 전 웹 AI는 `safe:pool/ship3.bin:64:8:8`. 신경망 넷을 묶은 AI가 54.4% [53.1, 55.7]로 이겼다(확정 2,400판). Miser에게는 84.6%.

## 최근 결과

| 학습 | 결과 |
| --- | --- |
| 18차 (가이드, 고르지 않은 수도 배움) | 직전 웹 AI에게 49.5%. 평균에 넣어도 이득 없음 |
| 19차 (더미가 빈 뒤 전용) | 가이드가 있는 r19b만 51.2% [50.4, 52.1]. 깊은 내다보기와 함께 배포 |
| 20차 r20a (배포판과 18차가 가이드) | 직전 웹 AI에게 48.2%. 이득 없음 |
| 20차 r20b (r16fleet에서 시작) | 직전 웹 AI에게 46.9% [44.8, 49.0], Miser에게 80.4%. 단독으로 이득 없음 |

## 다음에 할 일

0. **진행 중 (2026-12-29 오후, 브랜치 `claude/project-thread-5qeya4`):** 23차. 더미가 빈 뒤의 신경망을, 증명기가 승패를 푸는 순간 판을 끝내고 그 정확한 결과로 가르친다([학습](https://github.com/oyueo-mm/RummikubAI/actions/runs/52426843800), 시드 77000000000). 종반 신경망만 바꿔 지금 웹 AI와 선별한다. 22차는 다섯 설정이 48.1~51.5%로 실패했다(r22a, r22b는 `core/pool`).
3. **GPT의 답.** 호호가 프로젝트 파일 `gpt/question-round21.md`를 GPT에 물어 답을 가져올 수 있다. 수치와 증명은 직접 확인한 뒤에 쓴다.
4. 그 뒤 후보: 더미가 5~15장 남은 구간을 종반 탐색의 값으로 가르치기, 6장·7장·임의 장수 조건을 후보 만들기와 타일 보유에 쓰기(아직 연구하지 않음), 17차가 약해진 까닭을 가이드만 바꿔 확인하기(지금은 추정).

이미 이득이 없던 것(다시 하기 전에 기록을 볼 것): 더미가 남았을 때의 탐색, 상대 패 추정, 색 바꾸기 평균, 뽑기 운 빼기, 가이드 없는 학습, 종반에서 넓게 보기.

## 실험하는 법

- 무거운 학습과 대국은 GitHub 무료 서버로 한다. `core/experiments/fleet.json`(학습)이나 `arena.json`(대국)을 고쳐 올리면 시작한다. **워크플로는 `claude/project-thread-ow4sqk`와 `research/**` 브랜치에서만 저절로 돈다.** 다른 브랜치에서 일하면 `research/이름`을 쓴다.
- 학습을 두 개 함께 돌리려면 두 번째 커밋 메시지에 `[fleet-test]`를 넣는다. 학습과 대국은 합쳐 16대까지.
- 결과: `node scripts/harness/runs.mjs <run id>`. 학습한 신경망은 실행마다 생기는 프리릴리스 `fleet-<run id>`에 서버별로 암호화돼 있다. 받아서 `seal.sh open`, `average`, `weights.sh close`를 거쳐 `core/pool`에 넣는다.
- 가중치를 열려면 `WEIGHTS_KEY`가 있어야 한다(AGENTS.md의 "가중치"). `core/pool`과 백업 `private-weights/`에 모든 차수가 있다.
- **다음에 쓸 시드:** 선별 36870000~, 확정 58790000~, 웹 엔진 69001000~, 로컬 49347000~, 학습 78000000000~.
- **새 AI의 성적표:** `node scripts/harness/scorecard.mjs plan "AGENT" 88300000`으로 `measure.json`을 쓰고 `research/measure-이름` 브랜치에 올린다. 결과는 `scorecard.mjs read <run id>`. 읽는 법은 `docs/research/STRENGTH.md`. 다음 성적표 시드는 88305000부터 5,000개씩.
- 웹 AI를 바꿀 때: 새 시드로 확정(기준을 먼저 적기) → 따로 맡긴 검증 → `bundle`로 `value.bin`을 만들고 `weights.sh close` → 엔진을 바꿨으면 `core/build.sh` → `npm test`, `npm run test:browser` → `main`. 그러면 서버 배포와 `server/check.mjs`의 대조가 저절로 돈다. `value.bin`에 종반 신경망이 들어 있으면 `bundle`에는 묶기 전의 파일들을 준다(`ship3.bin`과 `r19b.bin`).
- 더미가 빈 뒤 실제 서버의 가장 긴 응답은 4.8초였다. 페이지는 15초에 포기한다. 더 느리게 만들지 않는다.
