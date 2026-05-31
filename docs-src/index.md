---
layout: home

hero:
  name: ViewNMGame
  text: 全功能 Minecraft 启动器
  tagline: 基于 Tauri 2 + Vue 3，集成版本管理、模组下载、光影安装、JVM 性能调优
  image:
    src: /logo.ico
    alt: ViewNMGame
  actions:
    - theme: brand
      text: ⬇ 下载 Windows x64
      link: https://github.com/Batten-of/ViewNMGame/releases/download/v0.2.0/ViewNMGame_0.2.0_x64-setup.exe
    - theme: alt
      text: 快速开始
      link: /guide/
    - theme: alt
      text: GitHub
      link: https://github.com/Batten-of/ViewNMGame

features:
  - icon: 🚀
    title: JVM 性能调优引擎
    details: 四种启动预设（低配/高画质/PvP/整合包），自适应 G1GC/ZGC/Shenandoah GC 选择，社区基准参数精调，FPS 解锁 260+
    link: /guide/optimize
  - icon: 📦
    title: 模组与资源管理
    details: Modrinth 在线搜索，多重筛选（分类/加载器/版本），一键安装到当前版本，支持启用/禁用/删除
    link: /features/mods
  - icon: 🌟
    title: 智能推荐系统
    details: 安装光影/资源包/模组后自动推荐配套优化模组（Sodium/Iris/Lithium），基于系统硬件检测和规则引擎
    link: /features/recommend
  - icon: ☕
    title: JDK 自动管理
    details: 自动扫描系统已安装 Java（14 个目录 + PATH），内置 Microsoft JDK 17/21 和 Adoptium JDK 8 下载
  - icon: 🎨
    title: 光影与资源包
    details: 搜索即装即用，自动安装到 shaderpacks/resourcepacks 目录，支持 Iris/Oculus 光影加载器
    link: /features/shaders
  - icon: 🧩
    title: 整合包与皮肤
    details: CurseForge/Modrinth 格式整合包一键导入，皮肤上传/重命名/应用/删除管理

---

<div class="download-section">

## 立即下载

<div class="download-grid">
  <a class="download-card primary" href="https://github.com/Batten-of/ViewNMGame/releases/download/v0.2.0/ViewNMGame_0.2.0_x64-setup.exe">
    <span class="download-icon">⬇</span>
    <span class="download-title">Windows x64 安装包</span>
    <span class="download-meta">v0.2.0 · NSIS · ~15MB</span>
  </a>
  <a class="download-card" href="https://github.com/Batten-of/ViewNMGame/releases/download/v0.2.0/ViewNMGame_0.2.0_x64_en-US.msi">
    <span class="download-icon">📦</span>
    <span class="download-title">Windows x64 MSI</span>
    <span class="download-meta">v0.2.0 · MSI · ~15MB</span>
  </a>
  <a class="download-card" href="https://github.com/Batten-of/ViewNMGame">
    <span class="download-icon">🐙</span>
    <span class="download-title">GitHub 仓库</span>
    <span class="download-meta">查看源码 / 提交 Issue</span>
  </a>
</div>

</div>

<div class="tech-stack">

## 技术栈

| 层级 | 技术 |
|---|---|
| 桌面框架 | **Tauri 2** (Rust) |
| 前端 | **Vue 3** + Vite 6 + Pinia + Vue Router |
| 样式 | **Tailwind CSS 4** + Heroicons |
| 系统检测 | sysinfo 0.33 (GPU/RAM/CPU) |
| 构建 | Rust 2021 edition / Node.js |

</div>

<div class="requirements">

## 系统要求

| 项目 | 最低配置 | 推荐配置 |
|------|---------|---------|
| 操作系统 | Windows 10 x64 | Windows 11 x64 |
| 内存 | 4 GB | 8 GB+ |
| 磁盘 | 500 MB | 2 GB+ (含游戏文件) |
| Java | JDK 8+ | JDK 21 |

</div>

<style>
.download-section {
  margin-top: 48px;
}
.download-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 16px;
  margin-top: 24px;
}
.download-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 24px;
  border-radius: 12px;
  border: 1px solid var(--vp-c-divider);
  text-decoration: none !important;
  transition: all 0.2s;
}
.download-card:hover {
  border-color: var(--vp-c-brand);
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
}
.download-card.primary {
  background: var(--vp-c-brand);
  border-color: var(--vp-c-brand);
  color: #fff !important;
}
.download-card.primary:hover {
  background: var(--vp-c-brand-dark);
}
.download-card.primary .download-meta {
  color: rgba(255, 255, 255, 0.7);
}
.download-icon {
  font-size: 32px;
  margin-bottom: 8px;
}
.download-title {
  font-size: 16px;
  font-weight: 600;
}
.download-meta {
  font-size: 12px;
  color: var(--vp-c-text-2);
  margin-top: 4px;
}
.tech-stack, .requirements {
  margin-top: 48px;
}
.tech-stack table, .requirements table {
  width: 100%;
}
</style>
