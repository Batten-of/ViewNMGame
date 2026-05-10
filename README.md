# ViewNMGame

<div align="center">
  <img src="docs/ViewNMGameBanner.png" alt="ViewNMGame Banner" />
</div>

<br>

<div align="center">

[![Version](https://img.shields.io/badge/version-0.1.0-blue)](https://github.com/Batten-of/ViewNMGame/releases/tag/v0.1.0)
[![Platform](https://img.shields.io/badge/platform-Windows-blue)](https://github.com/Batten-of/ViewNMGame/releases)
[![License](https://img.shields.io/badge/license-Proprietary-red)]()

</div>

<br>

<div align="center">
  <a href="https://github.com/Batten-of/ViewNMGame/releases/download/v0.1.0/viewgame_0.1.0_x64-setup.exe">
    <img src="https://img.shields.io/badge/⬇%20下载安装包-Windows%20x64-brightgreen?style=for-the-badge" alt="Download" />
  </a>
</div>

<br>

ViewNMGame 是一个基于 Tauri 2 + Vue 3 开发的 Minecraft 启动器，集成了版本管理、模组下载、光影/资源包安装、整合包导入、皮肤管理、JDK 自动配置与 JVM 性能调优等一站式功能。

数据源对接 Mojang 官方 API、Modrinth 及 BMCLAPI 镜像，保障下载速度和可用性。

> [!WARNING]
> 当前版本为先锋测试 A 测，仅限个人测试使用，**禁止对外传播**。

## 界面预览

<div align="center">
  <img src="docs/ViewNMICON.png" alt="ViewNMGame Icon" width="256" />
</div>

## 技术栈

| 层级 | 技术 |
|---|---|
| 桌面框架 | Tauri 2（Rust） |
| 前端 | Vue 3 + Vite 6 + Pinia + Vue Router |
| 样式 | Tailwind CSS 4 + Heroicons |
| HTTP | reqwest（Rust） / axios（前端） |
| 构建工具链 | Rust 2021 edition / Node.js |

## 主要功能

### 游戏版本管理
- 从 Mojang 官方拉取版本清单，支持 BMCLAPI 镜像分流
- 并发下载 JAR、Library、Asset（SHA1 校验），带实时进度
- 版本修复：检测并重新下载损坏/不完整的文件
- 已安装版本浏览（游戏版本 + 模组数量 + 光影数量）

### 加载器安装
- Fabric / Forge / Quilt 一键安装
- 自动解析 `inheritsFrom` 继承链，合并 JSON、libraries、assets
- 版本目录自包含，无需 symlink

### 模组管理
- Modrinth 在线搜索（分类、加载器、游戏版本多重筛选）
- 模组详情页：基本信息、版本列表（高亮最佳匹配）、关联/推荐模组
- 一键安装到当前版本，支持启用/禁用/删除
- 自动提取 loader 版本的游戏版本号，精准匹配

### 光影 / 资源包管理
- 同样对接 Modrinth，按项目类型分别搜索
- 安装到 `shaderpacks/` / `resourcepacks/` 目录
- 随目标版本切换自动更新搜索筛选

### 整合包安装
- 支持 ZIP 格式（自动解析 manifest，批量下载模组）
- 支持 CurseForge 整合包（社区 API 解析）

### 皮肤管理
- 皮肤上传、重命名、应用、删除、重置为默认
- 自动同步到游戏目录

### JDK 管理
- 自动检测系统已安装的 Java
- 内置 Microsoft JDK 17/21 和 Adoptium JDK 8 下载
- 根据游戏版本自动匹配合适的 JDK 版本

### JVM 性能调优
- 四种预设方案：低配优化 / 高画质 / PvP 竞技 / 大型整合包
- 自动检测屏幕分辨率、CPU 核心数、系统内存，生成最优 JVM 参数

### 日志系统
- 应用运行日志按日期存储
- 游戏进程日志实时捕捉
- 日志查看与清理

### 网络检测
- 每 30 秒自动检测网络状态
- 延迟异常或断连时顶部横幅警告

### 主题系统
- 6 套预设主题色（蓝/绿/紫/玫/琥珀/青）
- 支持自定义色值，即时预览

## 项目结构

```
viewgame/
├── src/                     # Vue 3 前端
│   ├── main.js              # 入口
│   ├── App.vue              # 根组件
│   ├── style.css            # 全局样式
│   ├── router/index.js      # 路由配置
│   ├── layouts/DefaultLayout.vue  # 主布局（侧栏 + 导航 + Toast）
│   ├── stores/              # Pinia 状态管理
│   │   ├── index.js         # 全局状态（网络/下载队列/Toast）
│   │   ├── games.js         # 游戏版本状态
│   │   ├── home.js          # 首页推荐
│   │   └── theme.js         # 主题配置
│   └── views/               # 页面组件
│       ├── Home.vue         # 首页仪表盘
│       ├── Games.vue        # 游戏版本管理
│       ├── Mods.vue         # 模组搜索与安装
│       ├── Downloads.vue    # 下载管理
│       ├── Shaders.vue      # 光影管理
│       ├── Resourcepacks.vue# 资源包管理
│       ├── Packs.vue        # 整合包安装
│       ├── Skins.vue        # 皮肤设置
│       ├── Logs.vue         # 日志查看
│       └── Settings.vue     # 系统设置
├── src-tauri/               # Tauri (Rust) 后端
│   ├── Cargo.toml
│   ├── tauri.conf.json      # 应用配置
│   └── src/
│       ├── main.rs          # Rust 入口
│       ├── lib.rs           # 命令注册
│       ├── games.rs         # 版本下载与修复
│       ├── launcher.rs      # 游戏启动
│       ├── mods.rs          # Modrinth API 集成
│       ├── downloads.rs     # 下载项管理
│       ├── packs.rs         # 整合包安装
│       ├── skins.rs         # 皮肤管理
│       ├── logs.rs          # 日志系统
│       ├── settings.rs      # 配置管理
│       ├── network.rs       # 网络检测
│       ├── jdk.rs           # JDK 管理
│       ├── loaders.rs       # 加载器安装
│       └── optimize.rs      # JVM 调优
├── index.html
├── package.json
└── vite.config.js
```

## 开发指南

### 环境要求

- Node.js 18+
- Rust 1.70+
- Windows 10+ / macOS 11+ / Linux

### 安装依赖

```bash
npm install
```

### 启动开发服务器

```bash
npm run tauri dev
```

### 构建生产版本

```bash
npm run tauri build
```

构建产物位于 `src-tauri/target/release/` 目录。

### 推荐 IDE

- [VS Code](https://code.visualstudio.com/)
- [Vue - Official](https://marketplace.visualstudio.com/items?itemName=Vue.volar)（Vue 3 插件）
- [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode)（Tauri 插件）
- [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)（Rust 插件）

## 许可证

本项目由 ViewNM Studio 开发维护。
