<script setup>
import { ref, computed, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useAppStore } from "../stores/index";
import {
  TrashIcon, FolderOpenIcon, PlayIcon, StopIcon,
  CheckCircleIcon, XCircleIcon, ClockIcon,
  ArrowDownTrayIcon, WrenchScrewdriverIcon,
} from "@heroicons/vue/24/outline";

const store = useAppStore();
const appDir = ref("");
const installedItems = ref([]);
const loading = ref(false);
const downloading = ref(false);
const launching = ref("");
const stopping = ref(false);
const repairingVersion = ref("");
let unlisten = null;

// ===== 已安装版本 =====
async function loadInstalled() {
  try {
    installedItems.value = await invoke("get_downloaded_items", { installDir: appDir.value });
    if (installedItems.value.length > 0 && !store.selectedVersion) {
      store.selectedVersion = installedItems.value[0].name;
    }
  } catch (e) { store.toastError("加载已安装版本失败"); console.error("加载失败:", e); }
}

const vanillaVersions = computed(() =>
  installedItems.value.filter(item => item.version_type === "vanilla")
);
const moddedVersions = computed(() =>
  installedItems.value.filter(item => item.version_type !== "vanilla")
);

// ===== 下载队列 =====
const queue = computed(() => store.downloadQueue);

async function processQueue() {
  while (true) {
    const pending = store.downloadQueue.find((q) => q.status === "pending");
    if (!pending || downloading.value) return;
    downloading.value = true;
    store.setQueueStatus(pending.versionId, "downloading");
    try {
      await invoke("download_version", {
        versionId: pending.versionId,
        installDir: appDir.value,
      });
      store.setQueueStatus(pending.versionId, "completed");
      await loadInstalled();
    } catch (e) {
      store.setQueueStatus(pending.versionId, "error");
    }
    downloading.value = false;
  }
}

// 监听队列变化自动开始下载
import { watch } from "vue";
watch(() => store.downloadQueue.length, () => { processQueue(); });
// 监听下载完成 → toast
watch(() => store.downloadQueue.map(q => q.status), () => {
  const completed = store.downloadQueue.filter(q => q.status === "completed" && !q._notified);
  completed.forEach(q => { q._notified = true; store.toastSuccess(`${q.versionId} 下载完成`); });
});

// ===== JDK 管理 =====
// ===== 修复完整性 =====
async function repairVersion(name) {
  repairingVersion.value = name;
  try {
    store.toastInfo(`开始修复 ${name}...`);
    await invoke("repair_version", { versionId: name, installDir: appDir.value });
    store.toastSuccess(`${name} 修复完成`);
    await loadInstalled();
  } catch (e) { store.toastError("修复失败: " + e); }
  finally { repairingVersion.value = ""; }
}

// ===== JDK 管理 =====
const detectedJdks = ref([]);
const versionJdkMap = ref({});
async function detectJdks(forceRefresh = false) {
  // 缓存 1 小时内不重扫，除非强制刷新
  if (!forceRefresh && store.jdkCache.data && Date.now() - store.jdkCache.time < 3600_000) {
    detectedJdks.value = store.jdkCache.data;
    return;
  }
  try {
    detectedJdks.value = await invoke("detect_system_jdks");
    store.jdkCache = { data: detectedJdks.value, time: Date.now() };
    const cfg = await invoke("get_config", { appDir: appDir.value });
    if (cfg.jdk_map) versionJdkMap.value = cfg.jdk_map;
  } catch (e) { store.toastError("检测 JDK 失败: " + e); }
}

async function setVersionJdk(versionId, jdkPath) {
  versionJdkMap.value[versionId] = jdkPath;
  try {
    const cfg = await invoke("get_config", { appDir: appDir.value });
    cfg.jdk_map = versionJdkMap.value;
    await invoke("save_config", { appDir: appDir.value, config: cfg });
    store.toastSuccess(`已设置 ${versionId} 的 JDK`);
  } catch (e) { store.toastError("保存失败: " + e); }
}

