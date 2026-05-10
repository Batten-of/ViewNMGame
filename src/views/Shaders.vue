<script setup>
import { ref, onMounted, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useAppStore } from "../stores/index";
import {
  MagnifyingGlassIcon, ArrowDownTrayIcon, ArrowPathIcon,
  SunIcon, FolderOpenIcon, TrashIcon,
  CheckCircleIcon, XCircleIcon,
} from "@heroicons/vue/24/outline";

const store = useAppStore();

const installedVersions = ref([]);
const targetVersion = ref("");
const installDir = ref("");
const activeTab = ref("online");

// 在线搜索
const searchQuery = ref("");
const selectedGameVersion = ref(null);
const selectedLoaders = ref([]);
const modResults = ref([]);
const totalCount = ref(0);
const loadingOnline = ref(false);
const localPage = ref(1);
const PAGE_SIZE = 20;

// 已安装
const installedFiles = ref([]);
const loadingInstalled = ref(false);

async function loadVersions() {
  try {
    installDir.value = await invoke("get_default_install_dir");
    installedVersions.value = await invoke("get_downloaded_items", { installDir: installDir.value });
    if (installedVersions.value.length > 0 && !targetVersion.value) targetVersion.value = installedVersions.value[0].name;
  } catch (_) { store.toastError("加载版本失败"); }
}

async function loadInstalled() {
  if (!targetVersion.value) return;
  loadingInstalled.value = true;
  try {
    const vd = installDir.value + "/MC_versions/" + targetVersion.value;
    installedFiles.value = await invoke("get_installed_files", { versionDir: vd, subDir: "shaderpacks" });
  } catch (_) { installedFiles.value = []; }
  finally { loadingInstalled.value = false; }
}

async function searchShaders(page) {
  if (page) localPage.value = page;
  loadingOnline.value = true;
  try {
    const resp = await invoke("search_mods", {
      searchFilter: searchQuery.value.trim() || null,
      gameVersion: selectedGameVersion.value || null,
      projectType: "shader",
      categorySlug: null,
      categorySlugs: null,
      loaderSlugs: selectedLoaders.value.length ? selectedLoaders.value : null,
      sort: null,
      offset: (localPage.value - 1) * PAGE_SIZE,
    });
    modResults.value = resp.results || [];
    totalCount.value = resp.total_count || 0;
  } catch (_) { modResults.value = []; }
  finally { loadingOnline.value = false; }
}

function toMajorMinor(ver) {
  const v = extractGameVersion(ver);
  const parts = (v || "").split(".");
  return parts.length >= 2 ? parts[0] + "." + parts[1] : v;
}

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

function detectLoader(name) {
  if (!name) return null;
  if (name.startsWith("fabric-loader-")) return "fabric";
  if (name.startsWith("quilt-loader-")) return "quilt";
  if (name.includes("-forge-")) return "forge";
  if (name.includes("-neoforge-")) return "neoforge";
  return null;
}

watch(targetVersion, (ver) => {
  if (!ver) return;
  selectedGameVersion.value = toMajorMinor(extractGameVersion(ver));
  selectedLoaders.value = ["iris"];
  searchShaders(1);
});

async function install(item) {
  if (!targetVersion.value) { store.toastError("请选择目标版本"); return; }
  try {
    const vd = installDir.value + "/MC_versions/" + targetVersion.value;
    const result = await invoke("install_to_directory", {
      modId: item.id, gameVersionStr: extractGameVersion(targetVersion.value),
      versionDir: vd, subDir: "shaderpacks", loader: "iris",
    });
    store.toastSuccess(result);
    if (activeTab.value === "installed") await loadInstalled();
  } catch (e) { store.toastError("安装失败: " + e); }
}

async function toggleFile(file) {
  try {
    const result = await invoke("toggle_mod", { filePath: file.file_path, enable: file.disabled });
    store.toastSuccess(result);
    await loadInstalled();
  } catch (e) { store.toastError("操作失败: " + e); }
}

async function deleteFile(file) {
  if (!confirm(`确定删除 "${file.file_name}"？`)) return;
  try {
    const result = await invoke("delete_mod", { filePath: file.file_path });
    store.toastSuccess(result);
    await loadInstalled();
  } catch (e) { store.toastError("删除失败: " + e); }
}

function formatSize(b) {
  if (b >= 1048576) return (b / 1048576).toFixed(1) + " MB";
  if (b >= 1024) return (b / 1024).toFixed(0) + " KB";
  return b + " B";
}

onMounted(async () => { await loadVersions(); await searchShaders(1); });
</script>

