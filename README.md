# ViewNMGame

<div align="center">
  <img src="docs/ViewNMGameBanner.png" alt="ViewNMGame Banner" />
</div>

<br>

<div align="center">

[![Version](https://img.shields.io/badge/version-0.2.0-blue)](https://github.com/Batten-of/ViewNMGame/releases/tag/v0.2.0)
[![Platform](https://img.shields.io/badge/platform-Windows-blue)](https://github.com/Batten-of/ViewNMGame/releases)
[![License](https://img.shields.io/badge/license-Proprietary-red)]()

</div>

<br>

<div align="center">
  <a href="https://github.com/Batten-of/ViewNMGame/releases/download/v0.2.0/viewgame_0.2.0_x64-setup.exe">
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
| 前端 | Vue 3 + Vite 6 + Pinia + Vue Router + TypeScript |
| 样式 | Tailwind CSS 4 + Heroicons |
| HTTP | reqwest（Rust） / axios（前端） |
| 构建工具链 | Rust 2021 edition / Node.js |
| 系统检测 | sysinfo 0.33（GPU/RAM 检测） |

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

### 智能推荐系统
- 安装光影/资源包/模组后，根据系统配置（GPU/RAM/CPU）和已安装内容自动推荐配套模组
- 基于 Modrinth 依赖 API + 规则引擎，自动关联 Sodium、Iris、Lithium 等必备优化模组
- 推荐横幅支持一键安装，关闭后同 ID 不再弹出（localStorage 持久化）

### 整合包安装
- 支持 ZIP 格式（自动解析 manifest，批量下载模组）
- 支持 CurseForge 整合包（社区 API 解析）

### 皮肤管理
- 皮肤上传、重命名、应用、删除、重置为默认
- 自动同步到游戏目录

### JDK 管理
- 自动检测系统已安装的 Java（递归扫描 14 个常见目录 + PATH）
- 内置 Microsoft JDK 17/21 和 Adoptium JDK 8 下载
- 根据游戏版本自动匹配合适的 JDK 版本

### JVM 性能调优引擎（v0.2.0 重写）
- **四种启动预设**：低配优化 / 高画质 / PvP 竞技 / 大型整合包
- **自适应 GC 选择**：按 Java 版本和堆大小自动切换 G1GC / ZGC / Shenandoah
- **社区基准参数**：基于 brucethemoose/Minecraft-Performance-Flags-Benchmarks 和 Aikar's Flags 的 G1GC 精调
- **FPS 解锁**：首次启动自动写入 `options.txt`（maxFps:260，关闭 VSync），彻底解决 Minecraft 默认 120 FPS 锁帧
- **世界加载优化**：进程优先级 ABOVE_NORMAL（避免抢占音频驱动），Xms = Xmx（消除堆扩展停顿）
- **GC 暂停 < 37ms**：低于人耳可感知的音频断裂阈值，加载世界时无爆音无卡顿
- **动态配置注入**：按预设自动配置渲染距离、粒子效果、图形模式、云层等

### 日志系统
- 应用运行日志按日期存储
- 游戏进程日志实时捕捉到版本目录 `game.log`
- 日志查看与清理

### 网络检测
- 每 30 秒自动检测网络状态
- 延迟异常或断连时顶部横幅警告

### 主题系统
- 6 套预设主题色（蓝/绿/紫/玫/琥珀/青）
- 支持自定义色值，即时预览
- 全局 CSS 变量驱动的语义色系统（bg-surface / text-heading / border-edge 等）

### 可访问性
- 键盘焦点指示（focus-visible 覆盖 outline-none）
- 导航栏 ARIA 标注（aria-label / aria-current）
- 模态框 Escape 关闭
- prefers-reduced-motion 适配

## 项目结构

```
viewgame/
├── src/                        # Vue 3 前端
│   ├── main.js                  # 入口
│   ├── App.vue                  # 根组件
│   ├── style.css                # 全局样式 + Tailwind @theme
│   ├── env.d.ts                 # Vue SFC 类型声明
│   ├── types.ts                 # Tauri 命令返回类型
│   ├── router/index.js          # 路由配置
│   ├── layouts/DefaultLayout.vue # 主布局（导航 + 网络横幅 + Toast + 模组崩溃恢复）
│   ├── stores/                  # Pinia 状态管理
│   │   ├── index.js             # 全局状态（网络/下载队列/Toast）
│   │   └── theme.js             # 主题配置
│   ├── composables/
│   │   └── useContentBrowser.js # 光影/资源包共享逻辑
│   ├── utils/
│   │   └── format.ts            # 共享工具函数（版本解析/格式化）
│   ├── components/
│   │   ├── RecommendBanner.vue   # 智能推荐横幅
│   │   ├── ContentBrowser.vue    # 通用在线浏览+本地管理
│   │   ├── ModDetailPanel.vue    # 模组详情面板
│   │   ├── InstalledModsList.vue # 已安装模组列表
│   │   └── ui/                  # 基础 UI 组件库
│   │       ├── Spinner.vue
│   │       ├── Badge.vue
│   │       ├── EmptyState.vue
│   │       ├── AppButton.vue
│   │       ├── AppCard.vue
│   │       ├── AppInput.vue
│   │       ├── TabBar.vue
│   │       └── Pagination.vue
│   └── views/                   # 页面组件
│       ├── Home.vue             # 首页仪表盘
│       ├── Games.vue            # 游戏版本管理
│       ├── Mods.vue             # 模组搜索与安装
│       ├── Downloads.vue        # 下载管理
│       ├── Shaders.vue          # 光影管理（ContentBrowser wrapper）
│       ├── Resourcepacks.vue    # 资源包管理（ContentBrowser wrapper）
│       ├── Packs.vue            # 整合包安装
│       ├── Skins.vue            # 皮肤设置
│       ├── Logs.vue             # 日志查看
│       └── Settings.vue         # 系统设置
├── src-tauri/                   # Tauri (Rust) 后端
│   ├── Cargo.toml
│   ├── tauri.conf.json          # 应用配置
│   └── src/
│       ├── main.rs              # Rust 入口
│       ├── lib.rs               # 命令注册
│       ├── games.rs             # 版本下载与修复 + 独立下载取消
│       ├── launcher.rs          # 游戏启动（JVM 参数注入）
│       ├── mods.rs              # Modrinth API 集成 + 路径校验
│       ├── downloads.rs         # 下载项管理
│       ├── packs.rs             # 整合包安装
│       ├── skins.rs             # 皮肤管理
│       ├── logs.rs              # 日志系统
│       ├── settings.rs          # 配置管理 + 系统硬件检测
│       ├── network.rs           # 网络检测
│       ├── jdk.rs               # JDK 管理（递归扫描 + PATH 检测）
│       ├── loaders.rs           # 加载器安装（Fabric/Forge/Quilt）
│       ├── optimize.rs          # JVM 调优引擎 + options.txt 生成
│       ├── recommend.rs         # 智能推荐引擎（规则 + Modrinth API）
│       └── utils.rs             # 路径校验防护
├── index.html
├── package.json
├── tsconfig.json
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
pnpm tauri dev
```

### 构建生产版本

```bash
pnpm tauri build
```

构建产物位于 `src-tauri/target/release/` 目录。

### 推荐 IDE

- [VS Code](https://code.visualstudio.com/)
- [Vue - Official](https://marketplace.visualstudio.com/items?itemName=Vue.volar)
- [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode)
- [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

## 更新日志

### v0.2.0 — 性能优化与架构升级

**JVM 调优引擎重写**
- G1GC 社区基准精调（15 个参数）：MaxGCPauseMillis=37, InitiatingHeapOccupancyPercent=10, GCTimeRatio=99 等
- 新增 Shenandoah GC 支持（大整合包 8GB+ 自动切换）
- ZGC 升级：Java 21+ 分代模式 + 动态 GC 线程
- 堆优化：-Xms = -Xmx（消除运行时堆扩展停顿）、AlwaysPreTouch、NUMA 感知
- 进程优先级从 HIGH 降至 ABOVE_NORMAL（修复世界加载时音频爆音）
- options.txt 预设注入：解锁 FPS 上限（maxFps:260）、关闭 VSync、按预设配置画质

**UI/UX 重构**
- Tailwind CSS v4 @theme 语义色系统（bg-surface / text-heading / border-edge 等）
- 8 个可复用 UI 组件（Spinner / Badge / EmptyState / AppButton / AppCard / AppInput / TabBar / Pagination）
- Shaders.vue + Resourcepacks.vue 合并为 ContentBrowser 通用组件（消除 204 行重复）
- Mods.vue 拆分为 ModDetailPanel + InstalledModsList 子组件
- DefaultLayout 布局修复（footer 遮挡、横幅过渡动画、搜索栏响应式）

**智能推荐系统**
- 安装光影/资源包/模组后自动推荐配套优化模组
- 基于系统硬件检测（GPU 档位 + RAM 大小 + CPU 核心）的规则引擎
- RecommendBanner 组件：一键安装 + localStorage 去重

**代码质量**
- TypeScript 支持（tsconfig + 30+ Tauri 命令类型接口）
- 共享工具函数提取到 utils/format.ts（6 个函数，5 个文件去重）
- 死代码清理（useHomeStore / useGamesStore）

**安全加固**
- DOWNLOAD_CANCELLED 从全局 AtomicBool 改为 per-ID 独立取消
- 路径穿越防护（utils.rs validate_path）
- 全部 unwrap() 替换为安全 fallback

### v0.1.0 — 先锋测试 A 测

- Tauri 2 + Vue 3 架构
- 版本下载与管理
- Fabric / Forge / Quilt 加载器安装
- Modrinth 模组搜索与安装
- 光影 / 资源包管理
- 整合包导入
- 皮肤管理
- JDK 管理与自动匹配
- 基础 JVM 参数生成
- 主题系统
- 日志系统

## 许可证

本项目由 ViewNM Studio 开发维护。
