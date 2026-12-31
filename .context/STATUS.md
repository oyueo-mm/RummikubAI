# RummikubAI — 최신 구현·연구 상태 (2026-11-24)

## 2026-12-26 신경망을 서버로 옮김 v2.3 (최신)

- `value-net`(매우 어려움)과 대국 리뷰는 Vercel 함수(`server/`, 무료 요금제, 서울)가 계산한다. 페이지에는 가중치가 없다. 나머지 AI와 배치 계산은 기기의 WASM(`research/rummi-data.js`, 가중치 없음)이 한다. 옮길 때는 `research/remote.js`의 `SERVER` 한 줄을 바꾼다. `server/handler.js`는 Request→Response라 다른 곳에서도 돈다.
- 흐름: `ui/turn.js` `takeTurn` → `research/remote.js`(질문 최대 4개를 한 요청으로, 3번까지 다시 시도, 실패하면 반으로 나눔) → `server/handler.js`(검사, 주소마다 하루 2,000국면, 그중 리뷰 채점은 800국면까지, 답) → `takeAiTurn(..., decision)`이 규칙을 다시 검사한다. 서버로는 두는 쪽이 볼 수 있는 정보만 간다.
- 서버가 답하지 않으면 "다시 시도" 또는 "어려움 AI로 이어 하기"(`tape.swap`, 전적과 실력 점수에서 뺌). 오늘의 판은 다시 시도만 된다.
- 가중치는 `core/weights/*.bin.enc`(암호화)로 저장한다. 읽으려면 `WEIGHTS_KEY`를 두고 `sh scripts/harness/weights.sh`. 새 가중치는 `weights.sh close core/weights/NAME.bin`. `*.bin`은 git이 무시한다. Node에서는 `server/weights.mjs`의 `useWeights()`.
- `belief-net`은 웹에서 뺐다(`PAGE_MODELS`). 한 수가 최대 24초라 무료 계산량을 너무 많이 쓴다. Node에서는 그대로 쓴다.
- **계산량 상한:** Vercel 무료 한도(CPU 월 4시간)는 계정 전체가 함께 쓰고, 넘으면 호호의 다른 사이트까지 멈출 수 있다. `server/budget.js`가 실제 CPU 시간을 Firebase(`cpu/<비밀 이름>`)에 더해 하루 30분, 최근 30일 2시간이면 스스로 쉰다. 계수기가 고장 나도 쉰다. 배포판으로 116국면에 2.3초(이 컴퓨터). 규칙은 `database.rules.json`.
- **저장소를 옮김(2026-12-26):** 옛 태그와 닫힌 PR에 남은 가중치를 숨기려고 이 저장소를 새로 만들었다. 옛 저장소는 `RummikubAI-old`(비공개)이고, 그 전의 실행 기록, PR, 릴리스 링크는 그쪽 것이라 밖에서는 열리지 않는다. 비밀값은 `WEIGHTS_KEY`와 `VERCEL_TOKEN`만 옮겼다(Modal을 다시 쓰려면 `MODAL_TOKEN_ID`, `MODAL_TOKEN_SECRET` 필요).
- 배포는 `.github/workflows/server.yml`(비밀값 `VERCEL_TOKEN`, 프로젝트 `tile-ai-server`만 건드린다). 배포할 때마다 `server/check.mjs`가 실제 서버의 수를 이 저장소의 AI와 대조한다. **AI를 바꾸면 웹보다 서버가 먼저 바뀐다.**
- **실제 서버 확인(2026-12-26):** `https://tile-ai-server.vercel.app/api/move`, 서울(icn1). 세 판 92수에서 기기의 AI와 다른 답 0, 미국 러너에서 잰 왕복 중앙값 0.31초, 가장 길 때 1.4초. 가중치가 든 서버 파일 경로는 모두 404, `/_src`는 로그인 화면으로 넘어간다. Firebase `cpu` 규칙은 콘솔에 게시했다. 콘솔이 삼항식에 형 경고를 보이지만 게시와 기록은 된다.

## 2026-12-31 더미가 빈 뒤를 규칙과 증명기로 둠 (웹 AI 교체)