// ===== 带 JDK 选择的启动 =====
async function launchWithJdk(versionName) {
  launching.value = versionName;
  store.setSelectedVersion(versionName);
  const jdkPath = versionJdkMap.value[versionName] || "";
  try {
    const cfg = await invoke("get_config", { appDir: appDir.value });
    const result = await invoke("launch_minecraft", {
      versionId: versionName, installDir: appDir.value,
      javaPath: jdkPath || cfg.java_path || "",
      memoryMb: cfg.memory_mb || 2048, jvmArgs: cfg.jvm_args || "",
      launchPreset: cfg.launch_preset || "high_quality",
    });
    if (result.success) { store.setGameRunning(true); store.toastSuccess(`Minecraft ${versionName} 已启动`); }
    else store.toastError("启动失败: " + result.message);
  } catch (e) { store.toastError("启动异常: " + e); }
  finally { launching.value = ""; }
}

// ===== 启动/关闭 =====
async function stopGame() {
  stopping.value = true;
  try { await invoke("stop_minecraft"); store.setGameRunning(false); }
  catch (e) { store.toastError("关闭游戏失败: " + e); }
  finally { stopping.value = false; }
}
async function openVersionFolder(item) {
  try {
    await invoke("open_folder", { path: item.path });
  } catch (e) { store.toastError("打开文件夹失败: " + e); }
}
async function deleteItem(item) {
  if (!confirm(`确定删除版本 "${item.name}"？`)) return;
  try { await invoke("delete_downloaded_item", { path: item.path });
    await loadInstalled(); store.toastSuccess(`版本 ${item.name} 已删除`); }
  catch (e) { store.toastError("删除失败: " + e); }
}

import { formatSize } from "../utils/format";

// ===== Mod Loader 安装 =====
const loaderTarget = ref("");
const showLoaderDialog = ref(false);
const loaderType = ref("fabric");
const loaderVersions = ref([]);
const selectedLoaderVersion = ref("");
const loadingLoaders = ref(false);
const installingLoader = ref(false);

async function openLoaderDialog(versionName) {
  const item = installedItems.value.find(i => i.name === versionName);
  loaderTarget.value = item?.parent_version || versionName;
  showLoaderDialog.value = true;
  loaderType.value = "fabric";
  loaderVersions.value = [];
  selectedLoaderVersion.value = "";
  await fetchLoaderVersions();
}

function closeLoaderDialog() {
  showLoaderDialog.value = false;
  loaderTarget.value = "";
  loaderVersions.value = [];
  selectedLoaderVersion.value = "";
}

async function fetchLoaderVersions() {
  loadingLoaders.value = true;
  try {
    const majorMinor = loaderTarget.value.split(".").slice(0, 2).join(".");
    if (loaderType.value === "fabric") {
      loaderVersions.value = await invoke("fetch_fabric_loaders", { gameVersion: loaderTarget.value });
    } else if (loaderType.value === "forge") {
      const versions = await invoke("fetch_forge_versions", { gameVersion: loaderTarget.value });
      loaderVersions.value = versions.map(v => ({ version: v, stable: true }));
    } else if (loaderType.value === "quilt") {
      loaderVersions.value = await invoke("fetch_quilt_loaders", { gameVersion: loaderTarget.value });
    }
    if (loaderVersions.value.length > 0) selectedLoaderVersion.value = loaderVersions.value[0].version;
  } catch (e) { store.toastError("获取版本列表失败: " + e); }
  finally { loadingLoaders.value = false; }
}

async function installLoader() {
  if (!selectedLoaderVersion.value) { store.toastError("请选择 Loader 版本"); return; }
  installingLoader.value = true;
  try {
    let result;
    if (loaderType.value === "fabric") {
      result = await invoke("install_fabric_loader", {
        gameVersion: loaderTarget.value,
        loaderVersion: selectedLoaderVersion.value,
        installDir: appDir.value,
      });
    } else if (loaderType.value === "forge") {
      result = await invoke("install_forge", {
        gameVersion: loaderTarget.value,
        forgeVersion: selectedLoaderVersion.value,
        installDir: appDir.value,
      });
    } else if (loaderType.value === "quilt") {
      result = await invoke("install_quilt_loader", {
        gameVersion: loaderTarget.value,
        loaderVersion: selectedLoaderVersion.value,
        installDir: appDir.value,
      });
    }
    store.toastSuccess(result);
    closeLoaderDialog();
    await loadInstalled();
  } catch (e) { store.toastError("安装失败: " + e); }
  finally { installingLoader.value = false; }
}