<template>
  <div class="flex h-full flex-col p-6">
    <!-- Tabs -->
    <div class="flex gap-1 rounded-lg p-1 mb-4" :style="{ background: 'var(--bg-secondary)' }">
      <button class="flex-1 rounded-md px-4 py-2 text-sm font-medium transition-all"
        :style="activeTab === 'online' ? { background: 'var(--accent-600)', color: '#fff' } : { color: 'var(--text-muted)' }"
        @click="activeTab = 'online'">在线浏览</button>
      <button class="flex-1 rounded-md px-4 py-2 text-sm font-medium transition-all"
        :style="activeTab === 'installed' ? { background: 'var(--accent-600)', color: '#fff' } : { color: 'var(--text-muted)' }"
        @click="activeTab = 'installed'; loadInstalled()">本地管理<span v-if="installedFiles.length" class="ml-1 text-xs opacity-75">({{ installedFiles.length }})</span></button>
    </div>

    <!-- 版本选择 -->
    <div class="flex items-center gap-3 mb-4">
      <span class="text-sm" :style="{ color: 'var(--text-secondary)' }">目标版本：</span>
      <select v-model="targetVersion" class="rounded-lg px-3 py-2 text-sm outline-none min-w-[160px]"
        :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-primary)' }"
        @change="activeTab === 'installed' && loadInstalled()">
        <option value="" disabled>选择版本</option>
        <option v-for="v in installedVersions" :key="v.name" :value="v.name">{{ v.name }}</option>
      </select>
    </div>

    <div class="flex-1 overflow-y-auto pb-4">
      <!-- 在线 -->
      <div v-if="activeTab === 'online'" class="space-y-4">
        <div class="flex gap-3">
          <div class="relative flex-1">
            <MagnifyingGlassIcon class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2" :style="{ color: 'var(--text-muted)' }" />
            <input v-model="searchQuery" type="text" placeholder="搜索光影..."
              class="w-full rounded-lg py-2 pl-10 pr-4 text-sm outline-none"
              :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-primary)' }"
              @keyup.enter="searchShaders(1)" />
          </div>
          <button class="rounded-lg px-4 py-2 text-sm text-white transition-all active:scale-95"
            :style="{ background: 'var(--accent-600)' }" :disabled="loadingOnline" @click="searchShaders(1)">搜索</button>
        </div>

        <div class="text-xs" :style="{ color: 'var(--text-muted)' }">共 {{ totalCount }} 个结果</div>

        <div v-if="loadingOnline" class="flex justify-center py-12">
          <div class="h-8 w-8 animate-spin rounded-full border-4" :style="{ borderColor: 'var(--bg-tertiary)', borderTopColor: 'var(--accent-500)' }"></div>
        </div>

        <div v-else-if="modResults.length" class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
          <div v-for="item in modResults" :key="item.id"
            class="rounded-xl overflow-hidden transition-all hover:opacity-95"
            :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
            <div class="p-4">
              <div class="flex items-start gap-3">
                <img v-if="item.logo_url" :src="item.logo_url" class="h-14 w-14 rounded-lg object-cover" @error="$event.target.style.display='none'" />
                <div v-else class="h-14 w-14 rounded-lg flex items-center justify-center text-xl" :style="{ background: 'var(--bg-tertiary)' }">🌅</div>
                <div class="min-w-0 flex-1">
                  <h3 class="truncate text-sm font-semibold" :style="{ color: 'var(--text-primary)' }">{{ item.name }}</h3>
                  <p class="text-xs mt-0.5" :style="{ color: 'var(--text-muted)' }">{{ item.author }}</p>
                </div>
              </div>
              <p class="mt-2 text-xs line-clamp-2" :style="{ color: 'var(--text-muted)', opacity: 0.8 }">{{ item.summary }}</p>
            </div>
            <div class="px-4 pb-4">
              <button class="w-full flex items-center justify-center gap-1.5 rounded-lg py-2 text-xs font-medium text-white transition-all active:scale-95"
                :style="{ background: 'var(--accent-600)' }" @click="install(item)">
                <ArrowDownTrayIcon class="h-3.5 w-3.5" />安装至 {{ targetVersion || '未选择' }}</button>
            </div>
          </div>
        </div>
        <div v-else class="rounded-xl p-8 text-center text-sm" :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }">暂无结果</div>
      </div>

      <!-- 已安装 -->
      <div v-else class="space-y-2">
        <div v-if="!targetVersion" class="rounded-xl p-8 text-center text-sm" :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }">请选择目标版本</div>
        <div v-else-if="loadingInstalled" class="flex justify-center py-12"><div class="h-6 w-6 animate-spin rounded-full border-2" :style="{ borderColor: 'var(--bg-tertiary)', borderTopColor: 'var(--accent-500)' }"></div></div>
        <div v-else-if="!installedFiles.length" class="rounded-xl p-8 text-center text-sm" :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }">
          <SunIcon class="h-10 w-10 mx-auto mb-3 opacity-30" />暂无光影文件
        </div>
        <div v-else>
          <div class="text-sm mb-2" :style="{ color: 'var(--text-muted)' }">共 {{ installedFiles.length }} 个文件</div>
          <div v-for="file in installedFiles" :key="file.file_path"
            class="flex items-center gap-4 rounded-xl p-4 transition-all"
            :style="{ background: file.disabled ? 'var(--bg-primary)' : 'var(--bg-secondary)', border: '1px solid var(--border-color)', opacity: file.disabled ? 0.6 : 1 }">
            <SunIcon class="h-5 w-5 flex-shrink-0" :style="{ color: 'var(--accent-400)' }" />
            <div class="flex-1 min-w-0">
              <h3 class="truncate text-sm font-medium" :style="{ color: 'var(--text-primary)' }">{{ file.file_name }}</h3>
              <p class="text-xs mt-0.5" :style="{ color: 'var(--text-muted)' }">{{ formatSize(file.file_size) }}
                <span v-if="file.disabled" class="ml-2 rounded px-1.5 py-0.5 text-[10px]" :style="{ background: '#ef444433', color: '#ef4444' }">已禁用</span>
              </p>
            </div>
            <div class="flex items-center gap-1.5 flex-shrink-0">
              <button class="rounded-lg px-3 py-1.5 text-xs transition-all active:scale-95"
                :style="file.disabled ? { background: '#22c55e33', color: '#22c55e' } : { background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
                @click="toggleFile(file)">{{ file.disabled ? '启用' : '禁用' }}</button>
              <button class="rounded-lg px-3 py-1.5 text-xs transition-all active:scale-95"
                :style="{ background: '#ef444433', color: '#ef4444' }" @click="deleteFile(file)">删除</button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
