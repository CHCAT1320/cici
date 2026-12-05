import { defineConfig } from 'vitepress'

export default defineConfig({
  lang: 'zh-CN',
  title: 'cici',
  description: '简单、强力、跨平台的 Rust 2D 游戏库，基于 wgpu 与 sasa。',
  lastUpdated: true,
  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: '/logo.svg' }]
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
          text: '核心功能',
          items: [
            { text: '渲染与绘制', link: '/guide/rendering' },
            { text: '纹理与图像', link: '/guide/textures' },
            { text: 'Material', link: '/guide/material' },
            { text: '文本', link: '/guide/text' },
            { text: '输入', link: '/guide/input' },
            { text: '相机', link: '/guide/camera' },
            { text: '3D', link: '/guide/3d' },
            { text: '音频', link: '/guide/audio' },
            { text: '即时 UI', link: '/guide/ui' }
          ]
        },
        {
          text: '平台',
          items: [
            { text: 'WebGPU / WASM', link: '/guide/web' },
            { text: '跨平台与后端', link: '/guide/platforms' },
            { text: '系统与进阶', link: '/guide/advanced' },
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
      message: '基于 wgpu 与 sasa 构建',
      copyright: 'MIT OR Apache-2.0'
    }
  }
})
