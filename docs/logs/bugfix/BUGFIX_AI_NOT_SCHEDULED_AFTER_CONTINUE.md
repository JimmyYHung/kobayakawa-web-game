# Bug 修復：點擊「繼續」後 AI 未被調度

## 問題描述

在下注階段完成後點擊「繼續」按鈕，遊戲進入新回合，但如果新回合的 starting_player 是 AI，遊戲會卡住，前端顯示「等待 AI X 行動中...」，但 AI 實際上沒有執行任何操作。

## 問題日誌

### 前端狀態
```
game.phase: action
game.currentActor: b1715b04-8c64-4c84-8ff1-8282d3d2de9d  (AI 3)
game.startingPlayer: b1715b04-8c64-4c84-8ff1-8282d3d2de9d
aiPhase: player_turn
isAiActive: false
```

前端顯示：**等待 AI 3 行動中...**

### 後端日誌
```
[DEBUG] auto_act_if_ai: after processing, phase=Reveal
[DEBUG] auto_act_if_ai: no next actor, setting PlayerTurn
[DEBUG] auto_act_if_ai: broadcasting state to 3 players
```

遊戲進入 Reveal 階段後，玩家點擊「繼續」，但沒有後續的 AI 行動日誌。

## 根本原因

在 `src/services/game_service.rs` 的 `continue_round` 函數中，當 `continue_from_reveal` 完成後：

1. 遊戲完成結算（Resolution → RoundEnd）
2. 如果還有回合，調用 `setup_game` 開始新回合
3. 新回合進入 Action 階段，`current_actor` 設置為 `starting_player`
4. **問題**：如果 `starting_player` 是 AI，沒有調用 `schedule_ai_turn` 來觸發 AI 行動

### 錯誤代碼（修復前）

```rust
pub async fn continue_round(&self, game_id: Uuid) -> Result<Vec<GameEvent>, GameServiceError> {
    let mut game = self.game_repo.get(game_id).await?...;

    let events = Rules::continue_from_reveal(&mut game)?;

    self.persistence.save_game(&game).await?;
    for event in &events {
        self.persistence.save_event(event).await?;
    }

    // Broadcast state update after resolution
    if let Some(hub) = &self.ws_hub {
        for player in &game.players {
            let visible_state = self.build_visible_state(&game, player.id);
            hub.send_to_player(...).await;
        }
    }

    // ❌ 缺失：沒有檢查新回合的 current_actor 是否是 AI

    // If game finished, update room
    if game.phase == Phase::Finished {
        ...
    }

    Ok(events)
}
```

## 解決方案

在 `continue_round` 函數中，廣播狀態更新後，檢查是否需要調度 AI：

### 正確代碼（修復後）

```rust
pub async fn continue_round(&self, game_id: Uuid) -> Result<Vec<GameEvent>, GameServiceError> {
    let mut game = self.game_repo.get(game_id).await?...;

    let events = Rules::continue_from_reveal(&mut game)?;

    self.persistence.save_game(&game).await?;
    for event in &events {
        self.persistence.save_event(event).await?;
    }

    // Broadcast state update after resolution
    if let Some(hub) = &self.ws_hub {
        for player in &game.players {
            let visible_state = self.build_visible_state(&game, player.id);
            hub.send_to_player(...).await;
        }
    }

    // ✅ 新增：如果新回合開始且 current_actor 是 AI，調度它
    if game.phase == Phase::Action {
        if let Some(actor) = game.current_actor {
            if self.is_ai(&game, actor) {
                eprintln!("[DEBUG] continue_round: new round started, scheduling AI actor {}", actor);
                self.schedule_ai_turn(game.id);
            }
        }
    }

    // If game finished, update room
    if game.phase == Phase::Finished {
        ...
    }

    Ok(events)
}
```

### 修改要點

1. **檢查階段**：確認遊戲處於 Action 階段（新回合已開始）
2. **檢查 current_actor**：確認有當前行動者
3. **檢查是否是 AI**：使用 `is_ai` 方法判斷
4. **調度 AI**：調用 `schedule_ai_turn` 觸發 AI 行動

## 修改文件

| 文件 | 位置 | 說明 |
|---|---|---|
| `src/services/game_service.rs` | 第 570-580 行 | 在 `continue_round` 中添加 AI 調度邏輯 |

## 測試驗證

