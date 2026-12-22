// 화면은 러스트(WASM)예요: web/crates/. 이 파일은 WASM을 받아서 시작만 해요.
// feather.js와 feather_bg.wasm은 web/build.sh가 만들어요.
import init, * as rs from "./feather.js?v=4";

try {
  await init({ module_or_path: new URL("./feather_bg.wasm?v=4", import.meta.url) });
  rs.shell_start();
} catch (err) {
  console.warn("러스트 화면을 불러오지 못했어요:", err);
}
