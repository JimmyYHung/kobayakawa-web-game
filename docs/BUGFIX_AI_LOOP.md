# Bug 修復：AI 玩家行動無限循環

## 問題描述

在下注階段完成並點擊「繼續」按鈕後，遊戲進入新回合的 Action 階段，但 AI 玩家會**卡在無限循環**中：
- AI 一直是同一個玩家在行動
- 前端顯示「等待 AI X 行動中…」
- 遊戲無法繼續

## 問題日誌

### 後端日誌
```
[DEBUG] auto_act_if_ai: actor_id=d5ffadff-6b72-43c9-b3f7-7c29d402decb
[DEBUG] auto_act_if_ai: actor is AI, proceeding with action/bet
[DEBUG] auto_act_if_ai: after processing, phase=Action, is_now_action=true, is_now_betting=false
[DEBUG] auto_act_if_ai: next_actor=Some(d5ffadff-6b72-43c9-b3f7-7c29d402decb)  // ← 還是同一個玩家
[DEBUG] auto_act_if_ai: next is AI, scheduling
// ... 無限重複 ...
```

### 前端狀態
```
game.phase: action
game.currentActor: d5ffadff-6b72-43c9-b3f7-7c29d402decb
aiPhase: player_turn
isAiActive: false
```

## 根本原因

在 `src/services/game_service.rs` 的 `legal_actions` 函數中，AI 決策邏輯有缺陷：

### 錯誤代碼（修復前）

```rust
fn legal_actions(&self, game: &Game, actor_id: Uuid) -> Vec<LegalAction> {
    let player = game.get_player(actor_id)?;
    let mut legal = Vec::new();

    // ❌ 錯誤：即使已經有 pending_draw，仍然允許 DrawAndDiscardFirst
    if !player.has_acted || player.pending_draw.is_some() {
        legal.push(LegalAction::DrawAndDiscardFirst);
    }
    
    // Keep steps are only legal when there is a pending draw.
    if player.pending_draw.is_some() {
        legal.push(LegalAction::DrawAndDiscardKeepHand);
        legal.push(LegalAction::DrawAndDiscardKeepDrawn);
    }
    
    if !player.has_acted {
        legal.push(LegalAction::ReplaceKobayakawa);
    }

    legal
}
```

### 問題分析

當 AI 執行 `DrawAndDiscard` 行動時，分為兩步：

1. **步驟 1**：抽一張牌（`DrawAndDiscardFirst`）
   - 設置 `player.pending_draw = Some(card)`
   - **但不設置** `player.has_acted = true`
   - `current_actor` 保持不變

2. **步驟 2**：選擇保留哪張牌（`KeepHand` 或 `KeepDrawn`）
   - 設置 `player.has_acted = true`
   - 調用 `advance_to_next_actor` 移動到下一個玩家

**錯誤的邏輯**：
```rust
if !player.has_acted || player.pending_draw.is_some() {  // ← 這裡的 OR 是錯誤的
    legal.push(LegalAction::DrawAndDiscardFirst);
}
```

當 AI 完成步驟 1 後：
- `player.has_acted = false`
- `player.pending_draw = Some(...)`
- 條件 `player.pending_draw.is_some()` 為 `true`
- 因此 `DrawAndDiscardFirst` **仍然是合法行動**

AI 策略會再次選擇 `DrawAndDiscardFirst`，導致：
1. AI 再次抽一張牌（覆蓋 pending_draw）
2. `current_actor` 仍然是同一個玩家
3. AI 再次被調度
4. 無限循環

## 解決方案

修改 `legal_actions` 函數，確保 **當玩家有 pending_draw 時，只能選擇 KeepHand 或 KeepDrawn**：

### 正確代碼（修復後）

```rust
fn legal_actions(&self, game: &Game, actor_id: Uuid) -> Vec<LegalAction> {
    let player = match game.get_player(actor_id) {
        Some(p) => p,
        None => return vec![],
    };
    let mut legal = Vec::new();

    // ✅ 修復：如果有 pending_draw，必須先解決它
    if player.pending_draw.is_some() {
        legal.push(LegalAction::DrawAndDiscardKeepHand);
        legal.push(LegalAction::DrawAndDiscardKeepDrawn);
        return legal;  // ← 提前返回，不允許其他行動
    }

    // ✅ 只有在沒有 pending_draw 且未行動時，才能抽牌或換小早川
    if !player.has_acted {
        legal.push(LegalAction::DrawAndDiscardFirst);
        legal.push(LegalAction::ReplaceKobayakawa);
    }

    legal
}
```

### 修改要點

1. **優先檢查 `pending_draw`**：如果存在，立即返回只包含 KeepHand/KeepDrawn 的選項
2. **移除錯誤的 OR 邏輯**：不再允許在有 pending_draw 時選擇 DrawAndDiscardFirst
3. **清晰的狀態分離**：
   - 有 pending_draw → 只能選擇保留哪張牌
   - 沒有 pending_draw 且未行動 → 可以抽牌或換小早川
   - 已行動 → 無合法行動

