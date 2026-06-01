<script setup>
import { ref, computed, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useRouter } from "vue-router";
import { useAppStore } from "../stores/index";
import {
  PuzzlePieceIcon, CubeIcon, ArchiveBoxIcon, PaintBrushIcon,
  ClipboardDocumentListIcon, PlayIcon, SparklesIcon,
  ClockIcon, ArrowRightIcon, ArrowDownTrayIcon,
} from "@heroicons/vue/24/outline";

const store = useAppStore();
const router = useRouter();

// 热门模组（Modrinth API）
const hotMods = ref([]);
const loadingMods = ref(true);

// 已安装版本（用于快速启动）
const installedVersions = ref([]);
const lastPlayedVersion = ref("");

// 最新 Minecraft 版本
const latestRelease = ref("");
const latestSnapshot = ref("");

import { formatDownloads } from "../utils/format";

// === 联机模块测试 (临时) ===
const mpTestResult = ref("");
const mpRoomCode = ref("");
const mpMcPort = ref("25565");
async function testMpPing() {
  try {
    const r = await invoke("mp_ping");
    mpTestResult.value = "ping OK: " + r;
  } catch (e) { mpTestResult.value = "ping FAIL: " + e; }
}
async function testCreateRoom() {
  try {
    const r = await invoke("create_room");
    mpTestResult.value = JSON.stringify(r, null, 2);
  } catch (e) { mpTestResult.value = "创建失败: " + e; }
}
async function testGetStatus() {
  try {
    const r = await invoke("get_room_status");
    mpTestResult.value = JSON.stringify(r, null, 2);
  } catch (e) { mpTestResult.value = "状态失败: " + e; }
}
async function testDestroy() {
  try {
    if (!mpTestResult.value) return;
    let s;
    try { s = JSON.parse(mpTestResult.value); } catch (_) { return; }
    const r = await invoke("destroy_room", { roomId: s.room_id });
    mpTestResult.value = JSON.stringify(r, null, 2);
  } catch (e) { mpTestResult.value = "销毁失败: " + e; }
}
async function testJoinRoom() {
  try {
    const r = await invoke("join_room", { roomCode: mpRoomCode.value, password: null });
    mpTestResult.value = JSON.stringify(r, null, 2);
  } catch (e) { mpTestResult.value = "加入失败: " + e; }
}
async function testStartTunnel() {
  try {
    const state = JSON.parse(mpTestResult.value);
    const role = state.role || "guest";
    const roomId = state.room_id;
    const port = parseInt(mpMcPort.value) || 25565;
    const r = await invoke("start_game_tunnel", { role, roomId, port });
    mpTestResult.value = JSON.stringify(r, null, 2);
  } catch (e) { mpTestResult.value = "隧道失败: " + e; }
}
// ==============================

const quickEntries = [
  { name: "游戏管理", path: "/games", icon: PuzzlePieceIcon, desc: "下载与管理游戏版本", color: "#3b82f6" },
  { name: "模组安装", path: "/mods", icon: CubeIcon, desc: "搜索并安装模组", color: "#22c55e" },
  { name: "组合包安装", path: "/packs", icon: ArchiveBoxIcon, desc: "导入整合包", color: "#a855f7" },
  { name: "皮肤设置", path: "/skins", icon: PaintBrushIcon, desc: "管理本地皮肤", color: "#f43f5e" },
  { name: "日志查看", path: "/logs", icon: ClipboardDocumentListIcon, desc: "查看运行日志", color: "#f59e0b" },
];

async function quickLaunch() {
  if (!lastPlayedVersion.value || store.gameRunning) return;
  store.setSelectedVersion(lastPlayedVersion.value);
  try {
    const installDir = await invoke("get_default_install_dir");
    const cfg = await invoke("get_config", { appDir: installDir });
    const jdkPath = cfg.jdk_map?.[lastPlayedVersion.value] || cfg.java_path || "";
    const result = await invoke("launch_minecraft", {
      versionId: lastPlayedVersion.value, installDir,
      javaPath: jdkPath, memoryMb: cfg.memory_mb || 2048,
      jvmArgs: cfg.jvm_args || "",
      launchPreset: cfg.launch_preset || "high_quality",
    });
    if (result.success) { store.setGameRunning(true); store.toastSuccess(`Minecraft ${lastPlayedVersion.value} 已启动`); }
    else store.toastError("启动失败: " + result.message);
  } catch (e) { store.toastError("启动异常: " + e); }
}

