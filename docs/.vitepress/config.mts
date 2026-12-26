import { defineConfig } from 'vitepress'

const repository = 'https://github.com/munanshang/desk-menu'
// 官网部署在自定义域名根路径 https://deskmenu.qishuai.top/
// 如改用 https://<user>.github.io/desk-menu/，可在构建前设置 DOCS_BASE=/desk-menu/
const base = (process.env.DOCS_BASE || '/').replace(/\/?$/, '/')
const publicAsset = (name: string) => `${base}${name}`

export default defineConfig({
  base,
  lang: 'zh-CN',
  title: 'Desk Menu',
  description:
    'Desk Menu 是一款面向家庭日常使用的 Windows 桌面应用启动中心。暖色界面、自动整理、应用宝 APK 支持、系统托盘和默认开机自启。',
  cleanUrls: true,
  lastUpdated: true,
  appearance: false,
  head: [
    ['link', { rel: 'icon', type: 'image/png', href: publicAsset('logo.png') }],
    ['meta', { name: 'theme-color', content: '#f8f2e9' }],
    ['meta', { name: 'author', content: 'munanshang' }],
    ['meta', { property: 'og:type', content: 'website' }],
    ['meta', { property: 'og:title', content: 'Desk Menu — 温暖的 Windows 桌面启动中心' }],
    [
      'meta',
      {
        property: 'og:description',
        content: '把常用应用放在最顺手的位置。暖色、整洁、懂日常的桌面启动器。'
      }
    ],
    ['meta', { property: 'og:image', content: publicAsset('logo.png') }]
  ],
  themeConfig: {
    logo: '/logo.png',
    siteTitle: 'Desk Menu',
    nav: [
      { text: '功能', link: '/#features' },
      { text: '使用指南', link: '/guide/getting-started', activeMatch: '^/guide/' },
      { text: '下载', link: '/download' },
      { text: 'GitHub', link: repository }
    ],
    sidebar: {
      '/guide/': [
        {
          text: '开始使用',
          items: [
            { text: '快速开始', link: '/guide/getting-started' },
            { text: '功能一览', link: '/guide/features' },
            { text: '常见问题', link: '/guide/faq' }
          ]
        }
      ]
    },
    socialLinks: [{ icon: 'github', link: repository }],
    outline: { level: [2, 3], label: '本页目录' },
    docFooter: { prev: '上一篇', next: '下一篇' },
    lastUpdated: {
      text: '最后更新',
      formatOptions: { dateStyle: 'medium', timeStyle: 'short' }
    },
    search: {
      provider: 'local',
      options: {
        translations: {
          button: { buttonText: '搜索文档', buttonAriaLabel: '搜索文档' },
          modal: {
            noResultsText: '没有找到相关内容',
            resetButtonTitle: '清除搜索',
            footer: { selectText: '选择', navigateText: '切换', closeText: '关闭' }
          }
        }
      }
    },
    notFound: {
      title: '页面走丢了',
      quote: '这个页面可能已经搬家，回到首页继续看看吧。',
      linkText: '返回首页'
    }
  },
  vite: {
    build: {
      target: 'es2020'
    }
  }
})
