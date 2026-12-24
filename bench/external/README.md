# 외부 AI와 대결

`core/src/bin/versus.rs`가 심판이다. 외부 AI는 원본 저장소의 코드를 별도 프로세스로 실행하고, 차례마다 공개 정보(자기 패, 테이블, 상대 장수, 더미 장수, 지난 행동)만 받는다. 심판이 모든 수의 합법성을 검사하고, 같은 패를 좌석만 바꿔 두 번 둔다. 외부 코드는 이 저장소에 넣지 않는다.

| 이름 | 저장소와 커밋 | 방식 | 규칙 차이 |
| --- | --- | --- | --- |
| hoarder99, tactician99, tactician, m5 | [ngh3651/rummikub-master](https://github.com/ngh3651/rummikub-master) b0fd779 (MIT) | 규칙 봇 3종, 자기대국 가치망 + 상대 끝내기 위험 계산(`m5`, 웹에서 쓰는 설정) | 없음 |
| filiphalys02 | [filiphalys02/Rummikub-AI](https://github.com/filiphalys02/Rummikub-AI) 1faae78 | 정수계획 후보 + 자기대국 가치망 | 원본은 400수에서 끊음 |
| rummi-online | [roman-luraschi/rummikub](https://github.com/roman-luraschi/rummikub) 3e5d3dc, 난이도 `extreme` | 휴리스틱 + 몬테카를로, 한 수 최대 1초 | 원본은 12-13-1-2 연결을 허용하고 첫 등록에 조커를 못 쓰며 조커 벌점이 50점. 연결은 우리 규칙에 맞춰 껐고, 나머지는 봇의 판단에 남아 있어 이 봇에게 불리할 수 있음 |

확정 시드는 `run.sh`에 실행 전에 적었다. 선별·점검에는 70000000~70059999만 썼다.

준비: 위 저장소를 커밋 그대로 받고, `rummikub-master/rust`를 `maturin build --release`로 설치하고(numpy 필요), esbuild를 받은 뒤 `core`에서 `cargo build --release --bin versus`. 실행은 `bench/external/run.sh hoarder99 m5 ...`.