- `Rival::shipped`(`core/src/rival.rs`)를 `endgame::play_out`이 쓴다. 직전 웹에게 52.5% [51.9, 53.1]와 52.0% [51.2, 52.8](4,800판과 2,394판), 강화한 Adaptive Hoarder에게 44.9%에서 49.5~50.6%로. 원본 규칙(84.4→79.6%)과 Miser(86.6→79.7%)에게는 내려갔다. 가중치와 화면은 그대로다.
- `npm test`, `cargo test`, `npm run test:browser`, 따로 맡긴 검증 두 번 통과. **다시 잰 결과:** Elo 2,153 ±11(직전 2,170), Miser 77.4%, 공개 AI 15종을 모두 이기지만 원본 Adaptive Hoarder는 84.8%에서 77.6% [75.9, 79.3]로 내려갔다. 리드미, 사이트, 실력 점수(`ui/rating.js`)는 이 값을 쓴다.

## 2026-12-31 공개 AI 20종의 Elo 순위표

- 공개 AI끼리도 붙여(새 대국 34,328판) 한 눈금에 놓았다. 강화한 Adaptive Hoarder 2,196, 우리 웹 AI 2,170, 원본 Adaptive Hoarder 1,937, 그다음 1,609. `bench/external/README.md`의 14·15차, 대진과 계산은 `bench/external/league.py`. 웹 AI와 화면은 바꾸지 않았다.

## 2026-12-31 강화한 상대에게 웹 AI가 짐

- 공개 AI Adaptive Hoarder의 규칙을 다시 쓰고(`core/src/rival.rs`, `versus`의 `strong:`) 우리 증명기와 늦은 첫 등록을 붙이자, 신경망 없이 지금 웹 AI를 이겼다. 우리 44.9% [43.2, 46.6](확정 2,000판). 증명기만 붙이면 50.7% [48.7, 52.7]. 웹 AI, 엔진, 화면은 바꾸지 않았다. [기록](../bench/external/README.md)
- RummySolver에 원본 기본값인 120초를 줘도 우리 99.8%(400판).

## 2026-12-30 더 빠른 결정 그래프 증명기를 웹 AI에 넣음 (저녁)

- 그래프를 만들 때 필요 없는 부분을 버린다(`block.rs`, `cover.rs`, `proof.rs`). 직전 웹에게 확정 4,800판 53.5% [52.9, 54.0], 한 수 시간 0.91배. `EXTRA`는 1,600만. Elo 2,170 ±11(아침의 웹 2,160과 오차 안), Miser 84.9%. 실력 점수(`ui/rating.js`)도 이 값을 쓴다.
- `npm test`, `cargo test`, 따로 맡긴 검증 통과. 화면은 바꾸지 않았다.

## 2026-12-30 결정 그래프 증명기를 웹 AI에 넣음

- 증명기가 막는 부분을 그래프로 한 번 만들어 쓴다(`core/src/block.rs`, `proof.rs`). 29일 저녁의 웹에게 확정 4,800판 52.2% [51.4, 52.9], 한 수 시간 1.00배. 계산량은 `endgame::PROOF` 100만, `EXTRA` 800만, 한 수를 채점하는 `JUDGE` 300만. 새 Elo는 미측정.
- `npm test`와 `cargo test`, 따로 맡긴 검증 두 번 통과. 화면은 바꾸지 않아 `test:browser`는 CI에서만 돌린다.

## 2026-12-30 신경망 10개의 평균을 웹 AI에 넣음

- 더미가 빌 때까지 채점하는 신경망을 3개에서 10개의 평균으로 늘렸다. 확정 9,600판 51.8% [51.0, 52.6], Miser 85.4%. 엔진 코드는 바뀌지 않았고 `core/weights/value.bin`만 바뀌었다. 같은 날 아침의 새 증명기까지 합쳐 잰 Elo는 2,160 ±11이고 실력 점수(`ui/rating.js`)도 이 값을 쓴다.
- `npm test` 165개와 `cargo test` 통과, 따로 맡긴 검증 통과. 화면은 바꾸지 않아 `test:browser`는 돌리지 않았다.

## 2026-12-29 검색 노출 (안내 글, 사이트맵)

