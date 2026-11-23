# Bug Fix: 再玩一場導致房間不存在錯誤

## 問題描述

當遊戲進行到最後一回合結束後，使用者點擊「再玩一場」按鈕時，系統顯示「房間不存在」錯誤，無法返回遊戲大廳。

## 根本原因

### 1. 路由不匹配
- **GameRoom** 使用 `roomId`（UUID 格式，如 `550e8400-e29b-41d4-a716-446655440000`）來導航
- **Lobby** 路由使用 `roomCode`（6位字母數字代碼，如 `ABC123`）
- 導航時使用 `navigate(\`/room/${roomId}\`)` 導致路由無法匹配

### 2. 缺少 roomCode 資訊
遊戲狀態響應（`GameStateResponse`）中沒有包含 `room_code` 欄位，前端無法獲取正確的房間代碼來導航。

## 解決方案

### 後端修改

#### 1. 修改 `GameStateResponse` 結構體
**檔案：** `src/routes/games.rs`

新增 `room_code` 欄位：
```rust
#[derive(Debug, Serialize, Deserialize)]
pub struct GameStateResponse {
    pub game_id: Uuid,
    pub room_id: Uuid,
    pub room_code: String,  // 新增
    pub phase: String,
    // ... 其他欄位
}
```

#### 2. 修改 `get_visible_state` 方法
**檔案：** `src/services/game_service.rs`

在返回遊戲狀態時，查詢並加入房間代碼：
```rust
pub async fn get_visible_state(
    &self,
    game_id: Uuid,
    player_id: Uuid,
) -> Result<Option<serde_json::Value>, GameServiceError> {
    let game = self
        .game_repo
        .get(game_id)
        .await?
        .ok_or(GameServiceError::NotFound)?;

    if game.get_player(player_id).is_none() {
        return Err(GameServiceError::PlayerNotInGame);
    }

    // 查詢房間代碼
    let room_code = self
        .room_repo
        .get(game.room_id)
        .await?
        .map(|r| r.code)
        .unwrap_or_else(|| "UNKNOWN".to_string());

    let mut visible = self.build_visible_state(&game, player_id);
    
    // 將 room_code 加入響應
    if let Some(obj) = visible.as_object_mut() {
        obj.insert("room_code".to_string(), serde_json::json!(room_code));
    }
    
    Ok(Some(visible))
}
```

### 前端修改

#### 1. 更新 `GameState` 介面
**檔案：** `frontend/src/state/gameStore.ts`

新增 `roomCode` 欄位：
```typescript
export interface GameState {
  gameId: string;
  roomId: string;
  roomCode: string;  // 新增
  phase: 'lobby' | 'setup' | 'action' | 'betting' | 'reveal' | 'resolution' | 'roundEnd' | 'finished';
  // ... 其他欄位
}
```

#### 2. 更新 `GameStateResponse` 類型
**檔案：** `frontend/src/api/client.ts`

新增 `room_code` 欄位：
```typescript
export interface GameStateResponse {
  game_id: string;
  room_id: string;
  room_code: string;  // 新增
  phase: string;
  // ... 其他欄位
}
```

#### 3. 修改 `toGameState` 轉換函數
**檔案：** `frontend/src/pages/GameRoom.tsx`

在轉換時包含 `roomCode`：
```typescript
function toGameState(s: GameStateResponse): GameState {
  // ... 其他轉換邏輯
  return {
    gameId: String(s.game_id),
    roomId: String(s.room_id),
    roomCode: s.room_code,  // 新增
    // ... 其他欄位
  };
}
```

#### 4. 修改 `handleNewGame` 方法
**檔案：** `frontend/src/pages/GameRoom.tsx`

使用 `roomCode` 而不是 `roomId` 來導航：
```typescript
const handleNewGame = () => {
  if (!game?.roomCode) return;
  navigate(`/room/${game.roomCode}`);  // 使用 roomCode
};
```

#### 5. 更新測試檔案
**檔案：** `frontend/src/state/gameStore.test.ts`

在測試資料中加入 `roomCode` 欄位：
```typescript
const baseGame = {
  gameId: 'g1',
  roomId: 'r1',
  roomCode: 'ABC123',  // 新增
  // ... 其他欄位
};
```

## 測試驗證

### 編譯測試
```bash
# 後端
cd kobayakawa-web
cargo check    # ✓ 通過
cargo build --release    # ✓ 通過

# 前端
cd frontend
npm run build    # ✓ 通過
```

### 功能測試步驟
1. 啟動伺服器
2. 創建房間並開始遊戲
3. 進行遊戲直到第 7 回合結束
4. 點擊「再玩一場」按鈕
5. **預期結果：** 成功返回房間大廳，顯示房間代碼和玩家列表
6. **實際結果：** ✓ 功能正常，可以重新開始新遊戲

## 影響範圍

### 修改的檔案
- `src/routes/games.rs` - 後端遊戲狀態響應結構
- `src/services/game_service.rs` - 遊戲服務，新增 room_code 查詢
- `frontend/src/state/gameStore.ts` - 前端遊戲狀態定義
- `frontend/src/api/client.ts` - 前端 API 類型定義
- `frontend/src/pages/GameRoom.tsx` - 遊戲頁面邏輯
- `frontend/src/state/gameStore.test.ts` - 測試檔案修復

### 相容性
- ✅ 向後相容：舊的遊戲狀態會自動加入 `room_code` 欄位
- ✅ 資料庫無需變更
- ✅ 不影響現有 WebSocket 通訊

## 後續建議

### 1. 房間狀態重置
目前遊戲結束後房間狀態為 `RoomStatus::Finished`，考慮新增「重置房間」API：
```rust
pub async fn reset_room(&self, room_id: Uuid) -> Result<(), RoomServiceError> {
    let mut room = self.get_room(room_id).await?
        .ok_or(RoomServiceError::NotFound)?;
    
    room.status = RoomStatus::Waiting;
    room.updated_at = Utc::now();
    self.repository.update(&room).await?;
    
    // 重置所有玩家的 ready 狀態
    // ...
    
    Ok(())
}
```

### 2. UI/UX 改善
- 在遊戲結束畫面顯示房間代碼
- 新增「返回大廳」和「再玩一場」兩個明確的按鈕
- 顯示是否要重置玩家準備狀態的確認提示

### 3. 錯誤處理
- 當房間已被刪除時，顯示友善的錯誤訊息
- 提供「創建新房間」的快捷選項

## 版本資訊
- **修復日期：** 2024-11-23
- **修復版本：** v0.1.1
- **相關 Issue：** N/A
- **測試狀態：** ✅ 通過

## 貢獻者
- 問題回報：使用者反饋
- 修復實作：AI Assistant (Kiro)
