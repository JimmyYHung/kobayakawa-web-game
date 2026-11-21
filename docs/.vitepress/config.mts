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
