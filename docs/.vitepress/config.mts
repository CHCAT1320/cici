import { defineConfig } from 'vitepress'

const base = (process.env.DOCS_BASE || '/').replace(/\/+$/, '') + '/'

export default defineConfig({
  base,
  lang: 'zh-CN',
  title: 'cici',
  description: '简单、强力、跨平台的 Rust 2D 游戏库。',
  lastUpdated: true,
  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: `${base}logo.svg` }]
  ],
  themeConfig: {
    logo: '/logo.svg',
    siteTitle: 'cici',
    darkModeSwitchLabel: '外观',
    lightModeSwitchTitle: '切换到浅色模式',
    darkModeSwitchTitle: '切换到深色模式',
    sidebarMenuLabel: '菜单',
    returnToTopLabel: '回到顶部',
    nav: [
      { text: '指南', link: '/guide/getting-started', activeMatch: '^/guide/' },
      { text: 'API', link: '/api/graphics', activeMatch: '^/api/' },
      { text: '示例', link: '/guide/examples' }
    ],
    sidebar: {
      '/guide/': [
        {
          text: '开始',
          items: [
            { text: '快速开始', link: '/guide/getting-started' },
            { text: '示例与截图', link: '/guide/examples' }
          ]
        },
        {
          text: '基础',
          items: [
            { text: '渲染与绘制', link: '/guide/rendering' },
            { text: '纹理与图像', link: '/guide/textures' },
            { text: '文本', link: '/guide/text' },
            { text: '输入', link: '/guide/input' },
            { text: '相机', link: '/guide/camera' },
            { text: '音频', link: '/guide/audio' }
          ]
        },
        {
          text: '进阶',
          items: [
            { text: 'Material 与着色器', link: '/guide/material' },
            { text: '即时 UI', link: '/guide/ui' },
            { text: '3D', link: '/guide/3d' },
            { text: '资源管理', link: '/guide/resources' },
            { text: '异步与协程', link: '/guide/async' },
            { text: '窗口与系统', link: '/guide/window' },
            { text: '网络', link: '/guide/networking' }
          ]
        },
        {
          text: '平台',
          items: [
            { text: 'WebGPU / WASM', link: '/guide/web' },
            { text: '跨平台与后端', link: '/guide/platforms' }
          ]
        },
        {
          text: '帮助',
          items: [
            { text: '常见问题', link: '/guide/faq' }
          ]
        }
      ],
      '/api/': [
        {
          text: 'API 参考',
          items: [
            { text: 'Graphics 速查', link: '/api/graphics' },
            { text: '类型与数学', link: '/api/types' },
            { text: '着色器语言', link: '/api/shader' },
            { text: 'wgpu 互操作', link: '/api/wgpu' }
          ]
        }
      ]
    },
    search: {
      provider: 'local',
      options: {
        translations: {
          button: {
            buttonText: '搜索文档',
            buttonAriaLabel: '搜索文档'
          },
          modal: {
            noResultsText: '没有找到结果',
            resetButtonTitle: '清除',
            footer: {
              selectText: '选择',
              navigateText: '切换',
              closeText: '关闭'
            }
          }
        }
      }
    },
    outline: {
      level: [2, 3],
      label: '本页目录'
    },
    docFooter: {
      prev: '上一篇',
      next: '下一篇'
    },
    lastUpdated: {
      text: '最后更新于'
    },
    footer: {
      message: '简单、强力、跨平台的 2D 游戏库',
      copyright: 'MIT OR Apache-2.0'
    }
  }
})
