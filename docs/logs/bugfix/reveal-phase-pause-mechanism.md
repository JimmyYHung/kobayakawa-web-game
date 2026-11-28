# 修復：揭露階段暫停機制

## 問題描述

遊戲在下注階段完成後，雖然會進入揭露（Reveal）階段，但因為後端的 `resolve_round` 函數會快速連續執行 Reveal → Resolution → RoundEnd 所有階段，導致：

1. 前端無法看到揭露的手牌（階段轉換太快）
2. 玩家沒有時間確認輸贏結果
3. 缺少用戶體驗上的暫停點

## 解決方案

將原本一次性完成的 `resolve_round` 拆分為兩步：

1. **`start_reveal`**：進入 Reveal 階段，揭露手牌，然後停止
2. **`continue_round`**：從 Reveal 繼續到 Resolution 和 RoundEnd

### 流程改進

**修改前**：
```
Betting (所有玩家下注) 
  → resolve_round() 
    → Reveal (瞬間) 
    → Resolution (瞬間) 
    → RoundEnd 
    → Setup (下一局)
```

**修改後**：
```
Betting (所有玩家下注)
  → start_reveal() [自動觸發]
    → Reveal [暫停，顯示所有戰鬥玩家手牌]
  → 玩家點擊「繼續」按鈕
  → continue_round()
    → Resolution
    �� RoundEnd
    → Setup (下一局)
```

## 實現細節

### 1. 後端 - Domain Layer (`src/domain/rules.rs`)

#### 新增 `start_reveal` 函數
```rust
pub fn start_reveal(game: &mut Game) -> RulesResult<Vec<GameEvent>> {
    // 驗證階段
    if game.phase != Phase::Betting {
        return Err(RulesError::InvalidPhase {
            expected: Phase::Betting,
            actual: game.phase,
        });
    }

    // 轉換到 Reveal 階段
    game.phase = Phase::Reveal;
    
    // 生成事件：階段變更、揭露手牌
    // 只揭露選擇 Fight 的玩家手牌
}
```

#### 新增 `continue_from_reveal` 函數
```rust
pub fn continue_from_reveal(game: &mut Game) -> RulesResult<Vec<GameEvent>> {
    // 驗證階段
    if game.phase != Phase::Reveal && game.phase != Phase::Resolution {
        return Err(RulesError::InvalidPhase {
            expected: Phase::Reveal,
            actual: game.phase,
        });
    }

    // 進行 Resolution → RoundEnd
    // 計算勝者、分配籌碼、檢查遊戲結束
}
```

#### 修改 `resolve_round` 為兼容性包裝
```rust
pub fn resolve_round(game: &mut Game) -> RulesResult<Vec<GameEvent>> {
    let mut all_events = Vec::new();
    
    if game.phase == Phase::Betting {
        all_events.extend(Self::start_reveal(game)?);
    }
    
    all_events.extend(Self::continue_from_reveal(game)?);
    
    Ok(all_events)
}
```

### 2. 後端 - Service Layer (`src/services/game_service.rs`)

#### 新增服務方法
```rust
pub async fn start_reveal(&self, game_id: Uuid) -> Result<Vec<GameEvent>, GameServiceError>
pub async fn continue_round(&self, game_id: Uuid) -> Result<Vec<GameEvent>, GameServiceError>
```

#### 修改 `process_bet` 自動觸發揭露
```rust
pub async fn process_bet(...) -> Result<Vec<GameEvent>, GameServiceError> {
    // 處理下注
    let events = Rules::process_bet(&mut game, player_id, decision)?;
    
    // 檢查是否所有玩家都已下注
    let betting_complete = game.current_bettor.is_none() && game.phase == Phase::Betting;
    
    if betting_complete {
        // 自動開始揭露階段
        let reveal_events = self.start_reveal(game_id).await?;
    } else {
        // 否則交給下一個玩家或 AI
        self.post_action_handoff(&game).await?;
    }
    
    // 廣播狀態更新
    ...
}
```

### 3. 後端 - API Routes (`src/routes/games.rs`, `src/main.rs`)

