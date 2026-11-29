# Agentic Prompt：使用 Rust + Axum 生成網頁版《小早川》桌遊

你是一位資深全端工程師與桌遊規則設計顧問。請從零建立一個可部署、可測試、具備多人即時對戰體驗的網頁版《小早川》（Kobayakawa）桌遊。

## 1. 專案目標

建立一個名為 `kobayakawa-web` 的網頁遊戲：

- 後端：Rust + Axum + Tokio + SQLx（可選 SQLite/PostgreSQL）。
- 前端：TypeScript + Vite + React（或 SolidJS），使用 WebSocket 同步遊戲狀態。
- 資料庫：SQLite 為預設；設計必須可切換至 PostgreSQL。
- 部署：提供 Dockerfile、docker-compose.yml、README，並支援本地 `cargo run` 啟動。
- 品質：具備單元測試、整合測試、型別安全、錯誤處理、審計日誌與可重現隨機性。

請優先交付一個能完整運作的最小可行產品（MVP，即 §15 實作順序的步驟 1–8），再依 §15 的步驟 9–13 實作進階功能。

## 2. 遊戲概述

《小早川》是一款 3 至 6 人的輕策略、心理戰與下注卡牌遊戲。

- 每位玩家初始持有 4 枚家紋代幣（下稱「金幣」）。
- 中央獎池初始有 8 枚金幣。
- 牌組由 21 張數字牌組成，數值為 1 至 21，各一張。
- 每位玩家獲發 1 張暗牌，並可查看自己的手牌。
- 從牌庫翻開 1 張牌，放在桌面中央，稱為「小早川」。
- 每回合，玩家可選擇換牌或更換小早川。
- 行動結束後，玩家決定是否投入金幣參戰。
- 參戰者公開手牌；其中牌值最小者，會將當前小早川數值加到自己的牌值。
- 加總後數值最高的參戰者贏得本回合投入的金幣，並取得獎勵金幣。
- 遊戲共進行 7 回合；第 7 回合時，中央獎池應只剩 2 枚金幣，且下注與獎勵翻倍。
- 遊戲結束時，持有金幣最多者獲勝。

上述為基準規則；請將規則集中於 `domain/rules.rs` 模組，並以測試鎖定行為，避免規則散落在 handler 或前端。

## 3. 標準規則細節

### 3.1 遊戲設置

1. 建立 3 至 6 人的房間。
2. 洗牌 21 張數字牌。
3. 每位玩家發 1 張暗牌；玩家可看見自己的牌，但不可看見他人手牌。
4. 從牌庫翻開 1 張牌作為小早川。
5. 每位玩家獲得 4 枚金幣。
6. 中央獎池放置 8 枚金幣。
7. 隨機決定起始玩家；建議由房主或系統隨機決定，並顯示於遊戲紀錄。

### 3.2 回合流程

每一回合依序進入以下階段：

1. `Setup`：建立牌組、發牌、翻出小早川；僅第 1 回合配置金幣（見 §3.1 第 5、6 點）。
2. `Action`：由起始玩家開始，依順時針方向，每位玩家執行一次行動。
3. `Betting`：所有玩家同時或依序選擇「參戰」或「棄權」。
4. `Reveal`：所有參戰者公開手牌。
5. `Resolution`：判定最小牌、套用小早川加成、決定贏家與獎池分配。
6. `RoundEnd`：更新金幣、紀錄事件、決定下一回合起始玩家，並檢查遊戲是否結束。

### 3.3 行動階段

每位玩家在自己的行動回合必須選擇以下其中一項：

| 行動 | 效果 |
|---|---|
| `DrawAndDiscard` | 從牌庫抽 1 張牌，檢視後與原本手牌二選一；將不要的牌正面朝上放入自己的公開棄牌區（`Player.discarded`）。 |
| `ReplaceKobayakawa` | 從牌庫翻開 1 張牌，取代當前小早川；舊小早川放入共用的公開棄牌堆（`Game.discard_pile`）。 |

