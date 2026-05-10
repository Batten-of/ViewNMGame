<script setup>
import { ref, computed, onMounted, onUnmounted, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useAppStore } from "../stores/index";
import {
  MagnifyingGlassIcon, ArrowDownTrayIcon, ArrowPathIcon,
  CubeIcon, FolderOpenIcon, TrashIcon,
  CheckCircleIcon, XCircleIcon,
} from "@heroicons/vue/24/outline";

const store = useAppStore();

// ===== 公共：已安装版本 =====
const installedVersions = ref([]);
const targetVersion = ref("");
const installDir = ref("");
const activeTab = ref("online");

async function loadInstalledVersions() {
  try {
    installDir.value = await invoke("get_default_install_dir");
    const items = await invoke("get_downloaded_items", { installDir: installDir.value });
    installedVersions.value = items;
    if (items.length > 0 && !targetVersion.value) targetVersion.value = items[0].name;
  } catch (_) {
    store.toastError("加载已安装版本失败");
  }
}

// ===== 在线搜索 =====
const searchQuery = ref("");
const selectedCategories = ref([]);
const selectedLoaders = ref([]);
const selectedGameVersion = ref(null);
const sortBy = ref("downloads");
const modResults = ref([]);
const totalCount = ref(0);
const localPage = ref(1);
const loadingOnline = ref(false);
const PAGE_LIMIT = 100;

const categories = [
  { name: "性能优化", slug: "optimization" },
  { name: "科技", slug: "technology" },
  { name: "魔法", slug: "magic" },
  { name: "冒险/RPG", slug: "adventure" },
  { name: "世界生成", slug: "worldgen" },
  { name: "存储", slug: "storage" },
  { name: "食物", slug: "food" },
  { name: "装饰", slug: "decoration" },
  { name: "实用功能", slug: "utility" },
  { name: "装备工具", slug: "equipment" },
  { name: "生物", slug: "mobs" },
  { name: "红石", slug: "game-mechanics" },
  { name: "小游戏", slug: "minigame" },
  { name: "库/API", slug: "library" },
  { name: "交通", slug: "transportation" },
  { name: "空岛", slug: "social" },
];

const loaders = [
  { name: "Fabric", slug: "fabric" },
  { name: "Forge", slug: "forge" },
  { name: "Quilt", slug: "quilt" },
  { name: "NeoForge", slug: "neoforge" },
];

const sortOptions = [
  { name: "下载量", value: "downloads" },
  { name: "相关性", value: "relevance" },
  { name: "最新发布", value: "newest" },
  { name: "最近更新", value: "updated" },
];

const LOADERS = new Set(["fabric", "forge", "quilt", "neoforge", "rift", "liteloader"]);

function splitCategories(list) {
  const loaders = [];
  const funcs = [];
  for (const c of list || []) {
    if (LOADERS.has(c.toLowerCase())) loaders.push(c);
    else if (c) funcs.push(c);
  }
  return { loaders, funcs };
}

const activeFilterCount = computed(() => {
  let n = 0;
  if (selectedCategories.value.length) n++;
  if (selectedLoaders.value.length) n++;
  if (selectedGameVersion.value) n++;
  if (sortBy.value !== "downloads") n++;
  return n;
});

const totalPages = computed(() => Math.max(1, Math.ceil(totalCount.value / PAGE_LIMIT)));
const pageButtons = computed(() => {
  const total = totalPages.value, cur = localPage.value, pages = [];
  let s = Math.max(1, cur - 2), e = Math.min(total, cur + 2);
  if (e - s < 4) { s === 1 ? e = Math.min(total, s + 4) : s = Math.max(1, e - 4); }
  for (let i = s; i <= e; i++) pages.push(i);
  return pages;
});

async function fetchPage(page) {
  localPage.value = page;
  loadingOnline.value = true;
  try {
    const resp = await invoke("search_mods", {
      searchFilter: searchQuery.value.trim() || null,
      gameVersion: selectedGameVersion.value || null,
      projectType: "mod",
      categorySlug: null,
      categorySlugs: selectedCategories.value.length ? selectedCategories.value : null,
      loaderSlugs: selectedLoaders.value.length ? selectedLoaders.value : null,
      sort: sortBy.value || "downloads",
      offset: (page - 1) * PAGE_LIMIT,
    });
    modResults.value = resp.results || [];
    totalCount.value = resp.total_count || 0;
  } catch (_) { modResults.value = []; }
  finally { loadingOnline.value = false; }
}

function toggleCategory(slug) {
  const i = selectedCategories.value.indexOf(slug);
  if (i >= 0) selectedCategories.value.splice(i, 1);
  else selectedCategories.value.push(slug);
  fetchPage(1);
}
function toggleLoader(slug) {
  const i = selectedLoaders.value.indexOf(slug);
  if (i >= 0) selectedLoaders.value.splice(i, 1);
  else selectedLoaders.value.push(slug);
  fetchPage(1);
}
function removeFilter(type, slug) {
  if (type === "cat") { const i = selectedCategories.value.indexOf(slug); if (i >= 0) selectedCategories.value.splice(i, 1); }
  else if (type === "loader") { const i = selectedLoaders.value.indexOf(slug); if (i >= 0) selectedLoaders.value.splice(i, 1); }
  else if (type === "version") { selectedGameVersion.value = null; }
  fetchPage(1);
}
function clearFilters() {
  searchQuery.value = "";
  selectedCategories.value = [];
  selectedLoaders.value = [];
  selectedGameVersion.value = null;
  sortBy.value = "downloads";
  fetchPage(1);
}
function doSearch() { fetchPage(1); }