onMounted(async () => {
  // 并行加载
  try {
    const installDir = await invoke("get_default_install_dir");

    // 已安装版本
    try {
      const items = await invoke("get_downloaded_items", { installDir });
      installedVersions.value = items || [];
      // 读取上次游玩版本
      const cfg = await invoke("get_config", { appDir: installDir });
      lastPlayedVersion.value = cfg.last_played_version || (items.length > 0 ? items[0].name : "");
    } catch (_) {}

    // 最新版本
    try {
      const manifest = await invoke("fetch_version_manifest");
      if (manifest?.versions) {
        const releases = manifest.versions.filter(v => v.type === "release");
        if (releases.length > 0) latestRelease.value = releases[0].id;
        const snapshots = manifest.versions.filter(v => v.type === "snapshot");
        if (snapshots.length > 0) latestSnapshot.value = snapshots[0].id;
      }
    } catch (_) {}

    // 热门模组
    try {
      const resp = await invoke("search_mods", {
        searchFilter: null, gameVersion: null, categorySlug: null, offset: 0,
      });
      hotMods.value = (resp.results || []).slice(0, 6);
    } catch (_) { hotMods.value = []; }
  } catch (e) { store.toastError("加载主页数据失败: " + e); }
  loadingMods.value = false;
});
</script>

