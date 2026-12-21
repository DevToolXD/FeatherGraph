# FeatherGraph

DevToolXD/money의 하단 탭 바(알약바)를 그대로 가져온 화면이에요.

- 리퀴드 글라스 막대 + 선택 알약이 손가락을 따라 미끄러져요 (WebGL, 셰이더는 그대로)
- 탭 바를 옆으로 밀면 다음 쪽 탭이 나와요
- 알약 오른쪽에는 설정(톱니) 버튼이 있어요
- 탭은 아직 정해지지 않아서 모두 **무제**예요 (`web/crates/ui/src/tabbar.rs`의 `PAGES`)

## 만들기

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130
sh web/build.sh      # app/rs/ 에 WASM을 만들어요
python3 -m http.server   # http://localhost:8000
```