- `pages/*.html`(규칙, 이기는 법, AI의 실력, 영어)을 `scripts/pages.mjs`가 배포할 때 정적 HTML로 만든다. 로컬 `http.server`에는 없다. `sitemap.xml`, `llms.txt`, 구조화 데이터도 여기서 나온다. 대결 표와 판 수는 `results.json`에서 읽고, 설명문의 숫자는 `tests/pages.test.js`가 대조한다.
- **글을 고치면 그 파일 첫 줄의 `updated`를, `index.html`의 글을 고치면 `HOME_UPDATED`를 바꾼다.** 배포 뒤 날짜가 바뀐 주소만 네이버와 Bing에 알린다(`scripts/indexnow.mjs`, IndexNow).
- `robots.txt`는 도메인 맨 위에만 둘 수 있어 `oyueo-mm/oyueo-mm.github.io` 저장소에 있다(모두 허용). 두 사이트의 사이트맵 줄이 있다. 네이버 소유 확인 파일도 거기에 있다.
- 공식 제품이 아니라는 문구가 모든 페이지에 있어야 한다(시험이 확인). 가짜 평점이나 후기는 구조화 데이터에 넣지 않는다.
- 2026-12-30 구글 확인: 첫 화면만 등록됨. "루미큐브 AI 대전" 7번째, "최고 성능 루미큐브 인공지능" 1번째, "루미큐브 AI"는 2페이지까지 없음(로그인한 크롬, 한 번 잼). "이기는 법" 검색 결과의 제목이 대부분 "잘하는 법"이라 전략 글 제목에 그 표현을 넣었다.
- 2026-12-30 호호의 요청으로 "루미큐브 SOTA", "Rummikub SOTA"로도 찾히게 첫 화면, `ai/`, `en/`, README에 SOTA를 넣었다. 쓰는 곳마다 범위(직접 붙여 본 공개 2인용 AI)와 결과 링크를 가까이 둔다. 그 전에는 사이트에 SOTA라는 말이 없었고 두 검색어 모두 첫 페이지에 없었다. 외부 AI에게 지면 이 표현을 고친다.

## 2026-12-29 새 종반 증명기

- 증명기가 손패의 막는 부분을 한꺼번에 뽑는다(`Cover::parts`, `proof::Stock`). 직전 웹에게 확정 54.7% [53.7, 55.8](2,400판), 한 수 시간 0.86배. 계산량은 `endgame::PROOF` 100만, `EXTRA` 1,200만. 새 Elo는 미측정이라 실력 점수(`ui/rating.js`)는 그대로다.
- `rummi-data.js`는 함수 이름을 빼서(`strip`) 396KB다. 한도는 40만 자.
- `npm test`와 `cargo test` 통과. 화면은 바꾸지 않아 `test:browser`는 돌리지 않았다.

## 2026-12-29 증명기에 계산을 더 줌

- 웹 AI의 종반 증명기가 한 수에 1,800만까지 계산을 더 쓴다(`endgame::EXTRA`). 확정 52.5% [51.5, 53.5](2,400판). 이 AI의 Elo는 2,120이다.
- `npm test` 통과. `npm run test:browser`는 첫 실행에서 24개 중 2개가 클릭 대기 시간을 넘겼고, 파일을 바꾸지 않은 두 번째 실행에서 모두 통과했다. 첫 실행이 느렸던 원인은 확인하지 않았다.

## 2026-12-29 성적표와 새 Elo

- 실력을 재는 방법을 정했다(`docs/research/STRENGTH.md`). 지금 웹 AI(12월 29일 저녁)는 2,140점이고 실력 점수(`ui/rating.js`)도 이 값을 쓴다.
- 대국기의 AI 이름 해석은 `core/src/player.rs`로 옮겨 `arena`와 `bench`가 함께 쓴다.

## 2026-12-29 종반 증명기를 웹 AI에 넣음

- 더미가 비고 둘 다 등록한 뒤에는 `endgame::play_out`이 `proof::Prover`에 먼저 묻는다. 리뷰의 `weigh`도 같다. 확정 57.1% [55.8, 58.3](2,400판), 표와 방법은 `docs/research/EXPERIMENTS.md`의 "종반 정리의 검증과 증명기".
- 신경망 파일은 그대로다. 등록 전, 더미가 남은 동안, 어려움 이하의 AI는 바뀌지 않았다.

## 2026-12-28 사이트, 서버, 기보 저장소, GitHub 작업 강화

