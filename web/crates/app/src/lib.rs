//! WASM 진입점. index.html의 app/rs/boot.js가 `shell_start`를 불러요.
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn shell_start() {
    ui::shell::start();
}