// 目标版本切换时自动同步搜索筛选
watch(targetVersion, (ver) => {
  if (!ver) return;
  const gv = extractGameVersion(ver);
  selectedGameVersion.value = toMajorMinor(gv);
  const ld = detectLoader(ver);
  if (ld) {
    selectedLoaders.value = [ld];
  } else {
    selectedLoaders.value = [];
  }
  fetchPage(1);
});

function toMajorMinor(ver) {
  const v = extractGameVersion(ver);
  const parts = (v || "").split(".");
  if (parts.length >= 2) return parts[0] + "." + parts[1];
  return v;
}

// "fabric-loader-0.19.2-1.21.11" → "1.21.11"
// "1.21.11-forge-52.0.0" → "1.21.11"
// "quilt-loader-0.26.2-1.21.4" → "1.21.4"
// "1.21.11" → "1.21.11"
function extractGameVersion(name) {
  if (!name) return "";
  if (name.startsWith("fabric-loader-")) {
    const after = name.slice("fabric-loader-".length);
    const pos = after.lastIndexOf("-");
    return pos >= 0 ? after.slice(pos + 1) : after;
  }
  if (name.startsWith("quilt-loader-")) {
    const after = name.slice("quilt-loader-".length);
    const pos = after.lastIndexOf("-");
    return pos >= 0 ? after.slice(pos + 1) : after;
  }
  const forgePos = name.indexOf("-forge-");
  if (forgePos >= 0) return name.slice(0, forgePos);
  return name;
}

// "fabric-loader-0.19.2-1.21.11" → "fabric"
// "1.21.11-forge-52.0.0" → "forge"
// "quilt-loader-0.26.2-1.21.4" → "quilt"
// "1.21.11" → null
function detectLoader(name) {
  if (!name) return null;
  if (name.startsWith("fabric-loader-")) return "fabric";
  if (name.startsWith("quilt-loader-")) return "quilt";
  if (name.includes("-forge-")) return "forge";
  if (name.includes("-neoforge-")) return "neoforge";
  return null;
}

// ===== 安装进度 =====
const installingModId = ref("");
const installingVersionId = ref("");
const installProgress = ref({ downloaded_bytes: 0, total_bytes: 0, speed: 0 });
let unlistenProgress = null;

// ===== 详情页 =====
const detailMod = ref(null);       // 正在查看详情的模组 (ModSearchResult)
const detailVersions = ref([]);     // 版本列表 (ProjectVersion[])
const detailDeps = ref([]);         // 关联/依赖模组 (DependencyInfo[])
const loadingDetail = ref(false);
const loadingDeps = ref(false);

async function viewModDetail(mod) {
  detailMod.value = mod;
  detailVersions.value = [];
  detailDeps.value = [];
  loadingDetail.value = true;
  loadingDeps.value = true;
  try {
    detailVersions.value = await invoke("get_project_versions", { modId: mod.id });
  } catch (_) { detailVersions.value = []; }
  finally { loadingDetail.value = false; }
  try {
    detailDeps.value = await invoke("get_project_dependencies", { modId: mod.id });
  } catch (_) { detailDeps.value = []; }
  finally { loadingDeps.value = false; }
}

function backToList() {
  detailMod.value = null;
  detailVersions.value = [];
  detailDeps.value = [];
}

function depTypeLabel(t) {
  if (t === "required") return "必须";
  if (t === "recommended") return "推荐";
  if (t === "optional") return "可选";
  return t;
}

function depTypeColor(t) {
  if (t === "required") return "#ef4444";
  if (t === "recommended") return "#22c55e";
  if (t === "optional") return "var(--text-muted)";
  return "var(--text-muted)";
}

function versionBestMatch(ver) {
  const targetGv = extractGameVersion(targetVersion.value);
  const targetLd = detectLoader(targetVersion.value);
  const matchGv = targetGv && ver.game_versions.includes(targetGv);
  const matchLd = !targetLd || ver.loaders.some(l => l.toLowerCase() === targetLd.toLowerCase());
  if (matchGv && matchLd) return 2;  // 完美匹配
  if (matchGv) return 1;             // 版本匹配
  return 0;                          // 不匹配
}

async function installVersionFile(ver, file) {
  if (!targetVersion.value) { store.toastError("请先选择一个目标版本"); return; }
  installingVersionId.value = file.file_name;
  installProgress.value = { downloaded_bytes: 0, total_bytes: 0, speed: 0 };
  try {
    const versionDir = installDir.value + "/MC_versions/" + targetVersion.value;
    const result = await invoke("install_file", {
      url: file.download_url,
      fileName: file.file_name,
      versionDir,
      subDir: "mods",
    });
    store.toastSuccess(result);
  } catch (e) { store.toastError("安装失败: " + e); }
  finally { installingVersionId.value = ""; }
}