- 전체 그림, 한계, 키 교체 절차는 `SECURITY.md`. 기보 흐름: `ui/collect.js` → AI 서버(`{v:1,game}`) → `cleanRecord`(다시 두어 확인, 아는 항목만) → `server/games.js`. 422만 최종 거절이고 나머지는 기기에 남겨 다시 보낸다.
- `index.html`의 보안 정책 때문에 외부 주소, 인라인 스크립트, `data:` 그림은 막힌다. 서버 주소를 옮기면 `connect-src`도 바꾼다(시험이 잡는다).
- **2026-12-28 20:40 KST** 새 `database.rules.json`을 콘솔에 게시했다. 새 기보는 `inbox/<비밀 이름>`에, 옛 기보는 `games`에 있고 `games.mjs`는 둘 다 읽는다. 서버를 거친 저장과 낯선 읽기 거절을 확인했다. 낯선 쓰기 거절은 규칙의 글로만 확인했고 직접 시도하지 않았다. Vercel 방화벽의 1분 120회 제한도 켰다. GitHub에는 `main` 삭제·강제 푸시 금지 규칙("keep main")과 비밀값 검사(찾기, 푸시 막기)를 켰다.

## 2026-12-28 AI 파일 보호 점검과 강화

- **점검(키 없는 공격자 기준):** 공개 레포 전체 445커밋·25개 브랜치·태그, 릴리스 자산 52개, 끝난 CI 로그, 사이트, AI 서버에서 키와 평문 가중치는 나오지 않았다. 옛 프리릴리스와 positions-r2l60은 404, 옛 레포는 비공개. 암호는 AES-256-CBC, PBKDF2 20만 번, 파일마다 소금, 64자 무작위 키라 대입은 불가능하다. CBC라 변조 검출은 없지만 비밀 유지와는 무관하다.
- **막은 것:** 서버는 둔 수만 돌려주고 승률(`value`)은 리뷰 채점에만 준다. 주소당 하루 2,000국면, 채점은 800국면(`server/handler.js`). 모든 액션을 커밋 번호로 고정하고 Vercel 도구도 69.10.0으로 고정했다. 비밀값은 그것을 쓰는 단계에만 준다(`server.yml`, `modal.yml`). CI 브라우저 작업은 설치가 끝난 뒤에 가중치를 연다. 가중치를 공개 로그에 출력하던 `arena.yml`의 `export` 작업과 `fetch-weights.mjs`를 없앴다. `tests/server.test.js`가 저장소의 가중치 파일이 모두 암호문인지, 키가 어떤 파일에도 없는지 검사한다.
- **남은 한계:** 서버의 답을 대량으로 모아 흉내 내는 것은 완전히 막을 수 없다. 주소를 바꿔 가며 물으면 하루 상한은 계정 전체 CPU 30분(약 9,000국면)뿐이다. 키 하나가 모든 차수를 지킨다.

## 2026-12-28 2인전 AI의 4인전 실력 (측정만)

- 배포판을 4인전에 그대로 넣으면 Greedy 셋 62.2%, Hoarder 셋 17.2%, Patient 셋 23.2%, Miser 셋 13.0%, 섞인 셋 29.4%(확정 각 2,000판, 같은 실력이면 25%). 표와 원인은 `docs/research/EXPERIMENTS.md`의 "2인전 AI를 4인전에 그대로 넣기".
- 도구는 `core/src/bin/multi.rs`. 사용한 시드: 85000000~85000124, 86000000~86400499, 점검 79900000~79900399.
- 웹과 규칙 엔진에는 4인전이 없다.

## 2026-12-25 학습 차수별 Elo

- 1~11차의 Elo를 `docs/research/ELO.md`에 공개했다. 그 뒤 12~20차와 웹의 AI 둘을 더했다. 6차 1,979, 8~11차 1,938~1,964, 12차 2,000, 13차 1,969, 14차 2,034, 15차 2,033, 16차 2,024, 17차 1,964, 18차 2,034, 19차 2,045, 20차 2,044, 2026-12-26의 웹 2,019, 지금 웹(2026-12-28) 2,070. 공개한 점수는 고정하고 새 AI의 점수만 맞춘다.
- 새 차수를 더할 때는 시드 88000000부터 쓰고, 절댓값보다 6차와의 차이와 구간으로 말한다.

## 2026-12-26 오늘의 판과 실력 점수 v2.2

