# 작업 목록: 대량 스테이징

## 1단계: 준비

- [x] T001 specs/095-batch-staging/spec.md와 checklists/requirements.md의 요구사항·명확화·품질 검증을 완료한다.

## 2단계: 기반 분석

- [x] T002 src/ui.rs, src/workspace_backend.rs, src/backend.rs, src/diff_git.rs 호출 관계와 제약을 plan.md에 반영한다.

## 3단계: 사용자 이야기 1

독립 검증: 일괄 처리 후 인덱스 상태·작업 파일 보존·실패 보고를 확인한다.

- [x] T003 [US1] src/workspace_backend.rs와 src/diff_git.rs에 대량·빈 선택·잠금·저장 실패·혼합 상태 회귀 테스트와 선택 실행 성능 측정을 추가한다. FR-001~004, SC-001~002.
- [x] T004 [US1] src/diff_git.rs에 단일 읽기·일괄 변경·단일 정렬·저장 및 파일별 결과 처리를 구현하고 단일 함수와 검증 로직을 공유한다. FR-001~004.
- [x] T005 [US1] src/backend.rs의 실행 제한 래퍼에 일괄 API를 연결하고 src/workspace_backend.rs에서 기존 선택·오류 정책을 유지하여 호출한다. FR-002~005.

## 4단계: 검증과 마무리

- [x] T006 관련 및 전체 테스트·빌드·정적 분석·성능 측정을 실행하고 specs/095-batch-staging/validation.md에 결과와 제한을 기록한다. SC-001~003.
- [x] T007 specs/095-batch-staging의 명세·계획·작업과 실제 코드를 수렴 점검하고 HEAD가 보존되는지 확인한다.

## 의존성과 실행 전략

T001 → T002 → T003 → T004 → T005 → T006 → T007 순서로 진행한다.
단일 사용자 이야기가 최소 제공 범위이자 전체 요청이다. 같은 파일을 다루므로 병렬 구현은 하지 않는다.
검증에서만 서로 독립적인 파일 검토를 병렬로 할 수 있다.
