# 검증 안내

Commit 왼쪽 위치, 여러 줄 입력, 두 체크박스, 확인·취소와 ESC를 확인한다. staged-only 및 amend 메시지 전환·푸시 부분 실패를 임시 저장소로 검증한다. 실제 GUI/외부 계정 미검증은 별도로 보고한다.

## 검증 결과 (2026-11-15)

- `cargo test --offline`: 389개 통과, 0개 실패, 기존 3개 무시.
- `cargo clippy --offline --all-targets -- -D warnings`: 통과.
- `cargo fmt --all -- --check`: 통과. include 대상 committing.rs는 별도 rustfmt 적용.
- `cargo rustc --offline --bin feather-git -- -o target/commit-dialog-verified.exe`: 성공. 별도 출력 경로 지정과 Windows import library 생성에 따른 경고 3개가 있으며 소스 경고 검사는 통과했다.
- 격리 저장소에서 staged-only, amend, 병합, 충돌, 잠금, 로컬 bare 원격 푸시와 거부 및 부분 성공을 검증했다. 사용자 저장소에는 커밋·푸시를 실행하지 않았다.
- 실제 GUI의 TextArea 표시·한글 IME·포커스와 외부 원격 계정 인증은 미검증이다.

## 2026-11-28 즉시 입력 검증 안내

`cargo test commit_dialog`, `cargo test committing`, `cargo test text_input`, `cargo test`,
`cargo build`, `cargo clippy --all-targets -- -D warnings`를 실행한다.
수동 검증은 백엔드 지연 옵션으로 팝업을 열고 조회 중 입력·전체 삭제·한글 조합·탭 왕복·취소를 확인한다.
조회 완료 후 메시지 보존과 정정 옵션 왕복을 확인하고 조회 오류 후에도 작성 내용을 유지하는지 확인한다.

## 2026-11-28 즉시 입력 검증 결과

- 명세 품질 5/5 재검증 통과. 추가 요구사항 FR-009~012, SC-004~005의 작업 연결률 100%, 명확화 질문 0개, 분석에서 누락·중복·모순·헌법 위반 없음.
- `cargo test commit_dialog -- --nocapture`: 3개 통과. 늦은 기본 메시지가 작성·전체 삭제·조합 상태를 덮어쓰지 않는 정책과 일반/정정 초안 왕복을 검증했다.
- `cargo test`: 544개 통과, 1개 실패, 4개 선택 실행 제외. 커밋 백엔드와 공유 입력 테스트는 모두 통과했다.
- 실패는 기존 `ui::tab_tests::files_space_requests_require_current_worktree_selection_and_idle_state`의 src/ui.rs:8977 단언이다. 앞선 095 작업에서 변경 전 HEAD의 격리 복사본에서도 같은 실패를 재현했다. 이번 변경 범위 밖이며 테스트를 완화하거나 제거하지 않았다.
- `cargo clippy --all-targets -- -D warnings`: 통과.
- `rustfmt --edition 2024 --check src/commit_dialog.rs`와 `git diff --check`: 통과.
- `cargo build`: 사용 중인 target/debug/feather-git.exe 삭제가 액세스 거부되어 실패했다. 실행 중인 앱은 종료하지 않았다.
- `cargo rustc --bin feather-git -- -o target/commit-input-verified.exe`: 별도 실행 파일 빌드 성공. 출력 경로 지정으로 출력 이름 조정과 out-dir 무시 경고 2개가 있으며, 소스 경고는 엄격한 clippy로 별도 검증했다.
- 실제 GUI의 지연 조회 중 타이핑·탭·한글 IME·조회 오류는 수동 검증하지 않았다. 자동 테스트는 메시지 적용 정책과 기존 커밋/입력 동작을 검증하며 실제 GPUI 이벤트 순서까지 재현하지는 않는다.
- 커밋 직전 잠금 및 상태 재검증 코드는 변경하지 않았다. 앞선 일괄 스테이징 변경도 보존했다.
- 작업 전후 main의 HEAD는 33da8b2a949b06c808f3d5004f7faaaa85d120ae로 동일하고 커밋을 생성하지 않았다.