- `ui/daily.js`: 날짜 번호로 패를 만들고(한국 자정, 1번 = 2026-12-26) 결과, 연속 기록, 링크(`#d=번호-결과`), 보낼 글을 만든다. 서버는 쓰지 않는다. **`dailyGame`의 시드 식이나 `createGame`의 섞는 순서를 바꾸면 이미 보낸 링크의 패가 달라진다**(`tests/daily.test.js`가 막는다).
- `ui/rating.js`: Glicko-1. 난이도별 점수와 근거는 `docs/research/PLAYER_RATING.md`. **기본 AI를 바꾸면 `value-net`의 점수도 고친다.** 그날의 AI가 바뀌면 같은 날 둔 사람끼리 상대가 달라지므로 자정 무렵에 올리는 편이 낫다.
- 기기 저장: `rummikubai-daily`, `rummikubai-rating`. 기보에는 `daily`(판 번호)가 붙는다.
- 한계: 결과는 기기에서 만든 값이라 꾸밀 수 있다. 전체 순위와 오늘 몇 명이 뒀는지는 데이터베이스 읽기를 막아 두어 없다.

## 2026-12-25 대국 리뷰 v2.1

- 끝난 판을 열면 기본 AI가 모든 턴을 평가한다: 등급 6개, 정확도, 예상 승률 그래프, 아쉬운 수로 이동, AI라면 둔 수를 테이블에서 보기. 결과 창, 끝난 테이블, 지난 대국, 기보 파일, 받은 링크에서 열린다.
- `core/src/review.rs`(WASM `judge`) → `coreJudge`(`research/rummi-core.js`) → `ui/review-worker.js`·`ui/analyst.js`(Worker 1개, 계산은 서버) → `ui/review.js`(등급·문장·그래프 값) → `coachView`(`ui/views.js`).
- **기본 AI를 바꿀 때:** `decide`의 기본 경로(`choose_safe`, `look_ahead`)를 바꾸면 `review.rs`도 같이 바꾼다. `tests/review.test.js`와 `review.rs`의 시험이 리뷰의 최선 수와 AI가 둔 수가 다르면 실패한다. 가중치만 바꾸면 고칠 것이 없다.
- 새 WASM의 기본 AI 결정은 534턴에서 이전과 같았다. 62턴 한 판의 리뷰는 이 서버의 Chromium에서 약 1초였다. 실제 휴대폰의 시간은 미측정.
- 예상 승률은 가치망의 예측이다. 자기 대국 12판에서 60~80%로 본 자리의 실제 승률은 약 49%였다(표본이 적고 같은 판의 자리가 겹침). 초반에는 양쪽 모두 65%쯤으로 본다. 등급은 두 수의 차이만 쓴다.

## 2026-12-25 새 디자인 v2.0

- 색, 글꼴, 타일 모양, 모든 화면을 새로 꾸몄다. 규칙은 `UI_UX.md`의 "화면 디자인". 버튼의 `data-action`과 조작은 그대로다.
- 홈의 실제 대국을 시드 20261123(README와 관전 첫 판)으로 바꿨다. 63턴에 41개 중 38개를 낼 수 있었지만 뽑고, 65턴에 42개를 모두 낸다. `tests/ui.test.js`가 이 수를 솔버로 확인한다.
- 글꼴은 처음에 약 85KB, 움직이는 3D 그림은 약 0.9MB(움직임을 줄인 기기는 멈춘 그림 260KB)를 받는다. 글꼴과 그림의 주소는 버전이 바뀌어도 같다.
- 실제 iPhone과 Android 기기에서는 아직 확인하지 않았다.

## 2026-12-25 AI의 차례 속도와 심리학 법칙

- 45개를 17단계로 내는 실제 자리를 PC와 휴대폰 크기에서 재생해 확인했다. 단계 사이 약 0.7~1.4초(조합을 고쳐 짜는 단계는 더 김), 전체 약 16초. 전에는 5초에 맞추느라 5.2배로 빨라졌다.
- 남은 조합의 자리를 미리 비워 두어(`comingMelds`) 놓인 타일이 밀리지 않는다.
- CPU를 4배 느리게 한 Chromium에서 누름에 대한 반응: 타일 고르기 54ms, 뽑기 26ms.

## 2026-12-25 최고 성능 AI를 앞세운 첫 화면

- 홈은 "최고 성능에 도전하는 루미큐브 인공지능"이라는 제목, 도전 버튼, AI가 45개를 한 번에 내는 실제 장면(`ui/showcase.js`, 시드 310)으로 시작한다. 아래에 공개 AI 6종과의 대결 결과가 나온다.
- 대결 결과는 `docs/readme/results.json`의 첫 묶음을 그대로 읽는다. 출처 설명에 "직전 버전"이 없고 모든 상대의 구간 하한이 50%를 넘을 때만 제목이 "최고 성능 루미큐브 인공지능"으로 바뀐다(`strengthOf`).
- 대국 화면 위쪽에 AI의 손패를 뒤집힌 타일로 모두 보여 준다. 49개까지 PC와 휴대폰 크기에서 확인했다.
- AI의 계산은 Worker에서 한다(`ui/think.js`, `ui/turn-worker.js`). 손패가 40개를 넘으면 한 수에 몇 초까지 걸리는 자리가 있어서다. Worker를 쓸 수 없으면 화면에서 계산한다. 기다리는 시간 자체는 그대로다.
- 공유 창에서 스토리 이미지, 결과 이미지, PC의 앱으로 보내기를 뺐다.

