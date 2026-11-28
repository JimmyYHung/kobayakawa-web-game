# 修復：房間頁面即時更新和 AI 按鈕顯示問題

## 問題描述

### 問題 1：重整網頁後 AI 按鈕消失
當有新人類玩家加入房間後，房主重新整理頁面會導致「加入 AI 玩家」按鈕消失。

### 問題 2：玩家列表不會自動更新
- 當有新玩家加入時，其他玩家的頁面不會自動顯示新玩家
- 玩家準備狀態無法即時顯示給其他玩家
- 沒有視覺指示器顯示哪些玩家已經準備完成

## 根本原因分析

### 後端問題

1. **`set_ready` 未廣播事件**（`room_service.rs`）：
   - 當玩家設定準備狀態時，後端沒有透過 WebSocket 廣播 `PlayerReady` 事件
   - 導致其他玩家無法即時看到準備狀態變化

2. **`join_room` 未廣播事件**（`room_service.rs`）：
   - 當真人玩家加入時，沒有發送 `PlayerJoined` 事件
   - 導致房間內其他玩家無法即時看到新玩家加入

3. **`join_ai` 廣播不完整**（`room_service.rs`）：
   - 只發送 `RoomUpdated` 事件，沒有發送 `PlayerJoined` 和 `PlayerReady` 事件
   - 導致前端無法正確追蹤 AI 玩家的加入和準備狀態

### 前端問題

1. **WebSocket 事件處理不完整**（`Lobby.tsx`）：
   - `player_joined` 事件處理器只更新人數計數，沒有重新獲取完整玩家列表
   - `player_left` 事件處理器同樣問題
   - `room_updated` 事件沒有更新準備狀態追蹤

2. **準備狀態追蹤缺失**：
   - 沒有維護一個 `readyPlayers` 集合來追蹤所有玩家的準備狀態
   - 頁面重整後無法正確初始化當前玩家的準備狀態

3. **玩家列表無視覺指示**：
   - 沒有顯示玩家準備狀態的圖示
   - 沒有標示誰是房主
   - 沒有區分真人和 AI 玩家的視覺提示

## 解決方案

### 後端修改

#### 1. `room_service.rs` - 修復 `set_ready` 廣播

**檔案**：`kobayakawa-web/src/services/room_service.rs`

```rust
pub async fn set_ready(
    &self,
    room_id: Uuid,
    player_id: Uuid,
    ready: bool,
) -> Result<(), RoomServiceError> {
    self.repository
        .get(room_id)
        .await?
        .ok_or(RoomServiceError::NotFound)?;

    self.persistence.set_player_ready(player_id, ready).await?;

    // 新增：廣播玩家準備狀態
    if let Some(hub) = &self.ws_hub {
        hub.broadcast_to_room(
            room_id,
            crate::ws::message::ServerMessage::PlayerReady {
                player_id,
                ready,
            },
        )
        .await;
    }

    Ok(())
}
```

#### 2. `room_service.rs` - 修復 `join_room` 廣播

```rust
pub async fn join_room(
    &self,
    code: &str,
    player_name: String,
) -> Result<(Room, Uuid, u8, String), RoomServiceError> {
    // ... 建立玩家的程式碼 ...

    // 新增：廣播玩家加入事件
    if let Some(hub) = &self.ws_hub {
        hub.broadcast_to_room(
            room.id,
            crate::ws::message::ServerMessage::PlayerJoined {
                player: serde_json::json!({
                    "id": player_id,
                    "seat": seat,
                    "name": player.name,
                    "controller": "human",
                    "is_ready": false,
                }),
            },
        )
        .await;
    }

    Ok((room, player_id, seat, token))
}
```

#### 3. `room_service.rs` - 完善 `join_ai` 廣播

```rust
pub async fn join_ai(
    &self,
    code: &str,
    strategy: u8,
) -> Result<(Room, Uuid, u8), RoomServiceError> {
    // ... 建立 AI 玩家的程式碼 ...
    
    // AI players are auto-ready
    self.persistence.set_player_ready(player_id, true).await.ok();

    // 完整的事件廣播
    if let Some(hub) = &self.ws_hub {
        // 1. 發送 PlayerJoined 事件
        hub.broadcast_to_room(
            room.id,
            crate::ws::message::ServerMessage::PlayerJoined {
                player: serde_json::json!({
                    "id": player_id,
                    "seat": seat,
                    "name": player.name,
                    "controller": "ai",
                    "is_ready": true,
                }),
            },
        )
        .await;

        // 2. 發送 PlayerReady 事件（AI 自動準備）
        hub.broadcast_to_room(
            room.id,
            crate::ws::message::ServerMessage::PlayerReady {
                player_id,
                ready: true,
            },
        )
        .await;

        // 3. 發送完整的房間更新
        let player_count = self.repository.count_players(room.id).await.unwrap_or(0);
        let players = self.persistence.get_players(room.id).await.unwrap_or_default();
        let mut room_resp: crate::routes::rooms::RoomResponse = room.clone().into();
        room_resp.player_count = player_count;
        room_resp.players = players.into_iter().map(|p| {
            crate::routes::rooms::PlayerResponse::from(p)
        }).collect();
        let room_value = serde_json::to_value(&room_resp).unwrap_or_default();
        hub.broadcast_to_room(room.id, crate::ws::message::ServerMessage::RoomUpdated { room: room_value }).await;
    }

    Ok((room, player_id, seat))
}
```