// 监听下载进度
onMounted(async () => {
  appDir.value = await invoke("get_default_install_dir");
  await loadInstalled();
  unlisten = await listen("download-progress", (event) => {
    store.updateQueueProgress(event.payload.version_id, event.payload);
    if (event.payload.status === "completed") {
      store.setQueueStatus(event.payload.version_id, "completed");
    }
  });
  await detectJdks();
  processQueue();
});
onUnmounted(() => { if (unlisten) unlisten(); });
</script>

<template>
  <div class="p-6 space-y-5">

    <!-- ===== 下载队列 ===== -->
    <div v-if="queue.length" class="rounded-xl overflow-hidden" :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
      <div class="flex items-center gap-2 px-5 pt-4 pb-3 border-b" :style="{ borderColor: 'var(--border-color)' }">
        <ArrowDownTrayIcon class="h-4 w-4" :style="{ color: 'var(--accent-400)' }" />
        <h2 class="text-sm font-semibold" :style="{ color: 'var(--text-secondary)' }">下载队列</h2>
      </div>
      <div class="p-4 space-y-2">
        <div v-for="item in queue" :key="item.versionId"
          class="flex items-center gap-3 rounded-lg px-4 py-3"
          :style="{ background: 'var(--bg-tertiary)' }">
          <div v-if="item.status === 'pending'" class="flex gap-1">
            <ClockIcon class="h-4 w-4" style="color:var(--text-muted)" />
            <span class="text-sm" style="color:var(--text-muted)">{{ item.versionId }}</span>
          </div>
          <div v-else-if="item.status === 'downloading'" class="flex flex-col flex-1 gap-1">
            <div class="flex justify-between text-sm">
              <span style="color:var(--text-secondary)">{{ item.versionId }}</span>
              <span style="color:var(--text-muted)">
                <template v-if="item.progress?.file_name">{{ item.progress.file_name }}</template>
                <template v-else-if="item.progress?.status">{{ item.progress.status }}</template>
              </span>
            </div>
            <div class="h-1.5 rounded-full overflow-hidden" style="background:var(--bg-primary)">
              <div class="h-full rounded-full transition-all duration-300" :style="{
                width: item.progress?.total_bytes > 0 ? Math.min(100, (item.progress.downloaded_bytes / item.progress.total_bytes) * 100) + '%' : '5%',
                background: 'var(--accent-500)',
              }"></div>
            </div>
          </div>
          <div v-else-if="item.status === 'completed'" class="flex items-center gap-2 flex-1">
            <CheckCircleIcon class="h-4 w-4" style="color:var(--success)" />
            <span class="text-sm" style="color:var(--text-secondary)">{{ item.versionId }}</span>
            <span class="ml-auto text-xs" style="color:var(--success)">已完成</span>
          </div>
          <div v-else-if="item.status === 'error'" class="flex items-center gap-2 flex-1">
            <XCircleIcon class="h-4 w-4" style="color:var(--danger)" />
            <span class="text-sm" style="color:var(--text-secondary)">{{ item.versionId }}</span>
            <span class="ml-auto text-xs" style="color:var(--danger)">失败</span>
          </div>
          <button class="rounded px-2 py-1 text-xs transition-all active:scale-90"
            :style="{ color: 'var(--text-muted)' }"
            @click="store.removeFromQueue(item.versionId)">移除</button>
        </div>
      </div>
    </div>

    <!-- ===== 游戏运行状态 ===== -->
    <div v-if="store.gameRunning" class="flex items-center gap-2 rounded-lg px-4 py-3 text-sm"
      :style="{ background: 'color-mix(in srgb, var(--success) 15%, transparent)', color: 'var(--success)' }">
      <span class="inline-block h-2 w-2 rounded-full" :style="{ background: 'var(--success)' }"></span>
      游戏运行中（{{ store.selectedVersion }}）
      <button class="ml-auto flex items-center gap-1 rounded px-3 py-1 text-xs text-white transition-all active:scale-95 disabled:opacity-50"
        :style="{ background: 'var(--danger)' }" :disabled="stopping" @click="stopGame">
        <StopIcon class="h-3.5 w-3.5" /> {{ stopping ? '关闭中...' : '关闭游戏' }}
      </button>
    </div>

    <!-- ===== 原版版本 ===== -->
    <div v-if="vanillaVersions.length" class="space-y-3">
      <h2 class="text-sm font-semibold" :style="{ color: 'var(--text-secondary)' }">原版版本 · {{ vanillaVersions.length }}</h2>
      <div v-for="item in vanillaVersions" :key="item.id"
        class="rounded-xl overflow-hidden transition-all"
        :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
        <div class="flex items-center gap-3 px-5 py-3.5 border-b" :style="{ borderColor: 'var(--border-color)' }">
          <FolderOpenIcon class="h-5 w-5 flex-shrink-0" :style="{ color: 'var(--accent-400)' }" />
          <span class="text-base font-semibold" :style="{ color: 'var(--text-primary)' }">{{ item.name }}</span>
          <span class="text-sm font-mono" :style="{ color: 'var(--text-muted)' }">{{ formatSize(item.size) }}</span>
          <button class="flex items-center gap-1 rounded-lg px-3 py-1.5 text-xs text-white transition-all active:scale-95 disabled:opacity-50"
            :style="{ background: 'var(--accent-600)' }"
            :disabled="repairingVersion === item.name"
            @click="repairVersion(item.name)" title="修复游戏完整性"
          ><TrashIcon class="h-3.5 w-3.5" />{{ repairingVersion === item.name ? '修复中...' : '修复' }}</button>
          <button class="flex items-center gap-1 rounded-lg px-3 py-1.5 text-xs text-white transition-all active:scale-95"
            :style="{ background: 'var(--danger)' }" @click="deleteItem(item)"><TrashIcon class="h-3.5 w-3.5" />删除</button>
          <button class="flex items-center gap-1 rounded-lg px-3 py-1.5 text-xs transition-all active:scale-95"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
            @click="openVersionFolder(item)"><FolderOpenIcon class="h-3.5 w-3.5" />打开文件夹</button>
          <button v-if="!store.gameRunning"
            class="flex items-center gap-1 rounded-lg px-3 py-1.5 text-xs text-white transition-all active:scale-95 disabled:opacity-50"
            :style="{ background: 'var(--accent-600)' }"
            :disabled="launching === item.name"
            @click="launchWithJdk(item.name)"><PlayIcon class="h-3.5 w-3.5" />{{ launching === item.name ? '启动中...' : '启动' }}</button>
          <button
            class="flex items-center gap-1 rounded-lg px-3 py-1.5 text-xs transition-all active:scale-95"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--accent-400)' }"
            @click="openLoaderDialog(item.name)"><WrenchScrewdriverIcon class="h-3.5 w-3.5" />安装 Loader</button>
        </div>
        <div class="grid grid-cols-4 gap-px" :style="{ background: 'var(--border-color)' }">
          <div class="p-3 text-center" :style="{ background: 'var(--bg-secondary)' }">
            <p class="text-xs font-medium" :style="{ color: item.has_jar ? 'var(--success)' : 'var(--danger)' }">
              {{ item.has_jar ? '✓' : '✕' }} 游戏 JAR
            </p>
          </div>
          <div class="p-3 text-center" :style="{ background: 'var(--bg-secondary)' }">
            <p class="text-xs font-medium" :style="{ color: item.has_json ? 'var(--success)' : 'var(--danger)' }">
              {{ item.has_json ? '✓' : '✕' }} 版本 JSON
            </p>
          </div>
          <div class="p-3 text-center" :style="{ background: 'var(--bg-secondary)' }">
            <p class="text-xs font-medium" :style="{ color: item.lib_count > 0 ? 'var(--success)' : 'var(--text-muted)' }">
              Libraries {{ item.lib_count > 0 ? item.lib_count : '0' }}
            </p>
          </div>
          <div class="p-3 text-center" :style="{ background: 'var(--bg-secondary)' }">
            <p class="text-xs font-medium" :style="{ color: 'var(--text-muted)' }">
              模组 {{ item.mod_count }} / 光影 {{ item.shader_count }} / 材质 {{ item.resourcepack_count }}
            </p>
          </div>
        </div>
        <div class="flex items-center gap-2 px-4 py-2" :style="{ background: 'var(--bg-secondary)', borderTop: '1px solid var(--border-color)' }">
          <span class="text-xs whitespace-nowrap" :style="{ color: 'var(--text-muted)' }">JDK：</span>
          <select class="rounded px-2 py-1 text-xs outline-none flex-1 min-w-0"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-primary)' }"
            :value="versionJdkMap[item.name] || ''"
            @change="setVersionJdk(item.name, ($event.target).value)">
            <option value="">默认（系统 PATH）</option>
            <option v-for="jdk in detectedJdks" :key="jdk.path" :value="jdk.path">
              {{ jdk.version }} ({{ jdk.source }})
            </option>
          </select>
          <button class="rounded px-2 py-1 text-xs transition-all active:scale-90 whitespace-nowrap"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
            @click="detectJdks(true)" title="刷新检测系统 JDK">🔄 刷新</button>
        </div>
      </div>
    </div>

    <!-- ===== 模组版本 ===== -->
    <div v-if="moddedVersions.length" class="space-y-3">
      <h2 class="text-sm font-semibold flex items-center gap-2" :style="{ color: 'var(--text-secondary)' }">
        <WrenchScrewdriverIcon class="h-4 w-4" :style="{ color: 'var(--accent-400)' }" />
        模组版本 · {{ moddedVersions.length }}
      </h2>
      <div v-for="item in moddedVersions" :key="item.id"
        class="rounded-xl overflow-hidden transition-all"
        :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
        <div class="flex items-center gap-3 px-5 py-3.5 border-b" :style="{ borderColor: 'var(--border-color)' }">
          <FolderOpenIcon class="h-5 w-5 flex-shrink-0" :style="{ color: 'var(--accent-400)' }" />
          <span class="text-base font-semibold" :style="{ color: 'var(--text-primary)' }">{{ item.name }}</span>
          <span
            v-if="item.version_type === 'fabric'"
            class="rounded-full px-2 py-0.5 text-[10px] font-medium"
            :style="{ background: '#e6d5a822', color: '#d4a843' }"
          >Fabric</span>
          <span
            v-else-if="item.version_type === 'forge'"
            class="rounded-full px-2 py-0.5 text-[10px] font-medium"
            :style="{ background: '#d5c4e022', color: '#b080d0' }"
          >Forge</span>
          <span
            v-else-if="item.version_type === 'quilt'"
            class="rounded-full px-2 py-0.5 text-[10px] font-medium"
            :style="{ background: '#b5d5f022', color: '#60a0d0' }"
          >Quilt</span>
          <span
            v-else-if="item.version_type === 'modded'"
            class="rounded-full px-2 py-0.5 text-[10px] font-medium"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
          >Mod</span>
          <span class="text-sm font-mono" :style="{ color: 'var(--text-muted)' }">{{ formatSize(item.size) }}</span>
          <button class="flex items-center gap-1 rounded-lg px-3 py-1.5 text-xs text-white transition-all active:scale-95 disabled:opacity-50"
            :style="{ background: 'var(--accent-600)' }"
            :disabled="repairingVersion === item.name"
            @click="repairVersion(item.name)" title="修复游戏完整性"
          ><TrashIcon class="h-3.5 w-3.5" />{{ repairingVersion === item.name ? '修复中...' : '修复' }}</button>
          <button class="flex items-center gap-1 rounded-lg px-3 py-1.5 text-xs text-white transition-all active:scale-95"
            :style="{ background: 'var(--danger)' }" @click="deleteItem(item)"><TrashIcon class="h-3.5 w-3.5" />删除</button>
          <button class="flex items-center gap-1 rounded-lg px-3 py-1.5 text-xs transition-all active:scale-95"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
            @click="openVersionFolder(item)"><FolderOpenIcon class="h-3.5 w-3.5" />打开文件夹</button>
          <button v-if="!store.gameRunning"
            class="flex items-center gap-1 rounded-lg px-3 py-1.5 text-xs text-white transition-all active:scale-95 disabled:opacity-50"
            :style="{ background: 'var(--accent-600)' }"
            :disabled="launching === item.name"
            @click="launchWithJdk(item.name)"><PlayIcon class="h-3.5 w-3.5" />{{ launching === item.name ? '启动中...' : '启动' }}</button>
        </div>
        <div class="grid grid-cols-4 gap-px" :style="{ background: 'var(--border-color)' }">
          <div class="p-3 text-center" :style="{ background: 'var(--bg-secondary)' }">
            <p class="text-xs font-medium" :style="{ color: item.has_jar ? 'var(--success)' : 'var(--danger)' }">
              {{ item.has_jar ? '✓' : '✕' }} 游戏 JAR
            </p>
          </div>
          <div class="p-3 text-center" :style="{ background: 'var(--bg-secondary)' }">
            <p class="text-xs font-medium" :style="{ color: item.has_json ? 'var(--success)' : 'var(--danger)' }">
              {{ item.has_json ? '✓' : '✕' }} 版本 JSON
            </p>
          </div>
          <div class="p-3 text-center" :style="{ background: 'var(--bg-secondary)' }">
            <p class="text-xs font-medium" :style="{ color: item.lib_count > 0 ? 'var(--success)' : 'var(--text-muted)' }">
              Libraries {{ item.lib_count > 0 ? item.lib_count : '0' }}
            </p>
          </div>
          <div class="p-3 text-center" :style="{ background: 'var(--bg-secondary)' }">
            <p class="text-xs font-medium" :style="{ color: 'var(--text-muted)' }">
              模组 {{ item.mod_count }} / 光影 {{ item.shader_count }} / 材质 {{ item.resourcepack_count }}
            </p>
          </div>
        </div>
        <div class="flex items-center gap-2 px-4 py-2" :style="{ background: 'var(--bg-secondary)', borderTop: '1px solid var(--border-color)' }">
          <span class="text-xs whitespace-nowrap" :style="{ color: 'var(--text-muted)' }">JDK：</span>
          <select class="rounded px-2 py-1 text-xs outline-none flex-1 min-w-0"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-primary)' }"
            :value="versionJdkMap[item.name] || ''"
            @change="setVersionJdk(item.name, ($event.target).value)">
            <option value="">默认（系统 PATH）</option>
            <option v-for="jdk in detectedJdks" :key="jdk.path" :value="jdk.path">
              {{ jdk.version }} ({{ jdk.source }})
            </option>
          </select>
          <button class="rounded px-2 py-1 text-xs transition-all active:scale-90 whitespace-nowrap"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
            @click="detectJdks(true)" title="刷新检测系统 JDK">🔄 刷新</button>
        </div>
      </div>
    </div>

    <div v-if="!vanillaVersions.length && !moddedVersions.length && !loading"
      class="rounded-xl p-8 text-center space-y-4" :style="{ background: 'var(--bg-secondary)' }">
      <div class="h-16 w-16 mx-auto rounded-2xl flex items-center justify-center" :style="{ background: 'var(--bg-tertiary)' }">
        <FolderOpenIcon class="h-8 w-8" :style="{ color: 'var(--text-muted)' }" />
      </div>
      <div>
        <p class="text-sm font-medium" :style="{ color: 'var(--text-primary)' }">还没有安装任何版本</p>
        <p class="text-xs mt-1" :style="{ color: 'var(--text-muted)' }">前往游戏管理页面，下载 Minecraft 原版或安装 Mod Loader</p>
      </div>
      <router-link
        to="/games"
        class="inline-flex items-center gap-1.5 rounded-lg px-5 py-2.5 text-sm font-medium text-white transition-all active:scale-95"
        :style="{ background: 'var(--accent-600)' }"
      >
        <ArrowDownTrayIcon class="h-4 w-4" />前往游戏管理
      </router-link>
    </div>

    <!-- JDK 管理已集成到游戏下载流程中，不再单独展示 -->

    <!-- ===== Mod Loader 安装弹窗 ===== -->
    <div v-if="showLoaderDialog" class="fixed inset-0 z-[200] flex items-center justify-center" @click.self="closeLoaderDialog">
      <div class="absolute inset-0 bg-black/60 backdrop-blur-sm"></div>
      <div class="relative z-10 w-full max-w-md mx-4 rounded-2xl shadow-2xl overflow-hidden"
        :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
        <!-- 头部 -->
        <div class="px-5 py-4 border-b flex items-center justify-between" :style="{ borderColor: 'var(--border-color)' }">
          <div>
            <h3 class="text-base font-bold" :style="{ color: 'var(--text-primary)' }">安装 Mod Loader</h3>
            <p class="text-xs mt-0.5" :style="{ color: 'var(--text-muted)' }">目标版本: {{ loaderTarget }}</p>
          </div>
          <button class="rounded-lg p-1.5 text-lg leading-none transition-all active:scale-90"
            :style="{ color: 'var(--text-muted)' }" @click="closeLoaderDialog">✕</button>
        </div>

        <div class="p-5 space-y-4">
          <!-- Loader 类型选择 -->
          <div>
            <label class="text-sm font-medium mb-2 block" :style="{ color: 'var(--text-secondary)' }">Loader 类型</label>
            <div class="grid grid-cols-3 gap-2">
              <button v-for="t in [{k:'fabric',n:'Fabric'},{k:'forge',n:'Forge'},{k:'quilt',n:'Quilt'}]" :key="t.k"
                class="rounded-lg py-2.5 text-sm font-medium transition-all active:scale-95"
                :style="{
                  background: loaderType === t.k ? 'var(--accent-600)' : 'var(--bg-tertiary)',
                  color: loaderType === t.k ? '#fff' : 'var(--text-muted)',
                }"
                @click="loaderType = t.k; fetchLoaderVersions()">{{ t.n }}</button>
            </div>
          </div>

          <!-- 版本选择 -->
          <div>
            <label class="text-sm font-medium mb-2 block" :style="{ color: 'var(--text-secondary)' }">Loader 版本</label>
            <div v-if="loadingLoaders" class="flex justify-center py-4">
              <div class="h-5 w-5 animate-spin rounded-full border-2" :style="{ borderColor: 'var(--bg-tertiary)', borderTopColor: 'var(--accent-500)' }"></div>
            </div>
            <select v-else-if="loaderVersions.length" v-model="selectedLoaderVersion"
              class="w-full rounded-lg px-3 py-2.5 text-sm outline-none"
              :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-primary)' }">
              <option v-for="v in loaderVersions" :key="v.version" :value="v.version">
                {{ v.version }}{{ v.stable ? '' : ' (pre-release)' }}
              </option>
            </select>
            <p v-else class="text-xs py-3" :style="{ color: 'var(--text-muted)' }">
              该版本暂无可用 {{ loaderType === 'fabric' ? 'Fabric' : loaderType === 'forge' ? 'Forge' : 'Quilt' }} Loader
            </p>
          </div>
        </div>

        <!-- 底部按钮 -->
        <div class="px-5 py-4 border-t flex justify-end gap-2" :style="{ borderColor: 'var(--border-color)' }">
          <button class="rounded-lg px-4 py-2 text-sm transition-all active:scale-95"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
            @click="closeLoaderDialog">取消</button>
          <button class="rounded-lg px-5 py-2 text-sm text-white font-medium transition-all active:scale-95 disabled:opacity-40"
            :style="{ background: 'var(--accent-600)' }"
            :disabled="installingLoader || !selectedLoaderVersion"
            @click="installLoader">
            {{ installingLoader ? '安装中...' : '安装' }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