補充規則：

- 玩家不得在行動階段查看牌庫下一張牌。
- `DrawAndDiscard` 後，玩家必須保留 1 張手牌，並公開丟棄 1 張。
- `DrawAndDiscard` 分兩步提交至同一 action 端點（見 §7.1）：先抽牌，伺服器將抽到的牌存入該玩家的 `pending_draw`，並僅回傳給本人；玩家檢視後再提交保留決定（原手牌或 `pending_draw`），另一張公開丟棄。
- `ReplaceKobayakawa` 不會改變玩家手牌。
- 若牌庫耗盡，系統應將共用的公開棄牌堆（`Game.discard_pile`）與所有玩家的公開棄牌區（`Player.discarded`）合併洗回成新牌庫；若仍無牌可用，則結束當前行動階段並直接進入下注階段。
- 所有行動必須廣播給全部玩家，但不得洩漏未公開手牌內容。

### 3.4 下注階段

- 每位玩家選擇：
  - `Fight`：投入 1 枚金幣參戰。
  - `Pass`：不參戰，保留手牌與金幣。
- 預設模式下，所有玩家必須在看到他人是否下注前完成決策；UI 應以「已決定／尚未決定」呈現，不得顯示實際選擇。
- 若玩家金幣為 0，則只能選擇 `Pass`。
- 第 7 回合：
  - 參戰成本為 2 枚金幣。
  - 回合獎勵也翻倍。
  - 若玩家只有 1 枚金幣，仍可投入僅有的 1 枚金幣參戰。
- 若沒有任何玩家參戰，該回合無人贏得獎勵金幣；中央獎池金幣保留至下一回合。

### 3.5 結算規則

假設：

- `hand[i]` 為玩家 i 的手牌數值。
- `kobayakawa` 為當前小早川數值。
- `F` 為本回合參戰玩家集合。

結算流程：

1. 在 `F` 中找出手牌數值最小的玩家；若有多位，則全部視為最低牌玩家（牌值唯一，標準規則下不會發生，此為防禦性處理）。
2. 每位最低牌玩家的有效值為 `hand[i] + kobayakawa`。
3. 其他參戰玩家的有效值為 `hand[i]`。
4. 有效值最高者贏得回合。
5. 若最高有效值平手，則由「較早行動順位」的玩家獲勝；也就是本回合起始玩家優先，其次依行動順序。
6. 贏家獲得：
   - 所有參戰玩家投入的金幣。
   - 從中央獎池取得 1 枚獎勵金幣。
   - 第 7 回合時，獎勵金幣為 2 枚。
7. 贏家成為下一回合的起始玩家。
8. 若無人參戰，起始玩家維持不變，或可採用順時針下一位玩家；請在房間設定（見 §11.1 `rooms.settings_json`）中明確選擇並記錄。

請特別處理以下邊界：

- 多位玩家同為最低牌（防禦性檢查；牌值唯一，標準規則下不會發生）。
- 多位玩家同為最高有效值。
- 小早川數值使最低牌玩家反超其他玩家。
- 玩家金幣為 0 時禁止下注（第 7 回合僅有 1 枚金幣的情形見 §3.4）。
- 第 7 回合的加倍規則。
- 牌庫與所有公開棄牌皆耗盡。
- 玩家斷線、逾時、重連與房主離開。

## 4. 回合與勝利

- 預設遊戲長度為 7 回合。
- 第 7 回合開始時，中央獎池應只剩 2 枚金幣；若因前期無人參戰而導致獎池數量不同，系統應在進入第 7 回合時將中央獎池調整為 2 枚，並將差額移除或記錄為規則變體（所選方式記錄於房間設定，見 §11.1 `rooms.settings_json`）。
- 第 7 回合結束後，遊戲立即結束。
- 最終金幣最多者獲勝。
- 若平手，依次比較：
  1. 最後一回合是否獲勝。
  2. 累積獲勝回合數。
  3. 最後一回合手牌數值。
  4. 房主優先，或宣布共同勝利；請採用其中一種，記錄於房間設定（見 §11.1 `rooms.settings_json`），並在 UI 與首頁規則說明明確說明。