## 2026-12-25 링크로 보내는 한 판

- 결과 창과 다시 보기 화면에서 "이 판 보내기"를 누르면 한 판이 통째로 담긴 링크(`#g=…`)가 나온다. 서버에 올리지 않는다. 받은 사람은 다시 보거나 같은 패로 둔다.
- 홈의 공유하기는 링크 복사, 앱으로 보내기(지원하는 기기), QR 코드를 담은 창을 연다. 기보 파일 저장은 "이 판 보내기" 창으로 옮겼다.
- `?hard` 링크는 "매우 어려움" 도전 화면을 연다.
- 인스타그램 앱 안의 브라우저는 이름표(user agent), 공유 기능 없음, 클립보드 거절을 흉내 내어 시험했다. 실제 인스타그램 앱에서는 미확인.
- 실제 카카오톡 같은 메신저에서 긴 링크가 온전히 눌리는지는 미확인.

## 2026-12-25 처음 온 사람을 위한 화면

- 홈: 난이도 설명, 그림으로 보는 규칙, 공유하기, 링크 미리보기(`og.png`). 모듈을 한꺼번에 받고 스크립트가 오기 전에도 첫 화면이 보인다.
- 플레이: 도구에 이름 표시, 첫 등록 점수(0/30) 상시 표시. 끝난 판에서는 뽑기·완료 자리에 다시 보기와 다시 플레이가 나온다.
- 결과: 턴 수, 한 번에 가장 많이 낸 타일, 다음 상대 고르기. 둘이 둘 때는 상대가 한 일과 낸 타일을 보여 주고 홈으로 나갈 수 있다.
- 브라우저 시험 16건을 CI에서 Chromium, Firefox, WebKit으로 돌린다. 실제 휴대폰은 아직 미확인. WebKit은 사파리의 엔진이지만 사파리 자체는 아니다.

## 2026-12-24 사람처럼 두는 AI, 다시 보기, 기보

- AI가 잠깐 생각한 뒤 조합을 하나씩 완성한다(`ui/steps.js`). 플레이, 관전, 다시 보기가 같은 코드를 쓴다. 누르거나 Enter·Space로 바로 끝낸다.
- 끝난 판은 결과 창과 홈의 지난 대국에서 다시 본다. 최근 30판을 기기에 저장하고 파일로 저장·열기를 한다.
- 기보(`ui/record.js`)는 한 판을 규칙대로 다시 두어 검증한다. 모은 파일은 `scripts/harness/games.mjs`로 검사한 뒤에만 쓴다.
- 끝난 판과 6턴 이상 둔 뒤 그만둔 판은 Firebase Realtime Database(`rummikub-games`, 싱가포르, 무료 요금제)로 자동 전송된다. 공개 사이트에서만 보내고, 홈에서 끌 수 있다. 오프라인이면 기기에 두었다가 다시 보낸다.
- 실제 사이트에서 한 판(81턴, 5.2KB)을 끝까지 두어 저장되는 것을 확인했다. 이때 만든 시험 기록 2개는 `games.mjs`가 걸러 낸다.
- (2026-12-28에 새 규칙으로 바꿈, 옛 규칙의 확인 기록) 새 기보 추가만 되고 읽기·고치기·지우기·다른 위치 쓰기는 401로 거절됨을 실제 데이터베이스에서 15가지 요청으로 확인했다.
- 기보 받기: Firebase 콘솔 → Realtime Database → 데이터 → 메뉴(⋮) → JSON 내보내기. 그다음 `node scripts/harness/games.mjs <파일> games.jsonl`.

## 2026-12-24 웹 화면 전면 개선

- `app.js`를 상태·입력만 남기고 화면은 `ui/`로 나눴다. 구조와 원칙은 [UI_UX.md](UI_UX.md).
- 부분 갱신, 단계별 AI 움직임, 자동 타일 크기, 이어하기, 난이도 4단계, 도움말, 턴 이동 막대, Worker 비교.
- Node 시험 109건과 Chromium 시험 12건 통과. 실제 휴대폰과 Safari·Firefox는 미확인.

