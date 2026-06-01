# 更新日志

---

## v0.2.0.1 — V-Link 联机 + 崩溃分析 + 企业日志 `2026-06-01`

### V-Link 联机 (NEW)
- 随机昵称系统（6 位字母数字，首次生成后不可更改）
- 创建/加入联机房间（支持短码 + 昵称反向搜索 + 密码保护）
- WebSocket 中继隧道（Cloudflare Worker Durable Objects → 降级为 Worker 内置 WS）
- TCP 双向桥（MC 局域网端口 ↔ Worker 中继 ↔ 本地端口映射）
- 房间卡片 UI（三态：等待加入/已连接/联机中）
- 跨会话恢复（退出 App 重开自动恢复上次房间）
- 独立于其他模块，不干扰单机功能

### 崩溃自动分析
- 支持 8 种 Fabric/Forge 错误模式自动识别
- 解析 `game.log` 中的 Incompatible mods、missing dependency、outdated loader、mix-in 错误等
- 崩溃弹窗展示具体冲突原因和建议解决方案
- `game-exited` 事件携带 `version_id` 精确定位日志文件

### 企业级日志系统
- 基于 tracing 生态重构（tracing-subscriber + tracing-appender）
- JSON 结构化日志 + 终端彩色输出（开发环境自动启用）
- 每日轮转文件 `viewnm.{date}.log`
- 平台日志六维表单展示（时间戳/级别/模块/调用链/事件描述/上下文）
- 开发/生产模式切换 + 级别筛选 + 搜索
- 所有 toast 弹框自动记录到日志
- 全局 Vue / Promise 错误捕获

### 体验优化
- ContentBrowser 下载进度条（安装中显示进度百分比 + MB）
- ContentBrowser 已安装标记（已装灰色 "✓"）
- 推荐横幅改为跳转 App 内模组详情页（避免版本冲突）
- 首页快速启动使用 per-version JDK 映射
- JDK 检测缓存（1 小时内不重复扫描）
- 搜索框可用（移除 readonly）
- 404 路由 → 首页
- QQ 反馈群横幅 + 复制群号

### 安全加固
- 路径穿越统一使用 canonicalize 标准化检查
- `unsafe transmute` → `as` 类型安全转换
- `parts[0]` panic → `first()` / `get()` 安全访问
- 配置保存原子化（write-tmp-then-rename）
- Worker 限流（1min/20 次）

### 修复
- NeoForge `detectLoader` + `extractGameVersion` 支持
- 版本匹配归一化（1.21.11 → 1.21）
- 旧日志格式兼容解析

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