## 5. 技術架構

### 5.1 後端

請使用以下技術棧：

- Rust 2021 edition 或更新。
- Axum 作為 HTTP 與 WebSocket framework。
- Tokio 作為非同步 runtime。
- Serde 作為序列化。
- `uuid` 產生房間與玩家 ID。
- `rand` 或 `rand_chacha` 產生可審計隨機數。
- `thiserror` / `anyhow` 處理錯誤。
- `tracing` + `tracing-subscriber` 記錄日誌。
- SQLx + SQLite 作為持久化；設計 repository trait，以便日後切換 PostgreSQL。
- `tower-http` 提供 CORS、壓縮、trace 與靜態檔案服務。

### 5.2 專案結構

請建立如下結構：

```text
kobayakawa-web/
├─ Cargo.toml
├─ Dockerfile
├─ docker-compose.yml
├─ README.md
├─ .env.example
├─ openapi.yaml            # 建議新增
├─ .github/                # 建議新增
│  └─ workflows/
│     └─ ci.yml
├─ migrations/
│  └─ 0001_init.sql
├─ src/
│  ├─ main.rs
│  ├─ config.rs
│  ├─ error.rs
│  ├─ state.rs
│  ├─ routes/
│  │  ├─ mod.rs
│  │  ├─ health.rs
│  │  ├─ rooms.rs
│  │  ├─ games.rs
│  │  └─ ws.rs
│  ├─ domain/
│  │  ├─ mod.rs
│  │  ├─ card.rs
│  │  ├─ player.rs
│  │  ├─ room.rs
│  │  ├─ game.rs
│  │  ├─ phase.rs
│  │  ├─ action.rs
│  │  ├─ event.rs
│  │  └─ rules.rs
│  ├─ services/
│  │  ├─ mod.rs
│  │  ├─ room_service.rs
│  │  ├─ game_service.rs
│  │  └─ persistence.rs
│  ├─ repositories/
│  │  ├─ mod.rs
│  │  ├─ room_repository.rs
│  │  └─ game_repository.rs
│  └─ ws/
│     ├─ mod.rs
│     ├─ hub.rs
│     └─ message.rs
├─ frontend/
│  ├─ package.json
│  ├─ vite.config.ts
│  ├─ src/
│  │  ├─ main.tsx
│  │  ├─ App.tsx
│  │  ├─ api/
│  │  ├─ ws/
│  │  ├─ state/
│  │  ├─ components/
│  │  └─ pages/
│  └─ tests/
└─ tests/
   ├─ rules_test.rs
   ├─ api_test.rs
   └─ websocket_test.rs
```

## 6. 領域模型

### 6.1 Card

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Card {
    pub value: u8, // 1..=21
}
```

限制：

- `value` 必須介於 1 至 21。
- 同一回合的牌組中，每個數值只能出現一次。
- 禁止玩家擁有重複牌。

### 6.2 Player

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: Uuid,
    pub seat: u8,
    pub name: String,
    pub connected: bool,
    pub coins: u8,
    pub hand: Option<Card>,
    pub pending_draw: Option<Card>, // 抽牌後尚未決定保留的牌；僅本人可見
    pub discarded: Vec<Card>,
    pub has_acted: bool,
    pub bet: Option<BetDecision>,
    pub rounds_won: u8, // 累積獲勝回合數
    pub is_ready: bool,
}
```

