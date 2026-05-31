# 更新日志

---

## v0.2.0 — 性能优化与架构升级 `2026-06-01`

### JVM 调优引擎重写

- G1GC 社区基准精调：新增 15 个参数（`MaxGCPauseMillis=37`、`InitiatingHeapOccupancyPercent=10`、`GCTimeRatio=99` 等）
- 新增 Shenandoah GC 支持（大整合包 8GB+ 自动切换）
- ZGC 升级：Java 21+ 分代模式 + 动态 GC 线程
- `-Xms = -Xmx` 消除运行时堆扩展停顿
- `-XX:+AlwaysPreTouch` 预分配全部堆内存
- `-XX:+UseNUMA` 多芯片 CPU 感知（8 核+）
- 进程优先级 `HIGH` → `ABOVE_NORMAL`（修复世界加载时音频爆音）
- `options.txt` 预设注入：解锁 FPS 上限 `maxFps:260`、关闭 VSync、按预设配置渲染距离/粒子/图形模式

### UI/UX 重构

- Tailwind CSS v4 `@theme` 语义色系统 (`bg-surface` / `text-heading` / `border-edge`)
- 8 个可复用 UI 组件：`Spinner` `Badge` `EmptyState` `AppButton` `AppCard` `AppInput` `TabBar` `Pagination`
- Shaders.vue + Resourcepacks.vue → `ContentBrowser.vue` 通用组件（消除 204 行重复，各自从 250+ 行缩减到 16 行 wrapper）
- Mods.vue 拆分为 `ModDetailPanel.vue` + `InstalledModsList.vue` 子组件
- DefaultLayout 修复：footer 遮挡、横幅过渡动画、搜索栏响应式

### 智能推荐系统 (NEW)

- 安装光影/资源包/模组后自动推荐配套优化模组
- 5 类触发规则：shader / low_gpu / low_ram / general / resourcepack
- 基于系统硬件检测（GPU 档位 + RAM + CPU 核心数）的规则引擎
- Modrinth API 依赖查询 + 批量元数据获取
- 推荐横幅：一键安装 + localStorage 去重

### 代码质量

- TypeScript 支持：`tsconfig.json` + `types.ts`（30+ Tauri 命令类型接口）
- 共享工具函数 `utils/format.ts`（6 个函数，5 个文件去重）
- 死代码清理：`useHomeStore` + `useGamesStore`
- 新增 composables：`useContentBrowser.js`

### 安全加固

- `DOWNLOAD_CANCELLED`：全局 `AtomicBool` → per-ID `HashMap`（取消一个下载不影响其他）
- 路径穿越防护：`utils.rs validate_path()` + 6 个命令接入
- 全部 7 处 `unwrap()` 替换为安全 fallback

### 可访问性

- 全局 `focus-visible` 键盘焦点指示
- `prefers-reduced-motion` 适配
- 导航 `aria-label` / `aria-current` + 模态框 Escape 关闭

### 官网 (NEW)

- Vitepress 文档站点，GitHub Pages 部署
- 首页、快速开始、功能概览、JVM 调优指南

### 打包

- 产物：`ViewNMGame_0.2.0_x64-setup.exe` / `ViewNMGame_0.2.0_x64_en-US.msi`

---

## v0.1.0 — 先锋测试 A 测 `2026-05-28`

### 核心功能

- 🎮 从 Mojang 官方 API + BMCLAPI 镜像获取版本清单，并发下载
- 🧩 Fabric / Forge / Quilt 加载器一键安装，自动继承链解析
- 📦 Modrinth 模组在线搜索（分类、加载器、版本多重筛选）
- 🌟 光影 / 资源包搜索与安装
- 📚 整合包导入（ZIP / CurseForge）
- 🎨 皮肤上传、重命名、应用、删除管理
- ☕ JDK 自动检测 + 内置下载
- ⚙️ 基础 JVM 参数生成
- 📝 日志系统
- 🌐 网络检测
- 🎨 6 套主题色 + 自定义
- 💥 崩溃恢复对话框

### 技术栈

- Tauri 2 + Vue 3 + Vite + Tailwind CSS 4 + Pinia