async function installMod(modId) {
  if (!targetVersion.value) { store.toastError("请先选择一个目标版本"); return; }
  installingModId.value = modId;
  installProgress.value = { downloaded_bytes: 0, total_bytes: 0, speed: 0 };
  try {
    const versionDir = installDir.value + "/MC_versions/" + targetVersion.value;
    const loader = detectLoader(targetVersion.value);
    const result = await invoke("install_mod", {
      modId,
      gameVersionStr: extractGameVersion(targetVersion.value),
      versionDir,
      loader,
    });
    store.toastSuccess(result);
    if (activeTab.value === "installed") await loadAllInstalledMods();
  } catch (e) { store.toastError("安装失败: " + e); }
  finally { installingModId.value = ""; }
}

function formatDownloads(count) {
  if (count >= 1000000) return (count / 1000000).toFixed(1) + "M";
  if (count >= 1000) return (count / 1000).toFixed(0) + "k";
  return String(count);
}

function formatSize(bytes) {
  if (bytes >= 1048576) return (bytes / 1048576).toFixed(1) + " MB";
  if (bytes >= 1024) return (bytes / 1024).toFixed(0) + " KB";
  return bytes + " B";
}

// ===== 已安装模组管理（按版本分组） =====
const versionModGroups = ref({});  // { versionName: [mods...] }
const loadingInstalled = ref(false);

async function loadAllInstalledMods() {
  loadingInstalled.value = true;
  const groups = {};
  try {
    for (const v of installedVersions.value) {
      const versionDir = installDir.value + "/MC_versions/" + v.name;
      try {
        const mods = await invoke("get_installed_mods", { versionDir });
        if (mods.length > 0) groups[v.name] = mods;
      } catch (_) {}
    }
  } catch (_) {}
  versionModGroups.value = groups;
  loadingInstalled.value = false;
}

const groupedVersions = computed(() => Object.keys(versionModGroups.value).sort().reverse());

async function toggleMod(mod) {
  try {
    const result = await invoke("toggle_mod", { filePath: mod.file_path, enable: mod.disabled });
    store.toastSuccess(result);
    await loadAllInstalledMods();
  } catch (e) { store.toastError("操作失败: " + e); }
}

async function deleteModItem(mod) {
  if (!confirm(`确定删除模组 "${mod.mod_name}"？`)) return;
  try {
    const result = await invoke("delete_mod", { filePath: mod.file_path });
    store.toastSuccess(result);
    await loadAllInstalledMods();
  } catch (e) { store.toastError("删除失败: " + e); }
}

async function openModsFolder(versionName) {
  try {
    const dir = installDir.value + "/MC_versions/" + versionName + "/mods";
    await invoke("open_folder", { path: dir });
  } catch (e) { store.toastError("打开文件夹失败: " + e); }
}

onMounted(async () => {
  await loadInstalledVersions();
  await fetchPage(1);
  unlistenProgress = await listen("mod-install-progress", (event) => {
    const eid = event.payload.id;
    if (eid === installingModId.value || eid === installingVersionId.value) {
      installProgress.value = event.payload;
    }
  });
});

onUnmounted(() => { if (unlistenProgress) unlistenProgress(); });
</script>

