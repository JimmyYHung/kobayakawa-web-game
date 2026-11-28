import { defineConfig } from 'vitepress'
import { withMermaid } from 'vitepress-plugin-mermaid'

const zhTWLabels = {
  outline: { level: [2, 3] as [number, number], label: '本頁目錄' },
  docFooter: { prev: '上一頁', next: '下一頁' },
  lastUpdated: { text: '最後更新' },
  darkModeSwitchLabel: '外觀',
  lightModeSwitchTitle: '切換至亮色模式',
  darkModeSwitchTitle: '切換至暗黑模式',
  sidebarMenuLabel: '選單',
  returnToTopLabel: '回到頂端',
  search: {
    provider: 'local' as const,
    options: {
      translations: {
        button: { buttonText: '搜尋文件', buttonAriaLabel: '搜尋文件' },
        modal: {
          noResultsText: '找不到相關結果',
          resetButtonTitle: '清除查詢',
          footer: { selectText: '選擇', navigateText: '切換', closeText: '關閉' },
        },
      },
    },
  },
}

export default withMermaid(
  defineConfig({
    lang: 'zh-TW',
    title: 'Kobayakawa Web 技術文件站',
    description:
      'Kobayakawa 紙牌遊戲 Web 版（Rust + Axum）的技術文件，含架構、API、部署與開發說明。',
    cleanUrls: true,
    lastUpdated: true,

    // 部署到子路徑（例如 GitHub Pages 的 /<repo>/）時才需要
    // base: '/kobayakawa-web-game/',

    // README.md 同時作為站點首頁：GitHub 上瀏覽 docs/ 時也能直接看到
    rewrites: { 'README.md': 'index.md' },

    themeConfig: {
      nav: [
        { text: '總覽', link: '/' },
        { text: '架構', link: '/architecture' },
        { text: 'API', link: '/api' },
        { text: '部署', link: '/deployment' },
        { text: '開發', link: '/development' },
        { text: '測試', link: '/testing' },
      ],

      sidebar: [
        { text: '開始', items: [{ text: '總覽', link: '/' }] },
        {
          text: '設計',
          collapsed: false,
          items: [
            { text: '架構設計', link: '/architecture' },
            { text: 'API / 元件', link: '/api' },
          ],
        },
        {
          text: '維運',
          collapsed: false,
          items: [{ text: '部署指南', link: '/deployment' }],
        },
        {
          text: '貢獻',
          collapsed: false,
          items: [{ text: '開發指南', link: '/development' }],
        },
        {
          text: '測試',
          collapsed: false,
          items: [{ text: '測試執行摘要', link: '/testing' }],
        },
        {
          text: '開發日誌',
          collapsed: true,
          items: [
            { text: '日誌索引', link: '/logs/README' },
            {
              text: 'Bug 修復',
              collapsed: true,
              items: [
                { text: 'AI 行動無限循環', link: '/logs/bugfix/BUGFIX_AI_LOOP' },
                { text: '繼續後 AI 未調度', link: '/logs/bugfix/BUGFIX_AI_NOT_SCHEDULED_AFTER_CONTINUE' },
                { text: '再玩一場房間不存在', link: '/logs/bugfix/BUGFIX_PLAY_AGAIN_ROOM_NOT_FOUND' },
                { text: 'coins=0 AI 無限循環', link: '/logs/bugfix/BUGFIX_ZERO_COINS_AI_LOOP' },
                { text: 'AI 按鈕 UI 修復', link: '/logs/bugfix/CHANGELOG_AI_BUTTON_FIX' },
                { text: '即時更新修復', link: '/logs/bugfix/CHANGELOG_REALTIME_UPDATES' },
                { text: '修復前後對比', link: '/logs/bugfix/BEFORE_AFTER_COMPARISON' },
                { text: '最終修復總結', link: '/logs/bugfix/FINAL_FIX_SUMMARY' },
                { text: '揭露階段手牌顯示', link: '/logs/bugfix/reveal-phase-hand-display-fix' },
                { text: '揭露階段暫停機制', link: '/logs/bugfix/reveal-phase-pause-mechanism' },
              ],
            },
            {
              text: 'Debug 設定',
              collapsed: true,
              items: [
                { text: 'Debug 設定總覽', link: '/logs/debug-config/DEBUG_CONFIG' },
                { text: '實作摘要', link: '/logs/debug-config/CHANGELOG_DEBUG_CONFIG' },
                { text: '實作檢查清單', link: '/logs/debug-config/DEBUG_CONFIG_CHECKLIST' },
                { text: '問題修正總結', link: '/logs/debug-config/DEBUG_FIX_SUMMARY' },
                { text: '快速參考', link: '/logs/debug-config/DEBUG_QUICK_REFERENCE' },
                { text: '整合範例', link: '/logs/debug-config/INTEGRATION_EXAMPLE' },
              ],
            },
            {
              text: '關閉 Debug 訊息',
              collapsed: true,
              items: [
                { text: '關閉完整方案', link: '/logs/debug-disable/COMPLETE_DEBUG_SOLUTION' },
                { text: '關閉指南', link: '/logs/debug-disable/DISABLE_DEBUG_GUIDE' },
                { text: '後端 eprintln 關閉', link: '/logs/debug-disable/BACKEND_EPRINTLN_FIX' },
                { text: '前端 debug 關閉', link: '/logs/debug-disable/FRONTEND_DEBUG_FIX' },
                { text: '最終完成報告', link: '/logs/debug-disable/FINAL_DEBUG_COMPLETE' },
                { text: '確認報告', link: '/logs/debug-disable/REAL_FIX_CONFIRMED' },
              ],
            },
            {
              text: '測試指南',
              collapsed: true,
              items: [
                { text: '即時更新測試', link: '/logs/testing-guides/TEST_REALTIME_UPDATES' },
                { text: 'Reveal 階段測試', link: '/logs/testing-guides/TEST_REVEAL_PHASE' },
                { text: 'AI 按鈕視覺測試', link: '/logs/testing-guides/VISUAL_TEST_GUIDE' },
              ],
            },
          ],
        },
      ],

      outline: { level: [2, 3] },
      search: { provider: 'local' },

      ...zhTWLabels,
    },

    mermaid: {},
    mermaidPlugin: { class: 'mermaid' },

    vite: {
      optimizeDeps: { include: ['mermaid'] },
    },
  }),
)