### 前端修改

#### 1. `Lobby.tsx` - 新增準備狀態追蹤

**檔案**：`kobayakawa-web/frontend/src/pages/Lobby.tsx`

```typescript
// 新增狀態
const [readyPlayers, setReadyPlayers] = useState<Set<string>>(new Set());
```

#### 2. 改善 WebSocket 事件處理

**`room_updated` 事件**：
```typescript
const unsubscribeRoom = wsClient.on('room_updated', (msg) => {
  setRoom(msg.room);
  // 更新準備狀態集合
  if (msg.room.players) {
    const ready = new Set<string>(
      msg.room.players.filter((p: any) => p.is_ready).map((p: any) => p.id as string)
    );
    setReadyPlayers(ready);
  }
});
```

**`player_joined` 事件**：
```typescript
const unsubscribePlayerJoined = wsClient.on('player_joined', async (_msg) => {
  // 重新獲取完整房間資料以更新玩家列表
  try {
    const data = await roomApi.getByCode(roomCode!);
    setRoom(data);
    const ready = new Set<string>(data.players.filter(p => p.is_ready).map(p => p.id));
    setReadyPlayers(ready);
  } catch (err) {
    console.error('Failed to refresh room:', err);
  }
});
```

**`player_left` 事件**：
```typescript
const unsubscribePlayerLeft = wsClient.on('player_left', async (_msg) => {
  if (_msg.player_id === playerId) {
    clearAuth();
    navigate('/');
  } else {
    // 重新獲取完整房間資料
    try {
      const data = await roomApi.getByCode(roomCode!);
      setRoom(data);
      const ready = new Set<string>(data.players.filter(p => p.is_ready).map(p => p.id));
      setReadyPlayers(ready);
    } catch (err) {
      console.error('Failed to refresh room:', err);
    }
  }
});
```

**`player_ready` 事件**：
```typescript
const unsubscribePlayerReady = wsClient.on('player_ready', (msg) => {
  // 更新當前玩家的準備狀態
  if (msg.player_id === playerId) {
    setIsReady(msg.ready);
  }
  // 更新準備玩家集合
  setReadyPlayers((prev) => {
    const updated = new Set(prev);
    if (msg.ready) {
      updated.add(msg.player_id);
    } else {
      updated.delete(msg.player_id);
    }
    return updated;
  });
});
```

#### 3. 初始化房間資料時載入準備狀態

```typescript
const fetchRoom = async () => {
  try {
    const data = await roomApi.getByCode(roomCode!);
    setRoom(data);
    setSettings(data.settings);
    // 初始化準備玩家集合
    const ready = new Set<string>(data.players.filter(p => p.is_ready).map(p => p.id));
    setReadyPlayers(ready);
    // 設定當前玩家的準備狀態
    const currentPlayer = data.players.find(p => p.id === playerId);
    if (currentPlayer) {
      setIsReady(currentPlayer.is_ready);
    }
  } catch (err) {
    setError(err instanceof Error ? err.message : '載入房間失敗');
  } finally {
    setLoading(false);
  }
};
```

#### 4. 改善玩家列表視覺顯示

```tsx
<div className="card mb-4">
  <h3 style={{ marginBottom: '16px' }}>玩家列表</h3>
  <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(160px, 1fr))', gap: '12px' }}>
    {room.players.map((p) => {
      const isPlayerReady = readyPlayers.has(p.id) || p.is_ready;
      const isPlayerHost = p.id === room.host_player_id;
      return (
        <div 
          key={p.id} 
          className="player-area"
          style={{
            borderColor: isPlayerReady ? 'var(--color-success)' : undefined,
            borderWidth: isPlayerReady ? '2px' : undefined,
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '4px', marginBottom: '4px' }}>
            <p className="player-name" style={{ margin: 0, flex: 1 }}>
              {p.name}
              {isPlayerHost && ' 👑'}
            </p>
            {isPlayerReady && <span style={{ fontSize: '20px' }}>✓</span>}
          </div>
          <p className="text-muted" style={{ margin: 0 }}>
            {p.controller === 'ai' ? '🤖 AI' : '👤 真人'} · 座位 {p.seat}
          </p>
          {isPlayerReady && (
            <p className="text-muted" style={{ margin: 0, fontSize: '12px', color: 'var(--color-success)' }}>
              已準備
            </p>
          )}
        </div>
      );
    })}
  </div>
</div>
```

## 改善效果

### 功能改善

1. **即時更新**：
   - ✅ 玩家加入時，所有房間成員即時看到新玩家
   - ✅ 玩家離開時，自動更新玩家列表
   - ✅ 準備狀態變化即時廣播給所有玩家
   - ✅ AI 玩家加入時自動顯示為已準備

