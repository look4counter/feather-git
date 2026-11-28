# 검증 안내

저장소 루트의 Windows Rust 환경에서 실행한다.

- `cargo test batch_stage`로 신규 일괄 동작을 확인한다.
- `cargo test whole_file_stage`와 `cargo test conflict`로 기존 동작을 확인한다.
- `cargo test batch_stage_benchmark -- --ignored --nocapture`로 1,000개 파일의 시간과 결과 동등성을 확인한다.
- `cargo test`, `cargo check`, `cargo clippy --all-targets -- -D warnings`로 회귀와 정적 검증을 수행한다.

화면에서는 여러 신규·수정·삭제 파일을 선택하고 스테이징 및 해제 후 선택 상태와 진행 표시를 확인한다.