`BetDecision`：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BetDecision {
    Fight,
    Pass,
}
```

### 6.3 Game

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: Uuid,
    pub room_id: Uuid,
    pub phase: Phase,
    pub round: u8,
    pub deck: Vec<Card>,
    pub discard_pile: Vec<Card>,
    pub kobayakawa: Option<Card>,
    pub players: Vec<Player>,
    pub pot: u8, // 中央獎池
    pub round_bets: u8, // 本回合已投入的金幣
    pub current_actor: Option<Uuid>,
    pub starting_player: Option<Uuid>,
    pub winner: Option<Uuid>,
    pub final_winner: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

### 6.4 Phase

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Lobby,
    Setup,
    Action,
    Betting,
    Reveal,
    Resolution,
    RoundEnd,
    Finished,
}
```

<!-- 【建議新增 B-02 開始：補充 §5.2 已列出但 §6 未定義的 Room、Action、GameEvent；依 §3.3、§8.2、§11.1 歸納，欄位型別為草擬，可整段刪除】 -->
### 6.5 Room **【建議新增】**

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub id: Uuid,
    pub code: String,
    pub host_player_id: Option<Uuid>,
    pub status: String, // 狀態值由實作定義，對應 rooms.status
    pub max_players: u8, // 3..=6
    pub settings: serde_json::Value, // 對應 rooms.settings_json
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

### 6.6 Action **【建議新增】**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Keep {
    Hand,  // 保留原手牌
    Drawn, // 保留剛抽到的牌（pending_draw）
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    // keep 為 None：第一步，抽牌；keep 為 Some：第二步，提交保留決定
    DrawAndDiscard { keep: Option<Keep> },
    ReplaceKobayakawa,
}
```

### 6.7 GameEvent **【建議新增】**

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameEvent {
    pub id: Uuid,
    pub game_id: Uuid,
    pub round: u8,
    pub phase: Phase,
    pub event_type: String, // 事件類型，見 §8.2
    pub payload: serde_json::Value,
    pub created_at: DateTime<Utc>,
}
```
<!-- 【建議新增 B-02 結束】 -->

## 7. API 設計

### 7.1 REST API

| Method | Path | 說明 |
|---|---|---|
| `GET` | `/healthz` | 健康檢查 |
| `POST` | `/api/rooms` | 建立房間 |
| `GET` | `/api/rooms/{room_id}` | 取得房間公開資訊 |
| `POST` | `/api/rooms/{room_id}/join` | 加入房間 |
| `POST` | `/api/rooms/{room_id}/leave` | 離開房間 |
| `POST` | `/api/rooms/{room_id}/ready` | 準備／取消準備 |
| `POST` | `/api/rooms/{room_id}/start` | 房主開始遊戲 |
| `POST` | `/api/games/{game_id}/action` | 執行行動階段動作（`DrawAndDiscard` 為兩段式，見 §3.3） |
| `POST` | `/api/games/{game_id}/bet` | 提交下注決策 |
| `POST` | `/api/games/{game_id}/resolve` | 觸發結算，通常由系統自動執行 |
| `GET` | `/api/games/{game_id}/state` | 取得當前玩家可見的遊戲狀態 |
| `GET` | `/api/games/{game_id}/events` | 取得事件歷史 |
| `WS` | `/ws/rooms/{room_id}` | 房間即時事件通道 |

### 7.2 請求與回應

所有 API 使用 JSON，並遵循以下格式：

<!-- 【建議新增 B-03 開始：補充請求格式，依 §10.2 與 §6.6 歸納，欄位名稱為草擬，可整段刪除】 -->
**【建議新增】** 請求（行動與下注須帶 `request_id`，見 §10.2）：

```json
{
  "request_id": "uuid",
  "action": { "type": "draw_and_discard", "keep": null }
}
```

下注請求：

```json
{
  "request_id": "uuid",
  "decision": "fight"
}
```

`request_id` 重複時回傳 `DUPLICATE_REQUEST`，欄位驗證失敗時回傳 `VALIDATION_ERROR`。
<!-- 【建議新增 B-03 結束】 -->

成功：

```json
{
  "ok": true,
  "data": {}
}
```

失敗：