#### 新增路由
```rust
// src/routes/games.rs
pub async fn continue_round(
    State(game_service): State<GameService>,
    Path(game_id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let events = game_service.continue_round(game_id).await?;
    // 返回事件
}
```

```rust
// src/main.rs
.route("/api/games/:game_id/continue", post(games::continue_round))
```

### 4. 前端更新 (待實現)

#### API 客戶端 (`frontend/src/api/client.ts`)
```typescript
export const gameApi = {
  // 現有方法...
  
  // 新增：繼續遊戲（從 Reveal 到 Resolution）
  continueRound: async (gameId: string): Promise<ApiResponse<{ events: GameEvent[] }>> => {
    const response = await fetch(`${API_BASE}/api/games/${gameId}/continue`, {
      method: 'POST',
      headers: getHeaders(),
    });
    return response.json();
  },
};
```

#### UI 組件 (`frontend/src/pages/GameRoom.tsx`)
```tsx
// 在 Reveal 階段顯示「繼續」按鈕
{game.phase === 'reveal' && (
  <div className="reveal-phase-controls">
    <h3>回合結果</h3>
    <p>所有戰鬥玩家的手牌已揭露</p>
    <button 
      onClick={handleContinue}
      className="btn btn-primary"
    >
      繼續 →
    </button>
  </div>
)}

const handleContinue = async () => {
  try {
    await gameApi.continueRound(gameId!);
    // WebSocket 會自動更新狀態
  } catch (error) {
    console.error('Failed to continue round:', error);
  }
};
```

## 手牌可見性邏輯 (已修復)

在 `build_visible_state` 中：

```rust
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
```

**規則**：
- 手牌總是對擁有者可見
- 在 Reveal/Resolution/RoundEnd/Finished 階段，選擇 Fight 的玩家手牌對所有人可見
- 選擇 Pass 的玩家手牌始終保持隱藏

## API 端點總覽

| 端點 | 方法 | 功能 | 何時調用 |
|---|---|---|---|
| `/api/games/:id/bet` | POST | 玩家下注 | 玩家選擇 Fight 或 Pass |
| `/api/games/:id/resolve` | POST | 完整解決回合（向後兼容） | 測試或手動觸發 |
| `/api/games/:id/continue` | POST | 從 Reveal 繼續到 Resolution | **玩家點擊「繼續」按鈕** |

## 測試驗證

### 單元測試
```bash
cd kobayakawa-web
cargo test test_reveal_phase_transitions --lib
```

### 集成測試步驟
1. 啟動遊戲並進行到下注階段
2. 至少兩個玩家選擇 Fight
3. 最後一個玩家完成下注
4. **驗證點 1**：遊戲自動進入 Reveal 階段
5. **驗證點 2**：前端顯示所有 Fight 玩家的手牌
6. **驗證點 3**：前端顯示「繼續」按鈕
7. 玩家點擊「繼續」
8. **驗證點 4**：遊戲進入 Resolution → RoundEnd
9. **驗證點 5**：勝者獲得籌碼，遊戲進入下一局

## 向後兼容性

- ✅ 保留原有的 `resolve_round` 函數（內部調用新的兩步函數）
- ✅ 保留 `/api/games/:id/resolve` 端點
- ✅ 現有測試無需修改
- ✅ AI 玩家邏輯不受影響

## 未來改進

1. **可配置暫停時間**：在 Reveal 階段添加可選的自動倒計時（如 5 秒），自動進入 continue_round
2. **多人確認機制**：要求所有玩家都點擊「繼續」才進行下一步（用於嚴肅對戰）
3. **動畫效果**：在揭露手牌時添加翻牌動畫
4. **歷史回放**：在 RoundEnd 階段顯示本回合的完整歷史記錄

## 相關文件

- `src/domain/rules.rs` - 核心遊戲規則引擎
- `src/services/game_service.rs` - 遊戲服務層
- `src/routes/games.rs` - API 路由處理
- `src/main.rs` - 路由配置
- `frontend/src/api/client.ts` - 前端 API 客戶端（待更新）
- `frontend/src/pages/GameRoom.tsx` - 遊戲房間 UI（待更新）

## 修改日期

2025-01-XX

## 修改者

Kiro AI Assistant