2. **頁面重整後狀態恢復**：
   - ✅ 重整後正確載入所有玩家的準備狀態
   - ✅ 重整後 AI 按鈕正確顯示（若為房主）
   - ✅ 重整後當前玩家的準備狀態正確顯示

3. **視覺改善**：
   - ✅ 已準備的玩家卡片顯示綠色邊框
   - ✅ 已準備的玩家顯示 ✓ 圖示
   - ✅ 房主顯示 👑 圖示
   - ✅ AI 玩家顯示 🤖 圖示，真人玩家顯示 👤 圖示
   - ✅ 已準備玩家下方顯示「已準備」文字

### WebSocket 事件流程

#### 玩家加入流程
```
1. 前端調用 roomApi.joinByCode() 或 roomApi.joinAi()
2. 後端 room_service 建立玩家
3. 後端廣播 PlayerJoined 事件 → 所有房間成員收到
4. 如果是 AI，後端再廣播 PlayerReady 事件 → 所有成員看到 AI 已準備
5. 後端廣播 RoomUpdated 事件 → 更新完整房間狀態
6. 前端接收事件，自動重新獲取房間資料
7. UI 更新，顯示新玩家
```

#### 準備狀態變更流程
```
1. 前端調用 roomApi.setReady(ready: boolean)
2. 後端 room_service 更新資料庫
3. 後端廣播 PlayerReady 事件 → 所有房間成員收到
4. 前端接收事件：
   - 如果是當前玩家，更新本地 isReady 狀態
   - 更新 readyPlayers 集合
5. UI 重新渲染，顯示/隱藏準備標記
```

#### 頁面重整流程
```
1. 前端 useEffect 執行 fetchRoom()
2. 調用 roomApi.getByCode() 獲取完整房間資料
3. 解析 room.players 陣列：
   - 找到當前玩家，設定 isReady
   - 收集所有 is_ready=true 的玩家 ID，建立 readyPlayers 集合
4. 設定 room 狀態觸發 UI 重新渲染
5. 玩家列表正確顯示所有玩家和準備狀態
6. 房主正確看到 AI 按鈕
```

## 測試檢查清單

### 功能測試

- [ ] **玩家加入即時更新**
  - 建立房間（玩家 A）
  - 開啟另一個瀏覽器加入房間（玩家 B）
  - 玩家 A 的頁面應即時顯示玩家 B

- [ ] **準備狀態即時更新**
  - 玩家 B 點擊「準備完成」
  - 玩家 A 的頁面應即時看到玩家 B 的準備標記

- [ ] **AI 加入即時更新**
  - 玩家 A（房主）點擊「加入隨機 AI」
  - 玩家 B 的頁面應即時看到 AI 玩家
  - AI 玩家應顯示為已準備

- [ ] **頁面重整後狀態恢復**
  - 加入 2 個 AI 和 1 個真人玩家
  - 真人玩家點擊準備
  - 房主重新整理頁面
  - 應看到：
    - 所有玩家（包括 AI）
    - AI 按鈕仍然可見（人數未滿時）
    - 真人玩家的準備狀態正確顯示
    - 自己的準備狀態正確顯示

- [ ] **玩家離開即時更新**
  - 玩家 B 點擊「離開房間」
  - 玩家 A 的頁面應即時移除玩家 B

### 視覺測試

- [ ] 已準備的玩家卡片有綠色邊框
- [ ] 已準備的玩家顯示 ✓ 圖示
- [ ] 房主顯示 👑 圖示
- [ ] AI 玩家顯示 🤖 圖示
- [ ] 真人玩家顯示 👤 圖示
- [ ] 已準備玩家下方顯示「已準備」綠色文字

### 邊界條件測試

- [ ] 房間滿員時 AI 按鈕正確禁用
- [ ] 重整後房間滿員時 AI 按鈕仍禁用
- [ ] 非房主看不到 AI 按鈕和開始遊戲按鈕
- [ ] 非房主重整後仍看不到 AI 按鈕

## 相關檔案

### 後端
- `kobayakawa-web/src/services/room_service.rs` - 主要修改
- `kobayakawa-web/src/ws/message.rs` - WebSocket 訊息定義（已存在）

### 前端
- `kobayakawa-web/frontend/src/pages/Lobby.tsx` - 主要修改

## 版本資訊

- **修改日期**：2024-11-28
- **修改類型**：功能修復 + UX 改進
- **影響範圍**：房間等待頁面的即時更新機制
- **向後相容性**：是
- **需要資料庫遷移**：否

## 注意事項

1. **WebSocket 連接要求**：此修復依賴 WebSocket 正常工作。如果 WebSocket 連接失敗，仍會回退到手動重新整理。

2. **效能考量**：當 `player_joined` 或 `player_left` 事件觸發時，前端會重新獲取完整房間資料。在高頻率加入/離開的情況下可能產生額外的 API 請求。

3. **型別安全**：前端使用 `Set<string>` 明確指定型別，避免 TypeScript 型別推斷錯誤。

4. **準備狀態同步**：準備狀態透過兩種方式同步：
   - WebSocket 事件（即時）
   - API 輪詢（重整後初始化）
   
   確保兩種方式的資料來源一致。
