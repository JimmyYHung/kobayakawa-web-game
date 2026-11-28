# Bug Fix: AI 無限循環（coins=0 時卡住）

## 問題描述

**症狀：**
- 遊戲在 Betting 階段卡住，顯示「AI 思考中…」
- 後端 log 顯示 AI 玩家（`5ff79e83-1eb8-497e-bc78-714008bcc18d`）反覆嘗試下注
- Frontend 顯示該 AI 玩家 `coins: 0`

**根本原因：**
當 AI 玩家籌碼為 0 時，`HeuristicStrategy::choose_bet()` 會忽略 `legal` 參數，直接根據手牌決定是否 Fight。如果手牌 >= 8，它會返回 `BetDecision::Fight`，但玩家沒有籌碼支付，導致：

1. `Rules::process_bet()` 返回 `InsufficientCoins` 錯誤
2. 錯誤在 `auto_act_if_ai` 的後台任務中被吞掉（使用 `?` 傳播錯誤但沒有處理）
3. 遊戲狀態未更新，`current_bettor` 仍是該 AI 玩家
4. 無限循環：AI 再次被調度 → 嘗試 Fight → 錯誤 → 重複

---

## 修復內容

### 1. `HeuristicStrategy::choose_bet` - 尊重 legal 參數

**檔案：** `src/domain/ai.rs`

**修改前：**
```rust
fn choose_bet(&self, snapshot: &GameStateSnapshot, _legal: &[LegalBet]) -> BetDecision {
    let hand = snapshot.self_hand.unwrap_or(0);
    let decision = if hand >= 8 {
        BetDecision::Fight
    } else {
        BetDecision::Pass
    };
    // ...
    decision
}
```

**修改後：**
```rust
fn choose_bet(&self, snapshot: &GameStateSnapshot, legal: &[LegalBet]) -> BetDecision {
    let hand = snapshot.self_hand.unwrap_or(0);
    
    // Prefer Fight if hand is strong AND Fight is legal
    let preferred = if hand >= 8 {
        BetDecision::Fight
    } else {
        BetDecision::Pass
    };
    
    // Fall back to Pass if preferred decision is not legal
    let decision = match preferred {
        BetDecision::Fight if legal.contains(&LegalBet::Fight) => BetDecision::Fight,
        _ => BetDecision::Pass,
    };
    
    ai_debug!(
        "strategy=heuristic choose_bet={:?} (hand={}, legal={:?})",
        decision,
        hand,
        legal
    );
    decision
}
```

**關鍵改變：**
- 移除 `_legal` 的前綴 `_`，表示參數現在被使用
- 先計算理想決策 (`preferred`)
- 檢查理想決策是否在 `legal` 列表中
- 如果不合法，降級到 `Pass`（永遠合法）

---

### 2. `RandomStrategy::choose_bet` - 改善日誌

**檔案：** `src/domain/ai.rs`

**修改前：**
```rust
fn choose_bet(&self, _snapshot: &GameStateSnapshot, legal: &[LegalBet]) -> BetDecision {
    let mut rng = self.rng.lock().unwrap();
    let chosen = legal.choose(&mut *rng).cloned().unwrap_or(LegalBet::Pass);
    let decision = match chosen {
        LegalBet::Fight => BetDecision::Fight,
        LegalBet::Pass => BetDecision::Pass,
    };
    ai_debug!("strategy=random choose_bet={:?}", decision);
    decision
}
```

**修改後：**
```rust
fn choose_bet(&self, _snapshot: &GameStateSnapshot, legal: &[LegalBet]) -> BetDecision {
    if legal.is_empty() {
        ai_debug!("strategy=random choose_bet=Pass (no legal options)");
        return BetDecision::Pass;
    }
    let mut rng = self.rng.lock().unwrap();
    let chosen = legal.choose(&mut *rng).cloned().unwrap_or(LegalBet::Pass);
    let decision = match chosen {
        LegalBet::Fight => BetDecision::Fight,
        LegalBet::Pass => BetDecision::Pass,
    };
    ai_debug!("strategy=random choose_bet={:?} (legal={:?})", decision, legal);
    decision
}
```

**關鍵改變：**
- 添加 `legal.is_empty()` 防禦性檢查
- 日誌中包含 `legal` 參數，便於除錯

---

### 3. 新增測試

**檔案：** `src/domain/ai.rs`