<template>
  <div class="flex h-full flex-col p-6">
    <!-- Tabs -->
    <div class="flex gap-1 rounded-lg p-1 mb-4" :style="{ background: 'var(--bg-secondary)' }">
      <button class="flex-1 rounded-md px-4 py-2 text-sm font-medium transition-all"
        :style="activeTab === 'online' ? { background: 'var(--accent-600)', color: '#fff' } : { color: 'var(--text-muted)' }"
        @click="activeTab = 'online'; detailMod = null">在线搜索</button>
      <button class="flex-1 rounded-md px-4 py-2 text-sm font-medium transition-all"
        :style="activeTab === 'installed' ? { background: 'var(--accent-600)', color: '#fff' } : { color: 'var(--text-muted)' }"
        @click="activeTab = 'installed'; loadAllInstalledMods(); detailMod = null">已安装<span v-if="groupedVersions.length" class="ml-1 text-xs opacity-75">({{ groupedVersions.length }} 版本)</span></button>
    </div>

    <!-- 目标版本选择器（仅在线搜索可见） -->
    <div v-if="activeTab === 'online'" class="flex items-center gap-3 mb-4">
      <span class="text-sm font-medium" :style="{ color: 'var(--text-secondary)' }">目标版本：</span>
      <select
        v-model="targetVersion"
        class="rounded-lg px-3 py-2 text-sm outline-none min-w-[160px]"
        :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-primary)' }"
      >
        <option value="" disabled>选择已安装版本</option>
        <option v-for="v in installedVersions" :key="v.name" :value="v.name">{{ v.name }}</option>
      </select>
      <span v-if="installedVersions.length === 0" class="text-xs" :style="{ color: 'var(--danger)' }">
        暂无已安装版本，请先下载游戏
      </span>
    </div>

    <div class="flex-1 overflow-y-auto pb-4">

      <!-- ==================== 模组详情页 ==================== -->
      <div v-if="detailMod" class="space-y-5">
        <!-- 返回按钮 + 标题 -->
        <div class="flex items-center gap-3">
          <button class="flex items-center gap-1 rounded-lg px-3 py-1.5 text-sm transition-all active:scale-95"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
            @click="backToList">
            <span class="text-lg leading-none">←</span> 返回
          </button>
          <h1 class="text-lg font-bold" :style="{ color: 'var(--text-primary)' }">模组详情</h1>
        </div>

        <!-- 基本信息卡片 -->
        <div class="rounded-xl p-5 space-y-3" :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
          <div class="flex items-start gap-4">
            <img v-if="detailMod.logo_url" :src="detailMod.logo_url" :alt="detailMod.name"
              class="h-20 w-20 flex-shrink-0 rounded-xl object-cover" @error="$event.target.style.display='none'" />
            <div v-else class="h-20 w-20 flex-shrink-0 rounded-xl flex items-center justify-center text-2xl"
              :style="{ background: 'var(--bg-tertiary)' }">📦</div>
            <div class="min-w-0 flex-1">
              <h2 class="text-xl font-bold" :style="{ color: 'var(--text-primary)' }">{{ detailMod.name }}</h2>
              <p class="text-sm mt-1" :style="{ color: 'var(--text-muted)' }">
                {{ detailMod.author }} · {{ formatDownloads(detailMod.downloads_count) }} 下载
              </p>
              <p class="text-sm mt-3 leading-relaxed" :style="{ color: 'var(--text-secondary)' }">{{ detailMod.summary }}</p>
              <div class="mt-3 flex flex-wrap gap-1.5">
                <span v-for="l in splitCategories(detailMod.categories_list).loaders" :key="l"
                  class="rounded px-2 py-0.5 text-xs font-medium"
                  :style="{ background: 'var(--accent-600)' + '33', color: 'var(--accent-400)' }">{{ l }}</span>
                <span v-for="c in splitCategories(detailMod.categories_list).funcs" :key="c"
                  class="rounded px-2 py-0.5 text-xs"
                  :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }">{{ c }}</span>
              </div>
            </div>
          </div>
        </div>

        <!-- 版本列表 -->
        <div>
          <div class="flex items-center gap-2 mb-3">
            <h3 class="text-base font-semibold" :style="{ color: 'var(--text-primary)' }">可用版本</h3>
            <span class="text-xs rounded-full px-2 py-0.5" :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }">{{ detailVersions.length }} 个版本</span>
          </div>

          <!-- 加载中 -->
          <div v-if="loadingDetail" class="flex justify-center py-12">
            <div class="h-8 w-8 animate-spin rounded-full border-4" :style="{ borderColor: 'var(--bg-tertiary)', borderTopColor: 'var(--accent-500)' }"></div>
          </div>

          <!-- 版本列表 -->
          <div v-else class="space-y-2">
            <div v-for="ver in detailVersions" :key="ver.id"
              class="rounded-xl p-4 transition-all"
              :style="{
                background: 'var(--bg-secondary)',
                border: versionBestMatch(ver) === 2 ? '2px solid var(--accent-400)' : versionBestMatch(ver) === 1 ? '1px solid var(--accent-600)' : '1px solid var(--border-color)',
                opacity: versionBestMatch(ver) === 0 ? 0.55 : 1,
              }">
              <div class="flex items-start justify-between gap-4">
                <div class="min-w-0 flex-1">
                  <!-- 版本号 + 匹配标签 -->
                  <div class="flex items-center gap-2 flex-wrap">
                    <span class="font-mono text-sm font-semibold" :style="{ color: 'var(--text-primary)' }">v{{ ver.version_number }}</span>
                    <span v-if="versionBestMatch(ver) === 2"
                      class="rounded px-2 py-0.5 text-[10px] font-bold" :style="{ background: 'var(--accent-600)', color: '#fff' }">最佳匹配</span>
                    <span v-else-if="versionBestMatch(ver) === 1"
                      class="rounded px-2 py-0.5 text-[10px]" :style="{ background: 'var(--accent-600)' + '33', color: 'var(--accent-400)' }">版本匹配</span>
                    <span class="text-xs" :style="{ color: 'var(--text-muted)' }">{{ ver.date_published.slice(0, 10) }}</span>
                  </div>
                  <!-- 支持的平台 -->
                  <div class="mt-1.5 flex flex-wrap gap-1">
                    <span v-for="gv in ver.game_versions" :key="gv"
                      class="rounded px-1.5 py-0.5 text-[10px] font-mono"
                      :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }">{{ gv }}</span>
                    <span class="mx-1" :style="{ color: 'var(--text-muted)' }">|</span>
                    <span v-for="ld in ver.loaders" :key="ld"
                      class="rounded px-1.5 py-0.5 text-[10px] font-medium"
                      :style="{ background: 'var(--accent-600)' + '22', color: 'var(--accent-400)' }">{{ ld }}</span>
                  </div>
                </div>

                <!-- 文件列表 -->
                <div class="flex flex-col items-end gap-1.5 flex-shrink-0">
                  <div v-for="file in ver.files" :key="file.file_name" class="flex items-center gap-2">
                    <span class="text-xs" :style="{ color: 'var(--text-muted)' }">{{ formatSize(file.file_size) }}</span>
                    <button v-if="installingVersionId !== ver.id"
                      class="flex items-center gap-1 rounded-lg px-3 py-1.5 text-xs font-medium text-white transition-all active:scale-95"
                      :style="{ background: 'var(--accent-600)' }"
                      @click="installVersionFile(ver, file)">
                      <ArrowDownTrayIcon class="h-3.5 w-3.5" />安装
                    </button>
                    <!-- 安装进度 -->
                    <div v-else class="w-36 space-y-1">
                      <div class="h-1 rounded-full overflow-hidden" :style="{ background: 'var(--bg-tertiary)' }">
                        <div class="h-full rounded-full transition-all"
                          :style="{
                            width: installProgress.total_bytes > 0 ? Math.min(100, (installProgress.downloaded_bytes / installProgress.total_bytes) * 100) + '%' : '30%',
                            background: 'var(--accent-500)',
                          }"></div>
                      </div>
                      <div class="text-[10px]" :style="{ color: 'var(--text-muted)' }">
                        {{ installProgress.total_bytes > 0 ? (installProgress.downloaded_bytes / 1048576).toFixed(1) + ' MB' : '准备中...' }}
                        {{ installProgress.speed > 0 ? ' · ' + (installProgress.speed / 1048576).toFixed(1) + ' MB/s' : '' }}
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- 关联模组 / 推荐安装 -->
        <div v-if="!loadingDeps || detailDeps.length">
          <div class="flex items-center gap-2 mb-3">
            <h3 class="text-base font-semibold" :style="{ color: 'var(--text-primary)' }">关联模组</h3>
            <span v-if="detailDeps.length" class="text-xs rounded-full px-2 py-0.5" :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }">{{ detailDeps.length }} 个</span>
          </div>

          <!-- 依赖加载中 -->
          <div v-if="loadingDeps" class="flex justify-center py-8">
            <div class="h-6 w-6 animate-spin rounded-full border-3" :style="{ borderColor: 'var(--bg-tertiary)', borderTopColor: 'var(--accent-500)' }"></div>
          </div>

          <!-- 无依赖 -->
          <div v-else-if="!detailDeps.length" class="text-xs py-4" :style="{ color: 'var(--text-muted)' }">该模组暂无关联推荐</div>

          <!-- 依赖列表 -->
          <div v-else class="grid grid-cols-1 sm:grid-cols-2 gap-2">
            <div v-for="dep in detailDeps" :key="dep.project_id"
              class="flex items-start gap-3 rounded-xl p-3 transition-all hover:opacity-90 cursor-pointer"
              :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }"
              @click="viewModDetail({ id: dep.project_id, name: dep.title, logo_url: dep.icon_url, summary: dep.description, author: dep.slug, downloads_count: 0, categories_list: [], latest_version: '' })">
              <img v-if="dep.icon_url" :src="dep.icon_url" :alt="dep.title"
                class="h-10 w-10 flex-shrink-0 rounded-lg object-cover" @error="$event.target.style.display='none'" />
              <div v-else class="h-10 w-10 flex-shrink-0 rounded-lg flex items-center justify-center text-lg"
                :style="{ background: 'var(--bg-tertiary)' }">📦</div>
              <div class="min-w-0 flex-1">
                <div class="flex items-center gap-1.5">
                  <h4 class="text-sm font-medium truncate" :style="{ color: 'var(--text-primary)' }">{{ dep.title }}</h4>
                  <span class="text-[10px] rounded px-1 py-0.5 flex-shrink-0"
                    :style="{ background: depTypeColor(dep.dependency_type) + '22', color: depTypeColor(dep.dependency_type) }">
                    {{ depTypeLabel(dep.dependency_type) }}
                  </span>
                </div>
                <p class="text-xs mt-0.5 line-clamp-1" :style="{ color: 'var(--text-muted)' }">{{ dep.description }}</p>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- ==================== 在线搜索 Tab ==================== -->
      <div v-else-if="activeTab === 'online'" class="space-y-5">

        <!-- 介绍 -->
        <div class="rounded-xl p-5 space-y-3" :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
          <div class="flex items-center gap-2">
            <CubeIcon class="h-5 w-5" :style="{ color: 'var(--accent-400)' }" />
            <h1 class="text-lg font-bold" :style="{ color: 'var(--text-primary)' }">在线模组搜索</h1>
          </div>
          <p class="text-sm" :style="{ color: 'var(--text-muted)' }">
            数据来自 Modrinth，安装后自动放入当前版本的 <code style="background:var(--bg-tertiary);padding:1px 6px;border-radius:4px">mods/</code> 目录
          </p>
        </div>

        <!-- 搜索栏 -->
        <div class="flex gap-3">
          <div class="relative flex-1">
            <MagnifyingGlassIcon class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2" :style="{ color: 'var(--text-muted)' }" />
            <input v-model="searchQuery" type="text" placeholder="搜索模组..."
              class="w-full rounded-lg py-2 pl-10 pr-4 text-sm outline-none"
              :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-primary)' }"
              @keyup.enter="doSearch" />
          </div>
          <button class="rounded-lg px-4 py-2 text-sm text-white transition-all active:scale-95"
            :style="{ background: 'var(--accent-600)' }" @click="doSearch">搜索</button>
          <button v-if="activeFilterCount > 0" class="flex items-center gap-1 rounded-lg px-3 py-2 text-sm transition-all active:scale-95"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--danger)' }" @click="clearFilters">
            <XCircleIcon class="h-4 w-4" />清除筛选</button>
        </div>

        <!-- 快捷筛选 -->
        <div class="space-y-3">
          <!-- 功能分类（多选） -->
          <div>
            <div class="text-xs mb-1.5 font-medium" :style="{ color: 'var(--text-muted)' }">功能分类</div>
            <div class="flex flex-wrap gap-1.5">
              <button v-for="cat in categories" :key="cat.slug"
                class="rounded-lg px-3 py-1.5 text-xs transition-all active:scale-95"
                :style="{
                  background: selectedCategories.includes(cat.slug) ? 'var(--accent-600)' : 'var(--bg-tertiary)',
                  color: selectedCategories.includes(cat.slug) ? '#fff' : 'var(--text-muted)',
                }"
                @click="toggleCategory(cat.slug)">{{ cat.name }}</button>
            </div>
          </div>

          <!-- 加载器（多选） -->
          <div>
            <div class="text-xs mb-1.5 font-medium" :style="{ color: 'var(--text-muted)' }">加载器</div>
            <div class="flex flex-wrap gap-1.5">
              <button v-for="l in loaders" :key="l.slug"
                class="rounded-lg px-3 py-1.5 text-xs transition-all active:scale-95"
                :style="{
                  background: selectedLoaders.includes(l.slug) ? 'var(--accent-600)' : 'var(--bg-tertiary)',
                  color: selectedLoaders.includes(l.slug) ? '#fff' : 'var(--text-muted)',
                }"
                @click="toggleLoader(l.slug)">{{ l.name }}</button>
            </div>
          </div>

          <!-- 排序与版本 -->
          <div class="flex items-center gap-3 flex-wrap">
            <div class="flex items-center gap-1.5">
              <span class="text-xs" :style="{ color: 'var(--text-muted)' }">版本：</span>
              <select v-model="selectedGameVersion" @change="fetchPage(1)"
                class="rounded-lg px-2.5 py-1.5 text-xs outline-none"
                :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-primary)' }">
                <option :value="null">全部版本</option>
                <option value="1.21">1.21</option>
                <option value="1.20">1.20</option>
                <option value="1.19">1.19</option>
                <option value="1.18">1.18</option>
                <option value="1.17">1.17</option>
                <option value="1.16">1.16</option>
                <option value="1.15">1.15</option>
                <option value="1.14">1.14</option>
                <option value="1.12">1.12</option>
              </select>
            </div>
            <div class="flex items-center gap-1.5">
              <span class="text-xs" :style="{ color: 'var(--text-muted)' }">排序：</span>
              <select v-model="sortBy" @change="fetchPage(1)"
                class="rounded-lg px-2.5 py-1.5 text-xs outline-none"
                :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-primary)' }">
                <option v-for="o in sortOptions" :key="o.value" :value="o.value">{{ o.name }}</option>
              </select>
            </div>
          </div>

          <!-- 已选筛选标签 -->
          <div v-if="selectedCategories.length || selectedLoaders.length || selectedGameVersion" class="flex flex-wrap items-center gap-1.5">
            <span class="text-xs" :style="{ color: 'var(--text-muted)' }">已选：</span>
            <span v-for="slug in selectedCategories" :key="'cat-'+slug"
              class="inline-flex items-center gap-1 rounded-md px-2 py-1 text-xs"
              :style="{ background: 'var(--accent-600)'+'22', color: 'var(--accent-400)' }">
              {{ categories.find(c => c.slug === slug)?.name || slug }}
              <button class="hover:opacity-70" @click="removeFilter('cat', slug)">&times;</button>
            </span>
            <span v-for="slug in selectedLoaders" :key="'ld-'+slug"
              class="inline-flex items-center gap-1 rounded-md px-2 py-1 text-xs"
              :style="{ background: 'var(--accent-600)'+'22', color: 'var(--accent-400)' }">
              {{ loaders.find(l => l.slug === slug)?.name || slug }}
              <button class="hover:opacity-70" @click="removeFilter('loader', slug)">&times;</button>
            </span>
            <span v-if="selectedGameVersion"
              class="inline-flex items-center gap-1 rounded-md px-2 py-1 text-xs"
              :style="{ background: 'var(--accent-600)'+'22', color: 'var(--accent-400)' }">
              {{ selectedGameVersion }}
              <button class="hover:opacity-70" @click="removeFilter('version', null)">&times;</button>
            </span>
          </div>
        </div>

        <!-- 计数 -->
        <div class="text-sm" :style="{ color: 'var(--text-muted)' }">
          第 {{ localPage }}/{{ totalPages }} 页 · {{ totalCount }} 条结果
        </div>

        <!-- 加载中 -->
        <div v-if="loadingOnline" class="flex justify-center py-12">
          <div class="h-8 w-8 animate-spin rounded-full border-4" :style="{ borderColor: 'var(--bg-tertiary)', borderTopColor: 'var(--accent-500)' }"></div>
        </div>

        <!-- 模组列表 -->
        <div v-else-if="modResults.length" class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
          <div v-for="mod in modResults" :key="mod.id"
            class="flex flex-col rounded-xl overflow-hidden transition-all hover:opacity-95 cursor-pointer"
            :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }"
            @click="viewModDetail(mod)">
            <div class="p-4 pb-2">
              <div class="flex items-start gap-3">
                <img v-if="mod.logo_url" :src="mod.logo_url" :alt="mod.name"
                  class="h-14 w-14 flex-shrink-0 rounded-lg object-cover" @error="$event.target.style.display='none'" />
                <div v-else class="h-14 w-14 flex-shrink-0 rounded-lg flex items-center justify-center text-xl"
                  :style="{ background: 'var(--bg-tertiary)' }">📦</div>
                <div class="min-w-0 flex-1">
                  <h3 class="truncate text-sm font-semibold" :style="{ color: 'var(--text-primary)' }">{{ mod.name }}</h3>
                  <p class="text-xs mt-0.5" :style="{ color: 'var(--text-muted)' }">
                    {{ mod.author }} · {{ formatDownloads(mod.downloads_count) }} 下载
                  </p>
                  <div class="mt-1.5 flex flex-wrap gap-1">
                    <span v-for="l in splitCategories(mod.categories_list).loaders" :key="l"
                      class="rounded px-1.5 py-0.5 text-[10px] font-medium"
                      :style="{ background: 'var(--accent-600)' + '33', color: 'var(--accent-400)' }">{{ l }}</span>
                  </div>
                </div>
              </div>
            </div>
            <div class="px-4 flex flex-wrap gap-1">
              <span v-for="c in splitCategories(mod.categories_list).funcs.slice(0, 4)" :key="c"
                class="rounded px-1.5 py-0.5 text-[10px]"
                :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }">{{ c }}</span>
            </div>
            <p class="px-4 mt-2 text-xs line-clamp-2 flex-1" :style="{ color: 'var(--text-muted)', opacity: 0.8 }">{{ mod.summary }}</p>
            <div class="px-4 mt-1.5 mb-2">
              <span class="text-[10px] font-mono" :style="{ color: 'var(--text-muted)', opacity: 0.6 }">支持 {{ mod.latest_version || '多版本' }}</span>
            </div>

            <!-- 安装按钮 + 进度条 -->
            <div class="px-4 pb-4 mt-auto">
              <div v-if="installingModId === mod.id" class="space-y-2">
                <div class="h-1.5 rounded-full overflow-hidden" :style="{ background: 'var(--bg-tertiary)' }">
                  <div class="h-full rounded-full transition-all duration-200"
                    :style="{
                      width: installProgress.total_bytes > 0 ? Math.min(100, (installProgress.downloaded_bytes / installProgress.total_bytes) * 100) + '%' : '30%',
                      background: 'var(--accent-500)',
                    }"></div>
                </div>
                <div class="flex justify-between text-xs" :style="{ color: 'var(--text-muted)' }">
                  <span>{{ installProgress.total_bytes > 0 ? (installProgress.downloaded_bytes / 1048576).toFixed(1) + ' MB' : '准备中...' }}</span>
                  <span>{{ installProgress.speed > 0 ? (installProgress.speed / 1048576).toFixed(1) + ' MB/s' : '' }}</span>
                </div>
              </div>
              <button v-else class="w-full flex items-center justify-center gap-1.5 rounded-lg py-2 text-xs font-medium text-white transition-all active:scale-95"
                :style="{ background: 'var(--accent-600)' }" @click="viewModDetail(mod)">
                <ArrowDownTrayIcon class="h-3.5 w-3.5" />查看详情</button>
            </div>
          </div>
        </div>
        <div v-else class="rounded-xl p-8 text-center text-sm" :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }">暂无结果</div>
      </div>

      <!-- ==================== 已安装 Tab ==================== -->
      <div v-else class="space-y-3">
        <div v-if="loadingInstalled" class="flex justify-center py-12">
          <div class="h-8 w-8 animate-spin rounded-full border-4" :style="{ borderColor: 'var(--bg-tertiary)', borderTopColor: 'var(--accent-500)' }"></div>
        </div>

        <div v-else-if="!groupedVersions.length" class="rounded-xl p-8 text-center text-sm" :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }">
          <FolderOpenIcon class="h-10 w-10 mx-auto mb-3 opacity-30" />
          暂无安装的模组
        </div>

        <!-- 按版本分组 -->
        <div v-else v-for="ver in groupedVersions" :key="ver"
          class="rounded-xl overflow-hidden"
          :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
          <!-- 版本头部 -->
          <div class="flex items-center gap-2 px-4 py-3 border-b" :style="{ borderColor: 'var(--border-color)' }">
            <CubeIcon class="h-4 w-4 flex-shrink-0" :style="{ color: 'var(--accent-400)' }" />
            <h3 class="text-sm font-semibold flex-1" :style="{ color: 'var(--text-primary)' }">Minecraft {{ ver }}</h3>
            <span class="text-xs rounded-full px-2 py-0.5" :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }">
              {{ versionModGroups[ver].length }} 个模组
            </span>
            <button
              class="flex items-center gap-1 rounded-lg px-3 py-1.5 text-xs transition-all active:scale-95"
              :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
              @click="openModsFolder(ver)" title="打开模组文件夹">
              <FolderOpenIcon class="h-3.5 w-3.5" />打开文件夹
            </button>
          </div>

          <!-- 该版本的模组列表 -->
          <div class="divide-y" :style="{ borderColor: 'var(--border-color)' }">
            <div v-for="mod in versionModGroups[ver]" :key="mod.file_path"
              class="flex items-center gap-4 px-4 py-3 transition-all"
              :style="{ opacity: mod.disabled ? 0.6 : 1 }">
              <!-- 图标 -->
              <div class="h-10 w-10 flex-shrink-0 rounded-lg flex items-center justify-center"
                :style="{ background: mod.disabled ? 'var(--bg-tertiary)' : 'var(--accent-600)' + '22' }">
                <CubeIcon class="h-5 w-5" :style="{ color: mod.disabled ? 'var(--text-muted)' : 'var(--accent-400)' }" />
              </div>

              <!-- 信息 -->
              <div class="flex-1 min-w-0">
                <div class="flex items-center gap-2">
                  <h3 class="truncate text-sm font-medium" :style="{ color: 'var(--text-primary)' }">{{ mod.mod_name }}</h3>
                  <span v-if="mod.mod_version !== '-'" class="text-xs font-mono rounded px-1.5 py-0.5"
                    :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }">v{{ mod.mod_version }}</span>
                  <span v-if="mod.disabled" class="text-xs rounded px-1.5 py-0.5"
                    :style="{ background: '#ef444433', color: '#ef4444' }">已禁用</span>
                </div>
                <p class="text-xs mt-0.5" :style="{ color: 'var(--text-muted)' }">{{ mod.file_name }} · {{ formatSize(mod.file_size) }}</p>
              </div>

              <!-- 操作按钮 -->
              <div class="flex items-center gap-1.5 flex-shrink-0">
                <button v-if="mod.disabled"
                  class="rounded-lg px-3 py-1.5 text-xs font-medium transition-all active:scale-95 flex items-center gap-1"
                  :style="{ background: '#22c55e33', color: '#22c55e' }"
                  @click="toggleMod(mod)">
                  <CheckCircleIcon class="h-3.5 w-3.5" />启用
                </button>
                <button v-else
                  class="rounded-lg px-3 py-1.5 text-xs font-medium transition-all active:scale-95 flex items-center gap-1"
                  :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
                  @click="toggleMod(mod)">
                  <XCircleIcon class="h-3.5 w-3.5" />禁用
                </button>
                <button
                  class="rounded-lg px-3 py-1.5 text-xs font-medium transition-all active:scale-95 flex items-center gap-1"
                  :style="{ background: '#ef444433', color: '#ef4444' }"
                  @click="deleteModItem(mod)">
                  <TrashIcon class="h-3.5 w-3.5" />删除
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 右侧分页（仅在线搜索） -->
    <div v-if="activeTab === 'online' && totalPages > 1"
      class="fixed right-4 top-1/2 z-40 flex -translate-y-1/2 flex-col items-center gap-2 rounded-xl px-2 py-3 shadow-2xl backdrop-blur-md"
      :style="{ background: 'var(--bg-secondary)' + 'ee', border: '1px solid var(--border-color)' }">
      <button class="flex h-7 w-7 items-center justify-center rounded-lg text-xs transition-all active:scale-90"
        :style="{ color: 'var(--text-muted)' }" :disabled="localPage <= 1" @click="fetchPage(1)">⟪</button>
      <button class="flex h-7 w-7 items-center justify-center rounded-lg text-xs transition-all active:scale-90"
        :style="{ color: 'var(--text-muted)' }" :disabled="localPage <= 1" @click="fetchPage(localPage - 1)">⟨</button>
      <div class="my-1 flex flex-col items-center gap-1.5">
        <button v-for="p in pageButtons" :key="p"
          class="flex h-8 w-8 items-center justify-center rounded-lg text-sm font-medium transition-all active:scale-90"
          :style="p === localPage ? { background: 'var(--accent-600)', color: '#fff' } : { color: 'var(--text-muted)' }"
          @click="fetchPage(p)">{{ p }}</button>
      </div>
      <button class="flex h-7 w-7 items-center justify-center rounded-lg text-xs transition-all active:scale-90"
        :style="{ color: 'var(--text-muted)' }" :disabled="localPage >= totalPages" @click="fetchPage(localPage + 1)">⟩</button>
      <button class="flex h-7 w-7 items-center justify-center rounded-lg text-xs transition-all active:scale-90"
        :style="{ color: 'var(--text-muted)' }" :disabled="localPage >= totalPages" @click="fetchPage(totalPages)">⟫</button>
      <div class="mt-1 text-[10px] text-center" :style="{ color: 'var(--text-muted)' }">{{ localPage }}/{{ totalPages }}</div>
    </div>
  </div>
</template>