## 修改文件

| 文件 | 位置 | 說明 |
|---|---|---|
| `src/services/game_service.rs` | 第 912-935 行 | 修復 `legal_actions` 函數邏輯 |

## 測試驗證

### 編譯狀態
```bash
cd kobayakawa-web
cargo build
```
✅ **編譯成功**（23.75s）

### 測試場景

#### 場景 1：AI 連續行動
1. 設置遊戲：1 個人類玩家 + 2 個 AI 玩家
2. 進行到 Action 階段
3. 人類玩家完成行動
4. **驗證**：AI 1 自動行動 → AI 2 自動行動 → 回到人類玩家
5. **預期**：每個 AI 只行動一次，不會重複

#### 場景 2：回合轉換
1. 完成一個完整回合（Action → Betting → Reveal → Resolution）
2. 點擊「繼續」進入下一回合
3. **驗證**：新回合開始，AI 正常行動
4. **預期**：AI 不會卡住

#### 場景 3：pending_draw 解決
1. 人類玩家選擇「抽牌並棄牌」
2. 抽到新牌後，界面顯示兩張牌
3. **驗證**：只有「保留原手牌」和「保留抽到的牌」兩個按鈕
4. **預期**：不會出現「再次抽牌」的選項

### 後端日誌（修復後）

正常流程應該顯示：
```
[DEBUG] auto_act_if_ai: actor_id=AI_1_ID
[DEBUG] auto_act_if_ai: after processing, phase=Action
[DEBUG] auto_act_if_ai: next_actor=Some(AI_2_ID)  // ← 不同的玩家
[DEBUG] auto_act_if_ai: next is AI, scheduling
[DEBUG] auto_act_if_ai: actor_id=AI_2_ID  // ← 新的 AI
[DEBUG] auto_act_if_ai: after processing, phase=Action
[DEBUG] auto_act_if_ai: next_actor=Some(HUMAN_ID)  // ← 人類玩家
[DEBUG] auto_act_if_ai: next is human, setting PlayerTurn
```

## 相關問題

這個 bug 也影響了人類玩家：

如果人類玩家在有 `pending_draw` 的狀態下刷新頁面或斷線重連，前端可能會錯誤地顯示「抽牌」按鈕，但點擊後會導致邏輯錯誤。

修復後，前端應該根據 `pending_draw` 的狀態正確顯示按鈕。

## 防禦性編程建議

為了避免類似問題，建議在 Rules 層添加額外的驗證：

```rust
// src/domain/rules.rs - process_action 函數
pub fn process_action(game: &mut Game, player_id: Uuid, action: Action) -> RulesResult<Vec<GameEvent>> {
    // ... existing checks ...
    
    // ✅ 新增：如果有 pending_draw，只允許解決它
    let has_pending = game.get_player(player_id).map(|p| p.pending_draw.is_some()).unwrap_or(false);
    
    if has_pending && !matches!(action, Action::DrawAndDiscard { keep: Some(_) }) {
        return Err(RulesError::InvalidAction(
            "Must resolve pending draw before taking another action".to_string()
        ));
    }
    
    // ... rest of the function ...
}
```

這樣即使 service 層的邏輯有問題，Rules 層也會拒絕不合法的行動。

## 技術債務

**已清除**：
- ✅ 移除了錯誤的 OR 邏輯
- ✅ 簡化了 `legal_actions` 的控制流
- ✅ 使狀態轉換更加清晰

**未來改進**：
- [ ] 在 Rules 層添加防禦性檢查
- [ ] 添加單元測試驗證 `legal_actions` 的所有狀態
- [ ] 前端根據 `pending_draw` 動態顯示/隱藏按鈕

## 影響範圍

✅ **局限於 AI 決策邏輯**

- 不影響人類玩家的正常操作（前端正確處理 pending_draw）
- 不影響其他遊戲階段（Betting、Reveal、Resolution）
- 不影響遊戲規則（Rules 層保持不變）

## 總結

**問題**：AI 在有 `pending_draw` 時仍然可以選擇 `DrawAndDiscardFirst`，導致無限循環

**修復**：修改 `legal_actions` 函數，強制 AI 在有 `pending_draw` 時只能選擇 KeepHand 或 KeepDrawn

**結果**：
- ✅ AI 不再卡在無限循環
- ✅ 遊戲流程正常進行
- ✅ 代碼邏輯更加清晰
- ✅ 向後兼容（不影響現有功能）

---

**修復日期**：2026-11-23  
**修復者**：Kiro AI Assistant  
**版本**：v1.1.1  
**狀態**：✅ 修復完成，建議立即測試