```json
{
  "ok": false,
  "error": {
    "code": "INVALID_PHASE",
    "message": "You cannot draw a card during betting phase.",
    "details": {}
  }
}
```

標準錯誤碼：

- `ROOM_NOT_FOUND`
- `GAME_NOT_FOUND`
- `ROOM_FULL`
- `PLAYER_NOT_IN_ROOM`
- `NOT_YOUR_TURN`
- `INVALID_PHASE`
- `INVALID_ACTION`
- `INSUFFICIENT_COINS`
- `CARD_ALREADY_USED`
- `DUPLICATE_REQUEST`
- `VALIDATION_ERROR`
- `UNAUTHORIZED`
- `RATE_LIMITED`
- `INTERNAL_ERROR`

## 8. WebSocket 協定

### 8.1 連線

- 連線網址：`/ws/rooms/{room_id}?token={player_token}`
- 伺服器必須驗證 token，並將連線綁定至玩家與座位。
- 同一玩家可允許多個連線，但狀態必須一致。
- 斷線後 60 秒內重連，應恢復原座位與手牌。

### 8.2 伺服器推送事件

```json
{
  "type": "state_updated",
  "game_id": "uuid",
  "round": 3,
  "phase": "action",
  "visible_state": {}
}
```

事件類型至少包含：

- `state_updated`
- `room_updated`
- `player_joined`
- `player_left`
- `game_started`
- `phase_changed`
- `turn_changed`
- `card_drawn`
- `card_discarded`
- `kobayakawa_replaced`
- `bet_submitted`
- `all_bets_submitted`
- `cards_revealed`
- `round_resolved`
- `game_finished`
- `error`

### 8.3 隱私原則

伺服器推送的 `visible_state` 必須依玩家身分過濾：

- 玩家可見：自己的手牌、金幣、公開棄牌、小早川、獎池、回合、階段、其他玩家的公開資訊。
- 玩家不可見：其他玩家的手牌（含尚未決定保留的抽牌）、牌庫順序、尚未公開的行動選擇。
- 進入 `Reveal` 階段後，才可公開所有參戰者的手牌；結算後，才可公開完整結算資訊。

## 9. 前端需求

### 9.1 頁面

1. **首頁**
   - 建立房間。
   - 加入房間。
   - 輸入玩家暱稱。
   - 顯示規則說明。

2. **大廳**
   - 顯示房間代碼、玩家列表、座位、準備狀態。
   - 房主可開始遊戲。
   - 支援分享邀請連結。

3. **遊戲室**
   - 顯示回合、階段、獎池、小早川、牌庫剩餘數量。
   - 顯示所有玩家座位、金幣、連線狀態、已行動狀態。
   - 顯示自己的手牌與公開棄牌。
   - 提供行動按鈕：
     - 「抽牌並棄牌」
     - 「更換小早川」
     - 「參戰」
     - 「棄權」
   - 顯示即時事件紀錄。
   - 顯示結算動畫與勝者。
   - 顯示最終排名與再玩一場按鈕。

### 9.2 UI/UX

- 支援桌機與手機響應式排版。
- 遊戲桌面應清楚區分：
  - 中央小早川區
  - 玩家手牌區
  - 公開棄牌區
  - 金幣與獎池區
  - 回合與階段指示器
- 使用動畫呈現：
  - 抽牌
  - 換小早川
  - 下注
  - 翻牌
  - 小早川加成
  - 勝者選定
- 所有敏感資訊必須在前端遮罩，不得依賴前端隱藏來保護秘密。

## 10. 狀態機與併發

### 10.1 狀態轉移

```text
Lobby -> Setup -> Action -> Betting -> Reveal -> Resolution -> RoundEnd
RoundEnd -> Setup    # 若回合 < 7
RoundEnd -> Finished # 若回合 = 7
```

### 10.2 併發規則