## 2026-12-24 외부 AI 대결

- 2026-12-30 10차: 한 턴의 최적 수를 구하는 공개 솔버 4종(gregorias, Ollie-Hooper, rostskadat, RummySolver)과 3,500판, 99.9~100%. 리드미의 "15종"은 그대로 두었다. [표](../bench/external/README.md).
- 2026-12-25 5차: 새로 찾은 공개 AI 9종(4,800판)도 모두 이김. 가장 강한 상대는 Adaptive Hoarder로 81.0% [79.3, 82.7], 생각하는 시간을 비슷하게 맞추면 66.5% [61.7, 71.3]. 지금까지 붙인 공개 AI는 15종. [표](../bench/external/README.md).
- 2026-12-26 기본 AI를 신경망 3개(r6pool, r10fleet, r14fleet)의 평균으로 바꿨다. 직전 배포판 상대 57.6% [56.1, 59.2] (3,000판), Miser 상대 81.3%로 직전(81.4%)과 같은 수준. 한 수 계산 시간은 거의 같다. 외부 AI 15종과 다시 붙어 모두 이겼다. 최저는 Adaptive Hoarder 81.1%로 그대로이고, 나머지는 98% 이상이다.
- 2026-12-30 신경망 10개 평균과 새 증명기로 외부 AI 15종과 다시 붙어 모두 이겼다. 최저 Adaptive Hoarder 84.8% [83.2, 86.3], 나머지는 98% 이상. 리드미의 점수율 그림은 100판을 타일 100개로 보여 준다. [표](../bench/external/README.md).
- 2026-12-25 기본 AI를 `r6pool` + 더미가 빈 뒤 내다보기로 바꿨다. 직전 배포판 상대 72.1% [70.7, 73.6] (3,000판). 4차 재대결에서 공개 AI 6종을 모두 이긴다(최저 hoarder99 96.0%). 상대에게 3~4배의 시간을 줘도 m5 96.4%, rummi-online 100%다. 사람 상대 실력은 미측정이다. 아래는 직전 버전(`r5half`)의 결과다.
- 직전 기본 AI(`r5half`, 끝내기 확률 계산 포함)는 공개 AI 6종을 모두 이긴다(2026-12-25 3차, 최저 m5 90.9%). 직전 버전은 hoarder99·tactician99와 우열이 불분명했다. 상대에게 3~4배의 시간을 줘도 m5 87.2%, rummi-online 99.8%로 이긴다. 사람 상대 실력은 미측정이다. 수치는 [bench/external](../bench/external/README.md).

## 2026-12-24 가치망

- AI 13종. 기본 상대와 관전·비교 기본값은 `value-net`이다.
- Node 시험과 Rust 솔버 시험을 CI에서 돌린다. Chromium에서 AI 대국 30턴과 관전 1판을 오류 없이 확인했다. CPU를 4배 느리게 했을 때 가장 긴 작업은 86ms였다. 실기기는 미확인이다.
- 수치와 다음 단계는 [NEXT_CHAT.md](NEXT_CHAT.md)에 있다.

## 2026-11-24 연구 PR #9 병합·배포 완료