<template>
  <div class="p-6 space-y-6">

    <!-- Banner -->
    <div class="relative h-48 overflow-hidden rounded-2xl bg-gradient-to-r from-gray-900 via-gray-800 to-gray-900">
      <img src="/banner.png" alt="Banner" class="absolute inset-0 h-full w-full object-cover opacity-60" />
      <div class="absolute inset-0 bg-gradient-to-r from-black/60 to-transparent"></div>
      <div class="relative z-10 flex h-full flex-col justify-center px-6">
        <h1 class="text-2xl font-bold text-white tracking-tight">ViewNMGame</h1>
        <p class="mt-1 text-sm text-gray-300">全新的 Minecraft 游戏启动与管理体验</p>
      </div>
    </div>

    <!-- 新用户引导 -->
    <div v-if="!loadingMods && !installedVersions.length"
      class="rounded-2xl p-6 space-y-5"
      :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
      <div class="flex items-center gap-3">
        <div class="h-10 w-10 rounded-xl flex items-center justify-center text-lg" :style="{ background: 'var(--accent-600)' }">👋</div>
        <div>
          <h2 class="text-base font-bold" :style="{ color: 'var(--text-primary)' }">欢迎使用 ViewNMGame</h2>
          <p class="text-xs mt-0.5" :style="{ color: 'var(--text-muted)' }">跟随以下步骤，快速开始你的 Minecraft 之旅</p>
        </div>
      </div>

      <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
        <!-- 第 1 步 -->
        <router-link to="/games" class="group flex items-start gap-3 rounded-xl p-4 transition-all duration-200 hover:-translate-y-0.5"
          :style="{ background: 'var(--bg-tertiary)' }">
          <div class="flex-shrink-0 h-8 w-8 rounded-lg flex items-center justify-center text-sm font-bold" :style="{ background: 'var(--accent-600)', color: '#fff' }">1</div>
          <div class="min-w-0">
            <h3 class="text-sm font-semibold" :style="{ color: 'var(--text-primary)' }">下载游戏版本</h3>
            <p class="text-xs mt-0.5" :style="{ color: 'var(--text-muted)' }">从 Mojang 官方获取 Minecraft 原版或安装 Mod Loader</p>
          </div>
          <ArrowRightIcon class="h-4 w-4 flex-shrink-0 mt-1 opacity-0 group-hover:opacity-100 transition-opacity" :style="{ color: 'var(--accent-400)' }" />
        </router-link>

        <!-- 第 2 步 -->
        <router-link to="/downloads" class="group flex items-start gap-3 rounded-xl p-4 transition-all duration-200 hover:-translate-y-0.5"
          :style="{ background: 'var(--bg-tertiary)' }">
          <div class="flex-shrink-0 h-8 w-8 rounded-lg flex items-center justify-center text-sm font-bold" :style="{ background: 'var(--accent-600)', color: '#fff' }">2</div>
          <div class="min-w-0">
            <h3 class="text-sm font-semibold" :style="{ color: 'var(--text-primary)' }">配置 Java 环境</h3>
            <p class="text-xs mt-0.5" :style="{ color: 'var(--text-muted)' }">自动检测或手动指定 JDK，为游戏启动做好准备</p>
          </div>
          <ArrowRightIcon class="h-4 w-4 flex-shrink-0 mt-1 opacity-0 group-hover:opacity-100 transition-opacity" :style="{ color: 'var(--accent-400)' }" />
        </router-link>

        <!-- 第 3 步 -->
        <div class="flex items-start gap-3 rounded-xl p-4" :style="{ background: 'var(--bg-tertiary)' }">
          <div class="flex-shrink-0 h-8 w-8 rounded-lg flex items-center justify-center text-sm font-bold" :style="{ background: 'var(--accent-600)', color: '#fff' }">3</div>
          <div class="min-w-0">
            <h3 class="text-sm font-semibold" :style="{ color: 'var(--text-primary)' }">启动游戏</h3>
            <p class="text-xs mt-0.5" :style="{ color: 'var(--text-muted)' }">配置完成后，点击启动按钮即可开始游玩</p>
          </div>
        </div>
      </div>
    </div>

    <!-- 三卡片：快速启动 / 最新版本 / 继续游戏 -->
    <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
      <!-- 快速启动 -->
      <div
        class="group relative rounded-2xl p-5 cursor-pointer transition-all duration-300 hover:scale-[1.02]"
        :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }"
        @click="quickLaunch"
      >
        <div class="flex items-start justify-between">
          <div class="h-10 w-10 rounded-xl flex items-center justify-center"
            :style="{ background: store.gameRunning ? '#ef444433' : '#22c55e33' }">
            <PlayIcon class="h-5 w-5" :style="{ color: store.gameRunning ? '#ef4444' : '#22c55e' }" />
          </div>
          <ArrowRightIcon class="h-4 w-4 opacity-0 group-hover:opacity-100 transition-opacity" :style="{ color: 'var(--text-muted)' }" />
        </div>
        <h3 class="mt-3 text-sm font-semibold" :style="{ color: 'var(--text-primary)' }">快速启动</h3>
        <p class="mt-1 text-xs" :style="{ color: 'var(--text-muted)' }">
          <template v-if="store.gameRunning">游戏运行中</template>
          <template v-else-if="lastPlayedVersion">{{ lastPlayedVersion }}</template>
          <template v-else>暂无已安装版本</template>
        </p>
      </div>

      <!-- 最新版本 -->
      <div
        class="rounded-2xl p-5 transition-all duration-300 hover:scale-[1.02]"
        :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
        <div class="flex items-start justify-between">
          <div class="h-10 w-10 rounded-xl flex items-center justify-center" :style="{ background: '#3b82f633' }">
            <SparklesIcon class="h-5 w-5" style="color: #3b82f6" />
          </div>
          <router-link to="/games" class="text-xs hover:underline" :style="{ color: 'var(--accent-400)' }">前往下载 →</router-link>
        </div>
        <h3 class="mt-3 text-sm font-semibold" :style="{ color: 'var(--text-primary)' }">最新版本</h3>
        <p class="mt-1 text-xs" :style="{ color: 'var(--text-muted)' }">
          <template v-if="latestRelease">Minecraft {{ latestRelease }} (正式版)</template>
          <template v-else>加载中...</template>
        </p>
        <p v-if="latestSnapshot" class="mt-0.5 text-xs" :style="{ color: 'var(--text-muted)', opacity: 0.7 }">
          最新快照: {{ latestSnapshot }}
        </p>
      </div>

      <!-- 最近游玩 -->
      <div
        class="rounded-2xl p-5 transition-all duration-300 hover:scale-[1.02]"
        :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
        <div class="h-10 w-10 rounded-xl flex items-center justify-center" :style="{ background: '#a855f733' }">
          <ClockIcon class="h-5 w-5" style="color: #a855f7" />
        </div>
        <h3 class="mt-3 text-sm font-semibold" :style="{ color: 'var(--text-primary)' }">已安装版本</h3>
        <p class="mt-1 text-xs" :style="{ color: 'var(--text-muted)' }">
          <template v-if="installedVersions.length">{{ installedVersions.length }} 个版本已就绪</template>
          <template v-else>暂无</template>
        </p>
        <div v-if="installedVersions.length" class="mt-2 flex flex-wrap gap-1">
          <span v-for="v in installedVersions.slice(0,3)" :key="v.name"
            class="rounded-md px-2 py-0.5 text-xs font-mono"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }">{{ v.name }}</span>
          <span v-if="installedVersions.length > 3" class="text-xs" :style="{ color: 'var(--text-muted)' }">+{{ installedVersions.length - 3 }}</span>
        </div>
      </div>
    </div>

    <!-- 快捷入口 -->
    <div>
      <h2 class="mb-4 text-sm font-semibold uppercase tracking-wider" :style="{ color: 'var(--text-muted)' }">快捷入口</h2>
      <div class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-5 gap-3">
        <router-link
          v-for="item in quickEntries"
          :key="item.path"
          :to="item.path"
          class="group flex flex-col items-center gap-2 rounded-xl p-4 text-center transition-all duration-200 hover:-translate-y-0.5"
          :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }"
        >
          <div class="h-10 w-10 rounded-lg flex items-center justify-center transition-colors"
            :style="{ background: item.color + '18' }">
            <component :is="item.icon" class="h-5 w-5" :style="{ color: item.color }" />
          </div>
          <span class="text-sm font-medium" :style="{ color: 'var(--text-secondary)' }">{{ item.name }}</span>
        </router-link>
      </div>
    </div>

    <!-- 热门模组推荐 -->
    <div>
      <div class="flex items-center justify-between mb-4">
        <h2 class="text-sm font-semibold uppercase tracking-wider" :style="{ color: 'var(--text-muted)' }">热门模组</h2>
        <router-link to="/mods" class="text-xs hover:underline" :style="{ color: 'var(--accent-400)' }">查看全部 →</router-link>
      </div>

      <div v-if="loadingMods" class="flex justify-center py-8">
        <div class="h-6 w-6 animate-spin rounded-full border-2" :style="{ borderColor: 'var(--bg-tertiary)', borderTopColor: 'var(--accent-500)' }"></div>
      </div>

      <div v-else-if="!hotMods.length" class="rounded-xl p-6 text-center text-sm" :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }">
        暂无数据，请检查网络连接
      </div>

      <div v-else class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
        <div
          v-for="mod in hotMods"
          :key="mod.id"
          class="flex gap-3 rounded-xl p-4 transition-all duration-200 hover:-translate-y-0.5 cursor-pointer"
          :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }"
          @click="router.push('/mods')"
        >
          <img
            v-if="mod.logo_url"
            :src="mod.logo_url" :alt="mod.name"
            class="h-14 w-14 flex-shrink-0 rounded-xl object-cover"
            @error="$event.target.style.display='none'"
          />
          <div v-else class="h-14 w-14 flex-shrink-0 rounded-xl flex items-center justify-center text-xl"
            :style="{ background: 'var(--bg-tertiary)' }">📦</div>
          <div class="min-w-0 flex-1">
            <h3 class="truncate text-sm font-semibold" :style="{ color: 'var(--text-primary)' }">{{ mod.name }}</h3>
            <p class="truncate text-xs mt-0.5" :style="{ color: 'var(--text-muted)' }">
              {{ mod.author }} · {{ formatDownloads(mod.downloads_count) }} 下载
            </p>
            <p class="mt-1.5 line-clamp-2 text-xs leading-relaxed" :style="{ color: 'var(--text-muted)', opacity: 0.7 }">{{ mod.summary }}</p>
          </div>
        </div>
      </div>
    </div>

    <!-- === 联机模块测试面板 (已迁移至 V-Link 页面) === -->
    <div v-if="false" style="margin-top:24px;padding:16px;border-radius:12px;background:var(--bg-secondary);border:2px solid var(--accent-400)">
      <h3 style="color:var(--accent-400);font-weight:bold;margin-bottom:12px">🔧 联机模块测试</h3>
      <div style="display:flex;gap:8px;margin-bottom:8px;flex-wrap:wrap;align-items:center">
        <button @click="testMpPing" style="padding:8px 16px;border-radius:8px;background:var(--success);color:#fff;border:none;cursor:pointer;font-weight:bold">Ping</button>
        <button @click="testCreateRoom" style="padding:8px 16px;border-radius:8px;background:var(--accent-600);color:#fff;border:none;cursor:pointer">创建房间</button>
        <button @click="testGetStatus" style="padding:8px 16px;border-radius:8px;background:var(--bg-tertiary);color:var(--text-primary);border:1px solid var(--border-color);cursor:pointer">查询状态</button>
        <button @click="testDestroy" style="padding:8px 16px;border-radius:8px;background:var(--danger);color:#fff;border:none;cursor:pointer">销毁房间</button>
      </div>
      <div style="display:flex;gap:8px;margin-bottom:12px;align-items:center">
        <span style="color:var(--text-muted);font-size:12px">房间码:</span>
        <input v-model="mpRoomCode" placeholder="输入房间码" style="flex:1;max-width:150px;padding:6px 10px;border-radius:8px;background:var(--bg-tertiary);color:var(--text-primary);border:1px solid var(--border-color);font-size:12px;outline:none"/>
        <button @click="testJoinRoom" style="padding:8px 16px;border-radius:8px;background:#22c55e;color:#fff;border:none;cursor:pointer;font-weight:bold;font-size:12px">加入房间</button>
        <span style="color:var(--text-muted);font-size:12px;margin-left:8px">MC端口:</span>
        <input v-model="mpMcPort" placeholder="25565" style="width:70px;padding:6px 10px;border-radius:8px;background:var(--bg-tertiary);color:var(--text-primary);border:1px solid var(--border-color);font-size:12px;outline:none"/>
        <button @click="testStartTunnel" style="padding:8px 16px;border-radius:8px;background:var(--accent-500);color:#fff;border:none;cursor:pointer;font-weight:bold;font-size:12px">开始隧道</button>
      </div>
      <pre v-if="mpTestResult" style="padding:12px;border-radius:8px;background:var(--bg-tertiary);color:var(--text-primary);font-size:12px;overflow-x:auto;max-height:300px">{{ mpTestResult }}</pre>
    </div>
  </div>
</template>
