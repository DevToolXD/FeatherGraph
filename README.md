# FeatherGraph

DevToolXD/money의 디자인(알약 탭 바, 흰 카드)으로 만든 단어장이에요.

- **단어**: 사진을 찍거나 고르면 AI가 단어와 뜻을 읽어 단어장을 만들어요. 직접 써 넣어도 돼요.
- **시험**: 뜻 맞히기, 스펠링 맞히기, 둘 다. 빈칸으로 내면 모르는 것으로 쳐요. 못 맞힌 것만 다시 풀고, 다 맞히면 전체를 한 번 더 풀어요(문제마다 두 번 맞혀요).
- **설정**(알약 오른쪽 톱니): Gemini, Claude, GPT의 API 키와 모델, 사진 읽기에 쓸 AI.
- 나머지 탭은 아직 **무제**예요.

API 키와 단어장은 이 기기(브라우저 저장소)에만 저장해요. 키와 사진은 고른 AI 회사에만 보내요.

## 만들기

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130
(cd web && cargo test -p ui)   # 시험 순서·채점 확인
sh web/build.sh                # app/rs/ 에 WASM을 만들어요
python3 -m http.server         # http://localhost:8000
```