- [PR #9](https://github.com/oyueo-mm/RummikubAI/pull/9) **main 병합** (`592dffe1`), [Pages 배포 성공](https://github.com/oyueo-mm/RummikubAI/actions/runs/45230449969).
- [연구 브랜치 독립 40판×5조합 성공](https://github.com/oyueo-mm/RummikubAI/actions/runs/45229516628). Global Cover/Belief UCT 각 Strategic+ 상대 22-18, 55%. 95% CI 각각 [45%,65%], [37.5%,72.5%]로 50% 포함; **강화 입증은 아직 아님.** 나머지 정확한 수치 [AI_RESEARCH.md](AI_RESEARCH.md) 참조.
- **기본 모델 Strategic+ 유지**, 원본 seed 누출 수정 및 10개 AI 선택 지원. 신경망 Deep CFR/ReBeL/MuZero는 미구현.

## 2026-11-24 연구 PR #9 진행

- [PR #9](https://github.com/oyueo-mm/RummikubAI/pull/9): 4개 연구 프로토타입, 학습/검증 스크립트, P4 대안 진단, 원본 seed 관측 누출 방지, GitHub Pages 연구 파일 포함.
- [CI 및 12판 탐색적 대국](https://github.com/oyueo-mm/RummikubAI/actions/runs/45228856235) 성공. 모델 4종을 새로 추가해 전체 **10종**. 학습 후 prior와 UCT 24/PUCT 20회 버전의 승률은 상단 독립 40판 평가를 참조.
- 모델 구현 수준은 [RESEARCH_PHASES.md](RESEARCH_PHASES.md)를 따른다. 완전 다층 ISMCTS/ExIt/Deep CFR/ReBeL/MuZero의 구현·성능 우월성 주장 금지.
- 아래 PR #7/#8 링크는 과거 배포 증거이며 PR #9의 최신 main 배포는 상단 Pages 성공 링크 참조.

## 최신 완료·배포 증거

- `main`에 [PR #7](https://github.com/oyueo-mm/RummikubAI/pull/7) UI 안정화 및 관전 기록 병합(`f86b2e5e`), [CI](https://github.com/oyueo-mm/RummikubAI/actions/runs/45162575812) 성공, [Pages](https://github.com/oyueo-mm/RummikubAI/actions/runs/45162819788) 성공.
- `main`에 [PR #8](https://github.com/oyueo-mm/RummikubAI/pull/8) PlayerObservation·paired bootstrap·시간계측 병합(`ffa99aef`), [CI](https://github.com/oyueo-mm/RummikubAI/actions/runs/45163338241) 성공, [Pages](https://github.com/oyueo-mm/RummikubAI/actions/runs/45163717983) 성공.
- 웹: https://oyueo-mm.github.io/RummikubAI/

## 이미 구현됨 (코드·Node 테스트)

- 표준 106개 타일·14개 시작·첫 등록 30점 기반 엔진, 인간 대 AI·같은 기기 인간 2인전, 10개 AI 모델, 랜덤 시드·대국 관전·턴 이동·타일 ID 이벤트, 비교 모드.
- AI 관전 부분 DOM 갱신, 양쪽 손패 기본 공개, 물리 ID별 FLIP 이동 애니메이션 초안; 사람이 뽑은 패 끝 누적 및 명시적 정렬. 정적 및 Node CI 확인 완료.
- `playerObservation(g,p)` 불변 복제·비공개 opponent rack/bag 순서 제외 및 전략 후보 생성 연결. paired seed Bootstrap CI 95%, 모델별 턴 계산시간 측정.
- 자동 CI: Node 테스트, 벤치 대국, 구문 및 사이트 정합성 확인. **실제 브라우저 E2E는 미실시.**

## 미완료·검증 전 (완료 주장 금지)

1. 실브라우저 E2E: 펼쳐진 select와 포커스/스크롤, 재생·일시정지·seek 조합, 모바일 조작, 실제 FLIP 및 소리 타이밍.
2. AI 각 행동 선택·집기·운반·놓기 및 보드 전체 재배열의 단계별 자연스러운 애니메이션.
3. 공식 조커 교체/회수, 더미 고갈과 승패/무승부 등 클래식 룰 판본별 오라클·속성 검증.
4. 순수 합법 행동 API 및 FullState/PlayerObservation 런타임 구조적 완전 분리.
5. 모든 AI에 엄격한 동일 CPU 시간·메모리 제한 부여, 독립 시험 시드 리그.
6. Global Solver 상위 K/최적성 인증, 다층 Belief-ISMCTS/POMCP, 반복 ExIt+정책/가치 신경망, 실제 Deep CFR/ReBeL/MuZero. 현재는 축소/초기 프로토타입만 검증.

## 관측한 성능 (AI 실력 상승 검증 아님)

- 40판 Strategic+ vs Strategic: 24승16패, paired Bootstrap [47.5%,72.5%], 60.0%. 턴 평균 10.90ms vs 5.35ms.
- 이전 독립 200판: Strategic+ vs Strategic 127승73패(63.5%). 동일 계산시간은 아님.
- **외부 2인전 루미큐브 공식 SOTA 기준 미확인.** 세계 최고/이론적 최강 주장 금지.

## 다음 실행

[인수인계](NEXT_CHAT.md) → [남은 일](BACKLOG.md) → [로드맵](ROADMAP_2P_SOTA.md). 브라우저 E2E와 공식 룰, 동등시간 실험 및 전역 솔버 최적성 개선과 다층 신념 탐색을 진행.