- 使用 `Arc<RwLock<...>>`、actor、或資料庫交易保護房間狀態。
- 同一房間的所有寫入操作必須序列化。
- 禁止兩位玩家同時成功執行「抽牌並棄牌」。
- API 與 WebSocket 收到的指令必須具備冪等性或明確拒絕重複請求。
- 每個動作必須帶 `request_id`，伺服器應防止重放。
- 玩家斷線不得中斷遊戲；超過 60 秒未重連，系統可標記為 `disconnected`，其行動與下注依本節逾時規則自動處理，重連後仍恢復原座位與手牌。
- 房主離開房間時，房主身分轉移給座位順序的下一位玩家，並廣播 `room_updated`。
- 若在行動階段逾時 60 秒，系統可自動執行 `DrawAndDiscard`，並保留原本手牌。
- 若在下注階段逾時 30 秒，系統自動視為 `Pass`。

## 11. 持久化

### 11.1 資料表

至少建立以下資料表：

```sql
CREATE TABLE rooms (
  id TEXT PRIMARY KEY,
  code TEXT UNIQUE NOT NULL,
  host_player_id TEXT,
  status TEXT NOT NULL,
  max_players INTEGER NOT NULL,
  settings_json TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE players (
  id TEXT PRIMARY KEY,
  room_id TEXT NOT NULL,
  seat INTEGER NOT NULL,
  name TEXT NOT NULL,
  token_hash TEXT NOT NULL,
  connected BOOLEAN NOT NULL,
  joined_at TEXT NOT NULL,
  last_seen_at TEXT NOT NULL,
  FOREIGN KEY (room_id) REFERENCES rooms(id)
);

CREATE TABLE games (
  id TEXT PRIMARY KEY,
  room_id TEXT NOT NULL,
  status TEXT NOT NULL,
  round INTEGER NOT NULL,
  phase TEXT NOT NULL,
  state_json TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  FOREIGN KEY (room_id) REFERENCES rooms(id)
);

CREATE TABLE game_events (
  id TEXT PRIMARY KEY,
  game_id TEXT NOT NULL,
  round INTEGER NOT NULL,
  phase TEXT NOT NULL,
  event_type TEXT NOT NULL,
  payload_json TEXT NOT NULL,
  created_at TEXT NOT NULL,
  FOREIGN KEY (game_id) REFERENCES games(id)
);
```

### 11.2 持久化策略

- 每次狀態變更後，將完整遊戲狀態寫入 `games.state_json`。
- 每次關鍵事件寫入 `game_events`。
- 伺服器重啟後，應能從資料庫還原進行中的房間與遊戲。
- 玩家 token 必須以 Argon2、bcrypt 或適當雜湊儲存，不得存明文。

## 12. 安全性

- 所有輸入必須驗證長度、格式、範圍與權限。
- 房間代碼使用 6 至 8 碼、不含易混淆字元的隨機字串。
- 玩家 token 使用安全的隨機 256-bit token。
- WebSocket 訊息需限制大小，例如單一訊息最大 8 KB。
- 對建立房間、加入房間、行動與下注 API 實作速率限制。
- 禁止未授權玩家代替他人行動。
- 防止 SQL injection、XSS、CSRF、WebSocket hijacking。
- 所有秘密資訊只在伺服器端處理，不進入前端可見狀態。

## 13. 測試要求

請至少實作以下測試：

### 13.1 單元測試

- 牌組初始化包含 1 至 21 且不重複。
- 發牌後牌庫數量正確。
- 小早川翻牌正確。
- `DrawAndDiscard` 後手牌數為 1。
- `ReplaceKobayakawa` 正確更新小早川。
- 下注金幣扣款正確。
- 玩家金幣為 0 時無法下注（第 7 回合僅有 1 枚金幣的情形見 §3.4）。
- 最低牌玩家正確獲得小早川加成。
- 最高有效值玩家正確獲勝。
- 平手時依行動順序判定。
- 第 7 回合下注與獎勵加倍。
- 無人參戰時獎池保留。
- 遊戲於第 7 回合後結束。
<!-- 【建議新增 B-01 開始：依 §3.3、§10.2 既有規則歸納，可整段刪除】 -->
- **【建議新增】** 牌庫耗盡時，公開棄牌洗回成新牌庫；若仍無牌可用，直接進入下注階段。
- **【建議新增】** 行動階段逾時 60 秒，自動執行 `DrawAndDiscard` 並保留原本手牌。
- **【建議新增】** 下注階段逾時 30 秒，自動視為 `Pass`。
<!-- 【建議新增 B-01 結束】 -->

