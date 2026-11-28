# 開發日誌

本目錄歸納 `kobayakawa-web` 的除錯、修復與測試記錄，依主題分四類。這些是開發過程的歷史存檔，非站點核心文件；核心文件見 [總覽](../README.md)、[架構](../architecture.md)、[API](../api.md)、[部署](../deployment.md)、[開發](../development.md)、[測試](../testing.md)。

## Bug 修復（`bugfix/`）

| 記錄 | 說明 |
|---|---|
| [AI 行動無限循環](./bugfix/BUGFIX_AI_LOOP.md) | AI 玩家行動無限循環 |
| [繼續後 AI 未調度](./bugfix/BUGFIX_AI_NOT_SCHEDULED_AFTER_CONTINUE.md) | 點擊「繼續」後 AI 未被調度 |
| [再玩一場房間不存在](./bugfix/BUGFIX_PLAY_AGAIN_ROOM_NOT_FOUND.md) | 再玩一場導致房間不存在 |
| [coins=0 AI 無限循環](./bugfix/BUGFIX_ZERO_COINS_AI_LOOP.md) | AI 於 coins=0 時卡住 |
| [AI 按鈕 UI 修復](./bugfix/CHANGELOG_AI_BUTTON_FIX.md) | 多人遊戲時無法新增 AI 玩家 |
| [即時更新修復](./bugfix/CHANGELOG_REALTIME_UPDATES.md) | 房間頁面即時更新與 AI 按鈕 |
| [修復前後對比](./bugfix/BEFORE_AFTER_COMPARISON.md) | 修復前後行為對比 |
| [最終修復總結](./bugfix/FINAL_FIX_SUMMARY.md) | 揭露階段手牌顯示與暫停 |
| [揭露階段手牌顯示](./bugfix/reveal-phase-hand-display-fix.md) | 下注階段完成後揭露手牌 |
| [揭露階段暫停機制](./bugfix/reveal-phase-pause-mechanism.md) | 揭露階段暫停機制 |

## Debug 設定（`debug-config/`）

| 記錄 | 說明 |
|---|---|
| [Debug 設定總覽](./debug-config/DEBUG_CONFIG.md) | 設定說明 |
| [實作摘要](./debug-config/CHANGELOG_DEBUG_CONFIG.md) | 功能實作摘要 |
| [實作檢查清單](./debug-config/DEBUG_CONFIG_CHECKLIST.md) | 實作檢查清單 |
| [問題修正總結](./debug-config/DEBUG_FIX_SUMMARY.md) | 問題修正總結 |
| [快速參考](./debug-config/DEBUG_QUICK_REFERENCE.md) | 快速參考卡 |
| [整合範例](./debug-config/INTEGRATION_EXAMPLE.md) | 整合範例 |

## 關閉 Debug 訊息（`debug-disable/`）

| 記錄 | 說明 |
|---|---|
| [關閉完整方案](./debug-disable/COMPLETE_DEBUG_SOLUTION.md) | 完整關閉方案 |
| [關閉指南](./debug-disable/DISABLE_DEBUG_GUIDE.md) | 關閉步驟指南 |
| [後端 eprintln 關閉](./debug-disable/BACKEND_EPRINTLN_FIX.md) | 後端 eprintln 關閉 |
| [前端 debug 關閉](./debug-disable/FRONTEND_DEBUG_FIX.md) | 前端 debug 關閉 |
| [最終完成報告](./debug-disable/FINAL_DEBUG_COMPLETE.md) | 最終完成報告 |
| [確認報告](./debug-disable/REAL_FIX_CONFIRMED.md) | 真正關閉確認 |

## 測試指南（`testing-guides/`）

| 記錄 | 說明 |
|---|---|
| [即時更新測試](./testing-guides/TEST_REALTIME_UPDATES.md) | 即時更新功能測試 |
| [Reveal 階段測試](./testing-guides/TEST_REVEAL_PHASE.md) | 揭露階段測試 |
| [AI 按鈕視覺測試](./testing-guides/VISUAL_TEST_GUIDE.md) | AI 按鈕視覺測試 |