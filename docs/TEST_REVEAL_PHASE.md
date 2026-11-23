# Reveal 階段測試指南

## 測試目標

驗證下注完成後，遊戲會：
1. 自動進入 Reveal 階段
2. 顯示所有選擇 Fight 的玩家手牌
3. 隱藏選擇 Pass 的玩家手牌
4. 顯示「繼續」按鈕
5. 點擊後進入 Resolution 階段並結算

## 啟動遊戲

```bash
# 後端
cd kobayakawa-web
cargo run

# 前端（新終端）
cd kobayakawa-web/frontend
npm run dev
```

## 測試步驟

### 1. 準備遊戲

1. 打開瀏覽器訪問 `http://localhost:5173`
2. 創建房間（3-4 名玩家）
3. 加入玩家或添加 AI
4. 開始遊戲

### 2. 進行到下注階段

1. 每個玩家完成行動階段（抽牌/換小早川）
2. 遊戲自動進入 Betting 階段

### 3. 測試場景 A：所有玩家 Fight

**操作**：
- 玩家 1：選擇「參戰」
- 玩家 2：選擇「參戰」
- 玩家 3：選擇「參戰」

**預期結果**：
1. ✅ 最後一個玩家下注後，遊戲立即進入 Reveal 階段
2. ✅ 所有玩家的手牌都顯示（因為都選擇了 Fight）
3. ✅ 顯示金色大卡片標題「🎴 手牌揭露」
4. ✅ 顯示「繼續 →」按鈕
5. ✅ 點擊按鈕後進入 Resolution 階段
6. ✅ 勝者獲得籌碼
7. ✅ 遊戲進入下一局

**檢查點**：
```
- [ ] Phase 顯示為「揭露階段」
- [ ] 所有玩家手牌可見
- [ ] 下注決策顯示（Fight/Pass 標籤）
- [ ] 「繼續」按鈕可點擊
- [ ] 點擊後進入結算
```

### 4. 測試場景 B：混合 Fight 和 Pass

**操作**：
- 玩家 1：選擇「參戰」
- 玩家 2：選擇「棄權」
- 玩家 3：選擇「參戰」

**預期結果**：
1. ✅ 最後一個玩家下注後，遊戲進入 Reveal 階段
2. ✅ 玩家 1 和 3 的手牌顯示
3. ✅ 玩家 2 的手牌**不顯示**（顯示「?」或隱藏）
4. ✅ 所有玩家的下注決策都顯示
5. ✅ 點擊「繼續」後正確結算

**檢查點**：
```
- [ ] Fight 玩家手牌可見
- [ ] Pass 玩家手牌隱藏
- [ ] 下注標籤正確（Fight 紅色，Pass 綠色）
- [ ] 只有 Fight 玩家參與勝負計算
```

### 5. 測試場景 C：所有玩家 Pass

**操作**：
- 所有玩家選擇「棄權」

**預期結果**：
1. ✅ 進入 Reveal 階段
2. ✅ **沒有任何玩家手牌顯示**（因為都 Pass 了）
3. ✅ 顯示「繼續」按鈕
4. ✅ 點擊後顯示「無人參戰，獎池保留」
5. ✅ 獎池累積到下一局

**檢查點**：
```
- [ ] 所有手牌隱藏
- [ ] 顯示「無人參戰」提示
- [ ] 獎池數字正確累積
```

### 6. 測試場景 D：AI 玩家

**操作**：
- 添加 1-2 個 AI 玩家
- 進行到下注階段
- 觀察 AI 自動下注

**預期結果**：
1. ✅ AI 自動選擇 Fight 或 Pass
2. ✅ 所有玩家（包括 AI）下注完成後進入 Reveal
3. ✅ AI 的手牌正確顯示/隱藏
4. ✅ 人類玩家可以點擊「繼續」

**檢查點**：
```
- [ ] AI 下注不會卡住
- [ ] AI 手牌可見性規則一致
- [ ] 人類玩家能控制流程
```

## 調試資訊