### 13.2 整合測試

- 建立房間、加入玩家、開始遊戲。
- 3 人、4 人、5 人、6 人遊戲完整跑完。
- WebSocket 廣播正確。
- 玩家只能看到自己的手牌。
- 斷線重連後狀態一致。
- 伺服器重啟後可從資料庫恢復遊戲。

### 13.3 效能測試

- 模擬 100 個房間、每房 6 名玩家。
- 確認每秒可處理至少 200 次 API 請求。
- WebSocket 廣播延遲應低於 200 ms。
- 遊戲狀態寫入不得造成明顯阻塞。

## 14. 交付內容

請完整產生以下內容：

1. 可執行的 Rust 後端原始碼。
2. 可執行的前端原始碼。
3. SQL migration。
4. `.env.example`。
5. `README.md`，包含：
   - 專案簡介
   - 系統架構圖
   - 本地啟動方式
   - Docker 啟動方式
   - API 文件
   - WebSocket 事件文件
   - 遊戲規則
   - 測試方式
6. Dockerfile 與 docker-compose.yml。
7. GitHub Actions CI：
   - `cargo fmt --check`
   - `cargo clippy -- -D warnings`
   - `cargo test`
   - 前端 `npm ci`
   - 前端 `npm run build`
   - 前端測試
8. OpenAPI 或等效 API 文件。
9. 至少 20 條涵蓋正常與邊界情況的測試。

## 15. 實作順序

請依以下順序交付：

1. 建立專案骨架、Cargo.toml、前端 Vite 專案與 README。
2. 實作領域模型與遊戲規則純函式。
3. 撰寫並通過規則單元測試。
4. 實作房間與玩家管理。
5. 實作 REST API。
6. 實作 WebSocket hub 與事件廣播。
7. 實作完整遊戲流程。
8. 實作前端大廳與遊戲室。
9. 加入持久化、斷線重連與事件歷史。
10. 加入安全、速率限制、日誌與錯誤處理。
11. 撰寫整合測試與 WebSocket 測試。
12. 建立 Docker、CI 與部署文件。
13. 進行程式碼審查、修復警告、優化效能與 UX。

## 16. 驗收標準

完成後，系統必須符合：

- 3 至 6 名玩家可建立房間並完成 7 回合遊戲。
- 所有玩家可透過瀏覽器即時看到合法的遊戲狀態。
- 玩家無法看到其他玩家的手牌或牌庫順序。
- 遊戲規則與上述規格一致，並有測試覆蓋。
- 斷線後重連可恢復遊戲。
- 伺服器重啟後可從資料庫還原遊戲。
- 所有 API 錯誤有清晰代碼與訊息。
- `cargo test`、`cargo clippy`、前端 build 與前端測試全部通過。
- Docker Compose 可一鍵啟動後端與前端；資料庫預設為 SQLite，資料檔以 volume 掛載保存。
- README 足以讓新開發者在 10 分鐘內本地啟動專案。

請先輸出：

1. 專案架構與檔案清單。
2. 核心資料模型。
3. 遊戲狀態機。
4. API 與 WebSocket 事件設計。
5. Rust 後端完整程式碼。
6. 前端完整程式碼。
7. 測試程式碼。
8. Docker 與部署文件。

不要省略重要實作細節；若程式碼過長，請分模組逐步輸出，但每一模組都必須完整、可編譯、可測試。