# 修復：下注階段完成後揭露玩家手牌

## 問題描述

在遊戲的下注（Betting）階段完成後，進入揭露（Reveal）階段時，沒有正確顯示參與戰鬥（選擇 Fight）的玩家手牌。

## 根本原因

1. **手牌可見性邏輯不完整**：`build_visible_state` 函數中，手牌只對牌的擁有者可見，沒有在 Reveal 階段對所有人顯示選擇 Fight 的玩家的手牌。

2. **缺少 WebSocket 廣播**：`resolve_round` 函數在規則引擎處理完階段轉換後，沒有向 WebSocket 客戶端廣播狀態更新，導致前端無法及時收到進入 Reveal 階段的通知。

## 修改內容

### 1. 修改 `src/services/game_service.rs` 中的 `build_visible_state` 函數

**位置**：第 667-690 行（約）

**變更前**：
```rust
// Only show hand to owner
if p.id == player_id {
    obj["hand"] = serde_json::json!(p.hand.map(|c| c.value()));
    obj["pending_draw"] = serde_json::json!(p.pending_draw.map(|c| c.value()));
} else {
    obj["hand"] = serde_json::json!(null);
    obj["pending_draw"] = serde_json::json!(null);
}
```

**變更後**：
```rust
// Show hand visibility rules:
// 1. Always show to owner
// 2. During Reveal/Resolution/RoundEnd/Finished: show hands of players who chose Fight
let is_reveal_phase = game.phase == Phase::Reveal
    || game.phase == Phase::Resolution
    || game.phase == Phase::RoundEnd
    || game.phase == Phase::Finished;
let player_fought = p.bet == Some(BetDecision::Fight);
let should_reveal_hand = p.id == player_id || (is_reveal_phase && player_fought);

if should_reveal_hand {
    obj["hand"] = serde_json::json!(p.hand.map(|c| c.value()));
} else {
    obj["hand"] = serde_json::json!(null);
}

// Pending draw is only visible to owner (temporary state during action phase)
if p.id == player_id {
    obj["pending_draw"] = serde_json::json!(p.pending_draw.map(|c| c.value()));
} else {
    obj["pending_draw"] = serde_json::json!(null);
}
```

**邏輯說明**：
- 手牌在以下情況下可見：
  - 總是對擁有者可見
  - 在 Reveal、Resolution、RoundEnd、Finished 階段，選擇 Fight 的玩家手牌對所有人可見
- `pending_draw` 只對擁有者可見（這是 Action 階段的臨時狀態）

### 2. 修改 `resolve_round` 函數添加 WebSocket 廣播

**位置**：第 511-541 行（約）

**變更後**：在 `self.persistence.save_event` 循環後添加：

```rust
// Broadcast state update after round resolution (includes Reveal phase)
if let Some(hub) = &self.ws_hub {
    for player in &game.players {
        let visible_state = self.build_visible_state(&game, player.id);
        hub.send_to_player(
            game.room_id,
            player.id,
            ServerMessage::StateUpdated { visible_state },
        )
        .await;
    }
}
```

**目的**：確保當規則引擎將遊戲推進到 Reveal 階段後，所有連接的客戶端都會收到狀態更新通知。

## 測試驗證

1. **編譯檢查**：✅ 通過
   ```bash
   cargo build --quiet
   ```

2. **功能驗證步驟**：
   - 啟動遊戲並進行到下注階段
   - 至少有一個玩家選擇 Fight
   - 所有玩家完成下注
   - 觸發 `resolve_round`
   - 驗證：
     - 遊戲進入 Reveal 階段
     - 選擇 Fight 的玩家手牌對所有玩家可見
     - 選擇 Pass 的玩家手牌保持隱藏
     - WebSocket 客戶端收到狀態更新

## 遊戲規則依據

根據小早川（Kobayakawa）遊戲規則：
- 在下注階段，玩家選擇 Fight（戰鬥）或 Pass（棄權）
- 下注結束後進入揭露階段（Reveal）
- 只有選擇 Fight 的玩家需要揭露手牌
- 選擇 Pass 的玩家手牌保持隱藏

## 影響範圍

- ✅ 不影響其他階段的手牌可見性邏輯
- ✅ 保持 `pending_draw` 的私密性
- ✅ 遵循遊戲規則：只在揭露階段顯示戰鬥玩家的手牌
- ✅ 添加 WebSocket 廣播不會破壞現有的廣播機制

## 後續建議

1. 添加專門的集成測試來驗證 Reveal 階段的手牌可見性
2. 前端可能需要相應更新來正確渲染揭露的手牌
3. 考慮添加動畫效果來展示手牌揭露過程

## 相關文件

- `src/services/game_service.rs` - 遊戲服務層邏輯
- `src/domain/rules.rs` - 遊戲規則引擎
- `src/domain/phase.rs` - 遊戲階段定義
- `src/domain/player.rs` - 玩家狀態（包含 BetDecision）

## 修改日期

2025-01-XX

## 修改者

Kiro AI Assistant