### 後端日誌

查看控制台輸出：
```
[DEBUG] process_bet: phase after Rules::process_bet=Reveal
[DEBUG] process_bet: broadcasting state update, phase=Reveal
```

### 前端調試

打開瀏覽器開發者工具（F12）查看：

**Console 日誌**：
```javascript
[toGameState] Raw players data: ...
[GameRoom] Button state: { gamePhase: 'reveal', ... }
```

**Network 標籤**：
- WebSocket 連接狀態
- `/api/games/:id/bet` 請求
- `/api/games/:id/continue` 請求

### 狀態檢查

遊戲狀態應該顯示：
```json
{
  "phase": "reveal",
  "players": [
    {
      "name": "Player 1",
      "bet": "fight",
      "hand": 5,     // 可見（選擇 Fight）
      ...
    },
    {
      "name": "Player 2",
      "bet": "pass",
      "hand": null,  // 隱藏（選擇 Pass）
      ...
    }
  ]
}
```

## 常見問題

### Q1: 下注後沒有進入 Reveal 階段

**可能原因**：
- 後端未正確編譯新代碼
- WebSocket 連接斷開

**解決方法**：
```bash
# 重新編譯後端
cd kobayakawa-web
cargo build
cargo run

# 刷新前端頁面
```

### Q2: 手牌沒有顯示

**可能原因**：
- 前端的 `showHand` 邏輯問題
- 後端返回的 `hand` 值為 `null`

**檢查**：
```javascript
// 開發者工具 Console
console.log('Phase:', game.phase);
console.log('Players:', game.players);
```

**預期**：Fight 玩家的 `hand` 應該是數字，Pass 玩家的 `hand` 應該是 `null`

### Q3: 點擊「繼續」沒反應

**可能原因**：
- API 端點未正確配置
- 請求被攔截

**檢查**：
1. Network 標籤查看 `/api/games/:id/continue` 請求
2. 確認返回狀態碼 200
3. 查看後端日誌是否有錯誤

### Q4: AI 玩家卡住

**可能原因**：
- AI 調度器沒有正確處理 Reveal 階段

**解決**：
- Reveal 階段不應該有 AI 動作
- 只有人類玩家點擊「繼續」

## 性能指標

預期響應時間：
- 下注到 Reveal 轉換：< 100ms
- WebSocket 廣播延遲：< 50ms
- 點擊「繼續」到 Resolution：< 100ms

## 回歸測試

確保其他功能沒有被破壞：

```bash
# 運行所有測試
cd kobayakawa-web
cargo test

# 運行特定測試
cargo test test_reveal_phase_transitions
cargo test rules::tests
```

## 測試檢查清單

```
場景 A：所有 Fight
- [ ] 自動進入 Reveal
- [ ] 所有手牌顯示
- [ ] 「繼續」按鈕出現
- [ ] 正確結算

場景 B：混合 Fight/Pass
- [ ] Fight 手牌顯示
- [ ] Pass 手牌隱藏
- [ ] 只有 Fight 參與計算
- [ ] 正確結算

場景 C：所有 Pass
- [ ] 所有手牌隱藏
- [ ] 顯示無人參戰
- [ ] 獎池累積

場景 D：AI 玩家
- [ ] AI 正確下注
- [ ] 手牌顯示正確
- [ ] 人類控制繼續

回歸測試
- [ ] 單元測試通過
- [ ] 其他階段正常
- [ ] WebSocket 穩定
```

## 報告問題

如果發現問題，請提供：

1. **場景描述**：哪個測試場景
2. **實際行為**：看到什麼
3. **預期行為**：應該看到什麼
4. **後端日誌**：複製相關的 `[DEBUG]` 輸出
5. **前端日誌**：複製 Console 輸出
6. **截圖**：遊戲畫面
7. **遊戲狀態**：從 Network 標籤複製 WebSocket 消息

---

**測試完成日期**：___________  
**測試人員**：___________  
**結果**：[ ] 通過 [ ] 失敗 [ ] 部分通過