```rust
#[test]
fn heuristic_respects_legal_bets_no_coins() {
    let s = HeuristicStrategy;
    // High hand (9) but no Fight option (insufficient coins)
    let snap = snap_betting(Some(9), None);
    let legal = vec![LegalBet::Pass]; // Only Pass is legal
    let decision = s.choose_bet(&snap, &legal);
    assert_eq!(decision, BetDecision::Pass, "Must respect legal options even with high hand");
}

#[test]
fn random_respects_legal_bets_no_coins() {
    let rng = StdRng::seed_from_u64(3);
    let s = RandomStrategy::new(rng);
    let snap = snap_betting(Some(9), None);
    let legal = vec![LegalBet::Pass]; // Only Pass is legal
    let decision = s.choose_bet(&snap, &legal);
    assert_eq!(decision, BetDecision::Pass, "Must respect legal options");
}
```

**測試覆蓋：**
- 高手牌（9）但只能 Pass 的情況
- 確保兩種策略都尊重 `legal` 參數

---

## 驗證

### 編譯
```bash
cd kobayakawa-web && cargo build
```
✅ **成功編譯**

### 單元測試
```bash
cargo test --lib domain::ai
```
✅ **9 個測試全部通過**（新增 2 個）

### 預期行為

**修復前：**
- AI 玩家 coins=0 時，`choose_bet` 返回 Fight（如果手牌 >= 8）
- `Rules::process_bet` 返回 `InsufficientCoins` 錯誤
- 錯誤被忽略，遊戲狀態未更新
- 無限循環

**修復後：**
- AI 玩家 coins=0 時，`legal_bets` 只包含 `[LegalBet::Pass]`
- `choose_bet` 檢查 Fight 是否在 `legal` 中
- 因為不合法，降級到 Pass
- 成功執行，遊戲繼續到下一個玩家

---

## 相關檔案

| 檔案 | 變更類型 | 說明 |
|------|---------|------|
| `src/domain/ai.rs` | 修改 + 測試 | 修復 HeuristicStrategy 和 RandomStrategy |
| `src/services/game_service.rs` | 無變更 | `legal_bets` 邏輯正確，問題在策略實作 |
| `src/domain/rules.rs` | 無變更 | `process_bet` 錯誤檢查正確 |

---

## 技術細節

### `legal_bets` 函數（game_service.rs:946-953）

```rust
fn legal_bets(&self, game: &Game, actor_id: Uuid) -> Vec<LegalBet> {
    let mut legal = vec![LegalBet::Pass];
    if let Some(p) = game.get_player(actor_id) {
        let cost = game.bet_cost();
        if p.coins >= cost || (game.is_round_7() && p.coins == 1 && cost == 2) {
            legal.push(LegalBet::Fight);
        }
    }
    legal
}
```

**邏輯：**
- Pass 永遠合法
- Fight 只在以下情況合法：
  - `coins >= cost`（正常情況）
  - 或第 7 回合特殊規則：`coins == 1 && cost == 2`（允許用 1 枚支付 2 枚成本）

當 `coins = 0` 時，兩個條件都不滿足，`legal` 只包含 `[LegalBet::Pass]`。

---

## 後續建議

### 1. 錯誤處理改善

**目前問題：**
`auto_act_if_ai` 中的錯誤被 `?` 傳播，但因為在後台任務中執行，錯誤被忽略：

```rust
// line 315 in game_service.rs
Rules::process_bet(&mut game, actor_id, chosen)?
```

**建議：**
添加明確的錯誤日誌：

```rust
let events = match Rules::process_bet(&mut game, actor_id, chosen) {
    Ok(events) => events,
    Err(e) => {
        eprintln!("[ERROR] auto_act_if_ai: AI bet failed for {}: {:?}", actor_id, e);
        // 可選：設置 flow_state 為 Error 並通知前端
        return Err(e.into());
    }
};
```

### 2. Frontend 顯示改善

當 AI 玩家 coins=0 時，可在 UI 顯示：
- "AI 2 (沒有籌碼，自動 Pass)"
- 或在玩家卡片上顯示 "破產" 標記

### 3. 遊戲規則確認

**問題：** AI 玩家的籌碼為何會變成 0？

可能原因：
- 連續多回合 Fight 失敗
- 初始籌碼分配不均（bug？）
- 測試資料問題

**建議檢查：**
- `Rules::setup_game` 中初始籌碼分配
- `Rules::resolve_round` 中籌碼扣除邏輯
- 是否需要設置最低籌碼（例如：籌碼為 0 的玩家自動 Pass 並不參與結算）

---

## 相關 Issue 追蹤

**修復的 bug：**
- AI 在 Betting 階段無限循環（coins=0）

**相關修復：**
- [BUGFIX_AI_LOOP.md](./BUGFIX_AI_LOOP.md) - AI 動作階段循環
- [BUGFIX_AI_NOT_SCHEDULED_AFTER_CONTINUE.md](./BUGFIX_AI_NOT_SCHEDULED_AFTER_CONTINUE.md) - Continue 後 AI 未調度

---

**修復日期：** 2024-11-23  
**修復者：** Kiro AI Assistant  
**驗證狀態：** ✅ 編譯通過、單元測試通過
