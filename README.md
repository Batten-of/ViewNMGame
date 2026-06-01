# ViewNMGame

<div align="center">
  <img src="https://raw.githubusercontent.com/Batten-of/ViewNMGame/master/docs-src/ViewNMGameBanner.png" alt="ViewNMGame Banner" width="800" />
</div>

<br>

<div align="center">

[![Version](https://img.shields.io/badge/version-0.2.0.1-blue)](https://github.com/Batten-of/ViewNMGame/releases)
[![Platform](https://img.shields.io/badge/platform-Windows-blue)](https://github.com/Batten-of/ViewNMGame/releases)

</div>

<br>

<div align="center">
  <a href="https://github.com/Batten-of/ViewNMGame/releases">
    <img src="https://img.shields.io/badge/⬇%20下载%20Windows%20x64-latest-brightgreen?style=for-the-badge" alt="Download" />
  </a>
</div>

<br>

全功能 Minecraft 启动器 — Tauri 2 + Vue 3。版本管理 / 模组下载 / 光影安装 / JVM 性能调优 / 智能推荐 / 联机(V-Link) / 崩溃分析。

数据源：Mojang 官方 API + Modrinth + BMCLAPI 镜像

> 💬 遇到问题？加入官方反馈 QQ 群：**527872467**

---

## 📑 目录

- [功能速览](#-功能速览)
- [V-Link 联机](#-v-link-联机-new)
- [快速开始](#-快速开始)
- [技术栈](#-技术栈)
- [项目结构](#-项目结构)
- [开发指南](#-开发指南)
- [系统要求](#-系统要求)
- [更新日志](CHANGELOG.md)

---

## ✨ 功能速览

### 🎮 版本管理
- Mojang 官方源 + BMCLAPI 镜像，并发下载带 SHA1 校验
- Fabric / Forge / Quilt / NeoForge 加载器一键安装
- 版本修复：检测并重新下载损坏/不完整文件

### 📦 模组安装
- Modrinth 在线搜索，16 类筛选（性能优化/科技/魔法等）
- 模组详情页：版本列表（高亮最佳匹配）、关联模组推荐
- 一键安装/启用/禁用/删除，下载进度条实时显示
- 已安装标记，避免重复下载

### 🌟 光影 & 资源包
- Modrinth 搜索 + 一键安装到 shaderpacks/resourcepacks 目录
- Iris/Oculus 自动适配
- 已安装标记、下载进度条

### 🧠 智能推荐
- 安装光影/资源包/模组后自动推荐配套优化模组
- 基于系统硬件检测（GPU 档位 + RAM + CPU 核心数）的规则引擎
- 推荐卡片点击跳转 App 内模组详情页

### 🚀 V-Link 联机 (NEW)
- 无需服务器，P2P WebSocket 中继联机
- 随机昵称系统 + 房间短码/昵称搜索 + 密码保护
- TCP 双向桥隧道（MC 局域网端口 ↔ Worker 中继）
- 房间卡片三态 UI（等待/已连接/联机中）
- 跨会话自动恢复

### ⚡ JVM 性能调优
- 4 种启动预设（低配/高画质/PvP/大型整合包）
- 自适应 G1GC / ZGC / Shenandoah GC 选择
- 社区基准精调参数：GCTimeRatio=99, MaxGCPauseMillis=37
- options.txt 预设注入：解锁 FPS 260、关闭 VSync
- 进程优先级 ABOVE_NORMAL（避免音频爆音）

### 🔧 崩溃自动分析
- 8 种 Fabric/Forge 错误模式自动识别
- 崩溃弹窗展示具体原因 + 解决建议
- 支持 Incompatible mods / missing dependency / Mixin 错误等

### ☕ JDK 管理
- 自动检测系统 Java（14 个目录 + PATH 递归扫描）
- 内置 Microsoft JDK 17/21 和 Adoptium JDK 8 下载
- Per-version JDK 映射，首页快速启动自动匹配

### 📝 企业级日志
- 基于 tracing 生态，JSON 结构 + 终端彩色
- 六维表单展示：时间戳/级别/模块/调用链/事件描述/上下文
- 开发/生产模式切换，级别筛选，搜索

### 其他
- 整合包导入（CurseForge / Modrinth）
- 皮肤管理（上传/重命名/应用/删除）
- 6 套主题色 + 自定义
- 崩溃恢复弹窗 + 重新启动
- QQ 反馈群横幅

---

## 🚀 快速开始

| 步骤 | 操作 |
|------|------|
| 1. 下载 | [下载安装包](https://github.com/Batten-of/ViewNMGame/releases)，运行 `ViewNMGame_x.x.x_x64-setup.exe` |
| 2. 安装 | 选择安装目录，桌面快捷方式自动创建 |
| 3. 下载版本 | 进入「游戏管理」→ 选择版本 → 下载（支持镜像加速） |
| 4. 安装加载器 | Fabric / Forge / Quilt 一键安装 |
| 5. 装优化模组 | 进入「模组安装」→ 搜索 Sodium/Lithium → 一键安装 |
| 6. 启动游戏 | 「下载管理」→ 选择版本 → 选择预设和 JDK → 启动 |

> 📖 详细文档：[官网](https://batten-of.github.io/ViewNMGame/)

---

## 🔧 技术栈

| 层级 | 技术 |
|---|---|
| 桌面框架 | **Tauri 2** (Rust) |
| 前端 | **Vue 3** + Vite 6 + Pinia + Vue Router + TypeScript |
| 样式 | **Tailwind CSS 4** + Heroicons |
| 系统检测 | sysinfo 0.33 (GPU/RAM/CPU) |
| 联机中继 | Cloudflare Workers + WebSocket + KV |
| 日志 | tracing + tracing-subscriber + tracing-appender |
| 构建 | Rust 2021 / Node.js 18+ |

---

## 📁 项目结构

```
viewgame/
├── src/                        # Vue 3 前端
│   ├── views/                   # 10+ 页面组件
│   │   ├── VLink.vue            #   V-Link 联机
│   │   ├── Mods.vue             #   模组搜索/安装
│   │   ├── Downloads.vue        #   下载管理
│   │   └── ...
│   ├── components/              # 复用组件
│   │   ├── ui/                  #   8 个基础 UI 组件
│   │   ├── ContentBrowser.vue   #   光影/资源包通用浏览器
│   │   ├── ModDetailPanel.vue   #   模组详情
│   │   ├── RecommendBanner.vue  #   智能推荐横幅
│   │   └── Pagination.vue       #   分页
│   ├── composables/
│   ├── stores/                  # Pinia 状态管理
│   ├── utils/format.ts          # 共享工具函数
│   └── types.ts                 # Tauri 命令类型接口
├── src-tauri/                   # Tauri (Rust) 后端
│   └── src/
│       ├── crash_analyzer.rs    #   崩溃自动分析
│       ├── logging.rs           #   企业级日志系统
│       ├── multiplayer.rs       #   联机房间管理
│       ├── mp_relay.rs          #   WebSocket 中继隧道
│       ├── mp_profile.rs        #   联机 Profile + 模组同步
│       ├── vlink.rs             #   V-Link 昵称 + 会话
│       ├── optimize.rs          #   JVM 调优引擎
│       ├── recommend.rs         #   智能推荐引擎
│       └── utils.rs             #   路径安全
├── cf-workers/                  # Cloudflare Worker
├── docs-src/                    # 官网源码 (Vitepress)
└── docs/                        # 官网构建输出 (GitHub Pages)
```

---

## 🛠 开发指南

```bash
# 环境要求：Node.js 18+ / Rust 1.70+ / Windows 10+

npm install               # 安装依赖
pnpm tauri dev            # 启动开发服务器
pnpm tauri build          # 构建生产版本
npm run docs:dev          # 启动官网开发服务器
```

---

## 💻 系统要求

| 项目 | 最低 | 推荐 |
|------|------|------|
| 系统 | Windows 10 x64 | Windows 11 x64 |
| 内存 | 4 GB | 8 GB+ |
| Java | JDK 8+ | JDK 21 |
| 磁盘 | 500 MB | 2 GB+ |

---

> ViewNM Studio © 2026
