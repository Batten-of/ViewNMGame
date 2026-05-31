# ViewNMGame

<div align="center">
  <img src="https://raw.githubusercontent.com/Batten-of/ViewNMGame/master/docs-src/ViewNMGameBanner.png" alt="ViewNMGame Banner" width="800" />
</div>

<br>

<div align="center">

[![Version](https://img.shields.io/badge/version-0.2.0-blue)](https://github.com/Batten-of/ViewNMGame/releases/tag/v0.2.0)
[![Platform](https://img.shields.io/badge/platform-Windows-blue)](https://github.com/Batten-of/ViewNMGame/releases)

</div>

<br>

<div align="center">
  <a href="https://github.com/Batten-of/ViewNMGame/releases/download/v0.2.0/ViewNMGame_0.2.0_x64-setup.exe">
    <img src="https://img.shields.io/badge/⬇%20下载%20Windows%20x64-v0.2.0-brightgreen?style=for-the-badge" alt="Download v0.2.0" />
  </a>
</div>

<br>

全功能 Minecraft 启动器 — Tauri 2 + Vue 3。版本管理 / 模组下载 / 光影安装 / JVM 性能调优 / 智能推荐 / 皮肤管理。

> 数据源：Mojang 官方 API + Modrinth + BMCLAPI 镜像

---

## 📑 目录

- [功能速览](#-功能速览)
- [快速开始](#-快速开始)
- [技术栈](#-技术栈)
- [项目结构](#-项目结构)
- [开发指南](#-开发指南)
- [更新日志](CHANGELOG.md)

---

## ✨ 功能速览

- ✅ **版本管理** — Mojang 官方源 + BMCLAPI 镜像，并发下载带 SHA1 校验
- ✅ **模组安装** — Modrinth 在线搜索，16 类筛选，一键安装/启用/禁用/删除
- ✅ **光影 & 资源包** — Iris/Oculus 支持，自动安装到对应目录
- ✅ **智能推荐** — 装光影/模组后自动推荐配套优化模组（基于硬件检测）
- ✅ **JVM 调优引擎** — 4 种预设 + G1GC/ZGC/Shenandoah 自适应 + FPS 解锁 260
- ✅ **JDK 管理** — 自动检测系统 Java + 内置 JDK 下载
- ✅ **加载器安装** — Fabric / Forge / Quilt 一键安装
- ✅ **整合包** — CurseForge / Modrinth 格式支持
- ✅ **皮肤管理** — 上传/重命名/应用/删除
- ✅ **崩溃恢复** — 非零退出码自动弹出诊断对话框
- ✅ **主题系统** — 6 套预设 + 自定义色值

## 🚀 快速开始

| 步骤 | 操作 |
|------|------|
| 1. 下载 | 点击上方下载按钮，运行 `ViewNMGame_0.2.0_x64-setup.exe` |
| 2. 安装 | 选择安装目录，自动完成 |
| 3. 下载版本 | 进入「游戏管理」→ 选择版本 → 下载 |
| 4. 安装加载器 | Fabric / Forge / Quilt 一键安装 |
| 5. 装优化模组 | Sodium + Lithium + Iris，FPS 提升 2-5 倍 |
| 6. 启动游戏 | 选择预设和 JDK → 启动 |

> 详细文档 → [官网](https://batten-of.github.io/ViewNMGame/)

## 🔧 技术栈

| 层级 | 技术 |
|---|---|
| 桌面框架 | **Tauri 2** (Rust) |
| 前端 | **Vue 3** + Vite 6 + Pinia + Vue Router + TypeScript |
| 样式 | **Tailwind CSS 4** + Heroicons |
| 系统检测 | sysinfo 0.33 (GPU/RAM/CPU) |
| 构建 | Rust 2021 / Node.js 18+ |

## 📁 项目结构

```
viewgame/
├── src/                        # Vue 3 前端
│   ├── layouts/DefaultLayout    # 主布局（侧栏 + 导航 + Toast）
│   ├── views/                   # 10 个页面组件
│   ├── components/              # 复用组件
│   │   ├── ui/                  #   8 个基础 UI 组件
│   │   ├── ContentBrowser.vue   #   光影/资源包通用浏览器
│   │   ├── ModDetailPanel.vue   #   模组详情
│   │   └── RecommendBanner.vue  #   智能推荐横幅
│   ├── composables/             # Vue composables
│   ├── stores/                  # Pinia 状态管理
│   ├── utils/format.ts          # 共享工具函数
│   └── types.ts                 # Tauri 命令类型接口
├── src-tauri/                   # Tauri (Rust) 后端
│   └── src/
│       ├── games.rs             # 版本下载/修复/取消
│       ├── launcher.rs          # 游戏启动 + JVM 参数注入
│       ├── mods.rs              # Modrinth API + 路径校验
│       ├── optimize.rs          # JVM 调优引擎 + options.txt
│       ├── recommend.rs         # 智能推荐规则引擎
│       └── utils.rs             # 路径穿越防护
├── docs-src/                    # 官网源码 (Vitepress)
├── docs/                        # 官网构建输出 (GitHub Pages)
└── package.json
```

## 🛠 开发指南

```bash
# 环境要求：Node.js 18+ / Rust 1.70+ / Windows 10+

npm install               # 安装依赖
pnpm tauri dev            # 启动开发服务器
pnpm tauri build          # 构建生产版本
npm run docs:dev          # 启动官网开发服务器
```

---

## 系统要求

| 项目 | 最低 | 推荐 |
|------|------|------|
| 系统 | Windows 10 x64 | Windows 11 x64 |
| 内存 | 4 GB | 8 GB+ |
| Java | JDK 8+ | JDK 21 |
| 磁盘 | 500 MB | 2 GB+ |

---

> ViewNM Studio © 2026
