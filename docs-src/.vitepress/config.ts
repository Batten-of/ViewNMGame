import { defineConfig } from "vitepress";

export default defineConfig({
  lang: "zh-CN",
  title: "ViewNMGame",
  description: "全功能 Minecraft 启动器 — Tauri 2 + Vue 3，版本管理、模组安装、光影/资源包、JVM 性能调优",

  base: "/ViewNMGame/",
  outDir: "../docs",

  head: [
    ["link", { rel: "icon", href: "logo.ico" }],
    ["meta", { name: "theme-color", content: "#2563eb" }],
  ],

  vite: {
    css: {
      preprocessorOptions: {},
    },
  },

  markdown: {
    theme: { light: "github-light", dark: "github-dark" },
  },

  themeConfig: {
    logo: "logo.ico",

    nav: [
      { text: "首页", link: "/" },
      { text: "快速开始", link: "/guide/" },
      { text: "功能", link: "/features/" },
      { text: "GitHub", link: "https://github.com/Batten-of/ViewNMGame" },
    ],

    sidebar: {
      "/guide/": [
        { text: "快速开始", link: "/guide/" },
        { text: "安装与配置", link: "/guide/setup" },
        { text: "JVM 调优", link: "/guide/optimize" },
      ],
      "/features/": [
        { text: "功能概览", link: "/features/" },
        { text: "版本管理", link: "/features/versions" },
        { text: "模组安装", link: "/features/mods" },
        { text: "光影与资源包", link: "/features/shaders" },
        { text: "智能推荐", link: "/features/recommend" },
        { text: "V-Link 联机", link: "/features/vlink" },
      ],
    },

    footer: {
      message: "由 ViewNM Studio 开发维护",
      copyright: "Copyright © 2026 ViewNM Studio",
    },

    socialLinks: [
      { icon: "github", link: "https://github.com/Batten-of/ViewNMGame" },
    ],
  },
});
