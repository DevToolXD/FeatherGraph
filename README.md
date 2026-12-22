# FeatherGraph

DevToolXD/money의 디자인(알약 탭 바, 흰 카드)으로 만든 단어장이에요.

- **단어**: 사진을 찍거나 고르면 AI가 단어와 뜻을 읽어 단어장을 만들어요. 직접 써 넣어도 돼요.
- **시험**: 뜻 맞히기, 스펠링 맞히기, 둘 다. 빈칸으로 내면 모르는 것으로 쳐요. 못 맞힌 것만 다시 풀고, 다 맞히면 전체를 한 번 더 풀어요(문제마다 두 번 맞혀요).
  시험 진행은 저장돼서, 나갔다 와도 이어서 풀 수 있어요.
- **수학**: 학년·학기·요청·사진으로 문제를 만들어요. 틀리면 다시 풀거나 비슷한 문제를 풀고, 오답 노트에 남아요. 다음 문제는 미리 만들어 둬요.
- **AI**: 말로 탭을 바꿔요(순서·이름·새 화면). 탭 구조는 쿠키에, AI가 만든 화면은 브라우저 저장소에 남아요.
- **설정**(알약 오른쪽 톱니): Gemini, Claude, GPT의 API 키와 모델(단어용, 수학·AI용).

AI가 만든 화면 코드는 `sandbox.html`의 격리된 틀에서만 돌아서 API 키·저장소·인터넷에 손댈 수 없어요.

API 키와 단어장은 이 기기(브라우저 저장소)에만 저장해요. 키와 사진은 고른 AI 회사에만 보내요.

## 만들기

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130
(cd web && cargo test -p ui)   # 시험 순서·채점 확인
sh web/build.sh                # app/rs/ 에 WASM을 만들어요
python3 -m http.server         # http://localhost:8000
```
