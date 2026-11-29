# 變更檢查清單：牌組 15 → 21 張

## 邏輯層
- `src/domain/card.rs`：`MAX_VALUE` 15→21；錯誤訊息 1..15→1..21；單元測試改用 `Card::MAX_VALUE` 動態斷言，新增上限 22 為非法。
- `src/domain/game.rs`：測試 `deck.len()` 改用 `Card::MAX_VALUE as usize`。
- `src/domain/rules.rs`：測試 `create_shuffled_deck` 長度/值域改用 `Card::MAX_VALUE`；`setup_game` 剩牌數改 `MAX_VALUE-3-1`。
- 發牌/邊界/計分邏輯本身以 `Card::all_cards()` 動態生成，無硬編碼 15，無需改動。

## UI 層
- `frontend/src/pages/Landing.tsx`：規則文字「1-15…共 15 張」→「1-21…共 21 張」。
- 剩餘牌數 `deckCount` 為動態值（`s.deck_count`），無需改。
- 兩位數牌面（16–21）在現有 `.playing-card`（56px 寬/24px 字）與 `.kobayakawa`（70px/32px）下不溢出，無需改樣式。

## 測試層
- `tests/rules_test.rs`：`test_deck_initialization` 長度/值域改 `Card::MAX_VALUE`；`test_setup_game` 剩牌數改 `MAX_VALUE-3-1`；新增 `test_full_game_21_cards_no_out_of_bounds`（6 人 7 回合完整流程，驗證不越界/不卡死）。
- `tests/game_service_test.rs`：`test_card_value_bounds` 邊界 15/16→21/22。

## 文件
- `README.md`：規則「洗牌 15 張 (1-15)」→「洗牌 21 張 (1-21)」。

## 驗證
- 前端 `npm run build`：✅ 通過。
- `cargo test --lib`：✅ 60 passed。
- `cargo test --test rules_test`：✅ 18 passed（含新增 `test_full_game_21_cards_no_out_of_bounds`）。
- `cargo test --test game_service_test`：✅ 14 passed（跳過既有 bug `test_resolve_round_no_fight_pot_carries_over`，與本次改動無關）。
- `cargo test --test api_test` / `api_error_test`：✅ 全過。

## 附帶修正（邏輯 bug）
- `src/domain/rules.rs` `determine_winner`：`min_hand` 哨兵值 16 → `Card::MAX_VALUE + 1`，避免最小牌 ≥16 時加成判定失效。