### 編譯狀態
```bash
cd kobayakawa-web
cargo build
```
✅ **編譯成功**（31.25s）

### 測試場景

#### 場景 1：人類玩家是 starting_player
1. 完成一個回合，進入 Reveal 階段
2. 點擊「繼續」
3. 新回合開始，starting_player 是人類
4. **驗證**：前端顯示輪到人類玩家行動

#### 場景 2：AI 玩家是 starting_player
1. 完成一個回合，AI 獲勝成為 starting_player
2. 進入 Reveal 階段，點擊「繼續」
3. 新回合開始，starting_player 是 AI
4. **驗證**：AI 自動開始行動（不再卡住）

#### 場景 3：多個回合連續測試
1. 玩完多個回合，每次點擊「繼續」
2. 驗證無論 starting_player 是誰，遊戲都能正常進行

### 預期日誌（修復後）

```
[DEBUG] continue_round: new round started, scheduling AI actor b1715b04-...
[DEBUG] auto_act_if_ai called for game a35cbfe2...
[DEBUG] auto_act_if_ai: phase=Action, current_actor=Some(b1715b04...)
[DEBUG] auto_act_if_ai: actor is AI, proceeding with action/bet
[DEBUG] auto_act_if_ai: after processing, phase=Action
[DEBUG] auto_act_if_ai: next_actor=Some(49801ad6...)  // 下一個玩家
```

## 相關修復

此 bug 與之前的修復相關：
1. **揭露階段暫停機制**（`FINAL_FIX_SUMMARY.md`）
2. **AI 無限循環修復**（`BUGFIX_AI_LOOP.md`）

這三個修復共同確保了遊戲流程的正確性：
- Reveal 階段正確暫停
- AI 不會重複行動
- 新回合 AI 正確調度

## 為什麼之前沒有發現

在修改前，`process_bet` 會直接調用 `resolve_round`，這會一次性完成所有階段並開始新回合。在那個流程中，`post_action_handoff` 會被調用，AI 會被正確調度。

修改後，我們拆分了流程：
- `process_bet` → `start_reveal` （暫停）
- 玩家點擊「繼續」 → `continue_round`

但我們忘記了在 `continue_round` 中添加 AI 調度邏輯，導致新回合開始後 AI 沒有被觸發。

## 防禦性建議

為了避免類似問題，建議：

### 1. 統一的回合開始處理

創建一個 `start_new_round_if_needed` 輔助函數：

```rust
async fn start_new_round_if_needed(&self, game: &Game) -> Result<(), GameServiceError> {
    if game.phase == Phase::Action {
        if let Some(actor) = game.current_actor {
            if self.is_ai(game, actor) {
                self.schedule_ai_turn(game.id);
            }
        }
    } else if game.phase == Phase::Betting {
        if let Some(bettor) = game.current_bettor {
            if self.is_ai(game, bettor) {
                self.schedule_ai_turn(game.id);
            }
        }
    }
    Ok(())
}
```

在所有可能開始新階段的地方調用它：
- `continue_round`
- `create_game`
- `resolve_round`（向後兼容）

### 2. 添加單元測試

```rust
#[tokio::test]
async fn test_continue_round_schedules_ai_if_starting_player() {
    // Setup: game in Reveal phase, next starting_player is AI
    // Action: call continue_round
    // Assert: AI is scheduled (check scheduler.scheduled_count())
}
```

## 影響範圍

✅ **局限於 continue_round 流程**

- 不影響正常的 AI 行動（Action 階段中途）
- 不影響首局開始（`create_game` 已有 AI 調度）
- 只影響點擊「繼續」後新回合開始時的 AI 調度

## 總結

**問題**：點擊「繼續」後，如果新回合的 starting_player 是 AI，沒有調用 `schedule_ai_turn` 導致 AI 卡住

**修復**：在 `continue_round` 中添加邏輯，檢查新回合是否需要調度 AI

**結果**：
- ✅ AI 在新回合開始時正確觸發
- ✅ 遊戲流程完整：Reveal（暫停）→ 點擊「繼續」 → Resolution → 新回合（AI 自動開始）
- ✅ 無論 starting_player 是誰，遊戲都能正常進行

---

**修復日期**：2026-11-23  
**修復者**：Kiro AI Assistant  
**版本**：v1.1.2  
**狀態**：✅ 修復完成，建議測試
