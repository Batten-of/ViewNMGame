<script setup>
import { ref, computed, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useAppStore } from "../stores/index";
import { ChevronDownIcon, ChevronRightIcon, PlusCircleIcon } from "@heroicons/vue/24/outline";

const appStore = useAppStore();
const manifest = ref(null);
const versions = ref([]);
const expandedGroups = ref({});
const selectedVersions = ref([]);
const addingToQueue = ref(false);
const groupPage = ref(1);
const GROUP_PAGE_SIZE = 8;

const versionGroups = computed(() => {
  const groups = {};
  if (!versions.value.length) return [];
  for (const v of versions.value) {
    const id = v.id || "";
    const major = id.split(".").slice(0, 2).join(".");
    if (!groups[major]) groups[major] = [];
    groups[major].push(v);
  }
  return Object.entries(groups).sort(([a], [b]) => {
    const pa = a.split(".").map(Number);
    const pb = b.split(".").map(Number);
    return (pb[0] || 0) - (pa[0] || 0) || (pb[1] || 0) - (pa[1] || 0);
  });
});

const totalGroupPages = computed(() => Math.max(1, Math.ceil(versionGroups.value.length / GROUP_PAGE_SIZE)));
const paginatedGroups = computed(() => {
  const start = (groupPage.value - 1) * GROUP_PAGE_SIZE;
  return versionGroups.value.slice(start, start + GROUP_PAGE_SIZE);
});

function goGroupPage(p) {
  if (p >= 1 && p <= totalGroupPages.value) {
    groupPage.value = p;
    expandedGroups.value = {};
  }
}

function toggleGroup(key) { expandedGroups.value[key] = !expandedGroups.value[key]; }

function toggleVersion(versionId) {
  const idx = selectedVersions.value.indexOf(versionId);
  if (idx >= 0) { selectedVersions.value.splice(idx, 1); }
  else { selectedVersions.value.push(versionId); }
}

async function addToQueue() {
  addingToQueue.value = true;
  try {
    for (const vid of selectedVersions.value) {
      try {
        const installDir = await invoke("get_default_install_dir");
        await invoke("ensure_jdk_for_version", { gameVersion: vid, installDir });
      } catch (e) {
        appStore.toastError("JDK 配置失败: " + e);
      }
      appStore.addToQueue(vid);
    }
  } finally { addingToQueue.value = false; }
}

function isRelease(v) { return v.type === "release"; }

onMounted(async () => {
  try {
    const data = await invoke("fetch_version_manifest");
    if (data?.versions) versions.value = data.versions;
  } catch (e) {
    appStore.toastError("获取版本列表失败，请检查网络连接");
    console.error("获取版本列表失败:", e);
  }
});
</script>

<template>
  <div class="p-6 space-y-4">
    <h1 class="text-lg font-bold" :style="{ color: 'var(--text-primary)' }">游戏版本下载</h1>

    <!-- 操作提示 -->
    <div class="rounded-xl p-4 text-sm leading-relaxed" :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)', color: 'var(--text-muted)' }">
      勾选需要的游戏版本，点击「添加到下载」加入下载队列。
      所有文件的下载进度请前往 <router-link to="/downloads" :style="{ color: 'var(--accent-400)' }">下载管理</router-link> 查看。
    </div>

    <!-- 操作栏 -->
    <div class="flex items-center justify-between">
      <span class="text-sm" :style="{ color: 'var(--text-muted)' }">已选 {{ selectedVersions.length }} 个版本</span>
      <button
        class="flex items-center gap-1.5 rounded-lg px-4 py-2 text-sm text-white transition-all active:scale-95"
        :style="{ background: 'var(--accent-600)' }"
        :disabled="!selectedVersions.length || addingToQueue"
        @click="addToQueue"
      >
        <PlusCircleIcon class="h-4 w-4" />
        {{ addingToQueue ? '添加中...' : '添加到下载' }}
      </button>
    </div>

    <!-- 版本列表 -->
    <div class="space-y-2">
      <div v-if="!versions.length" class="rounded-xl p-8 text-center text-sm" :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }">
        加载中...
      </div>
      <div v-for="[group, vers] in paginatedGroups" :key="group">
        <button
          class="flex w-full items-center gap-2 rounded-lg px-4 py-3 text-left transition-all"
          :style="{ background: 'var(--bg-secondary)' }"
          @click="toggleGroup(group)"
        >
          <component :is="expandedGroups[group] ? ChevronDownIcon : ChevronRightIcon"
            class="h-4 w-4" :style="{ color: 'var(--text-muted)' }" />
          <span class="font-medium" :style="{ color: 'var(--text-primary)' }">{{ group }}.x</span>
          <span class="text-xs" :style="{ color: 'var(--text-muted)' }">({{ vers.length }} 个版本)</span>
        </button>
        <div v-if="expandedGroups[group]" class="ml-4 mt-1 space-y-1">
          <label
            v-for="v in vers" :key="v.id"
            class="flex cursor-pointer items-center gap-3 rounded-lg px-4 py-2 transition-all"
            :style="{ background: 'var(--bg-tertiary)' }"
          >
            <input type="checkbox" :checked="selectedVersions.includes(v.id)"
              @change="toggleVersion(v.id)"
              class="h-4 w-4 rounded"
              :style="{ accentColor: 'var(--accent-500)' }" />
            <span class="text-sm" :style="{ color: 'var(--text-secondary)' }">{{ v.id }}</span>
            <span class="ml-auto rounded px-2 py-0.5 text-xs font-medium"
              :style="isRelease(v) ? { background: '#22c55e33', color: '#22c55e' } : { background: '#eab30833', color: '#eab308' }">
              {{ v.type }}
            </span>
            <span class="text-xs" :style="{ color: 'var(--text-muted)' }">
              {{ new Date(v.releaseTime).toLocaleDateString() }}
            </span>
          </label>
        </div>
      </div>
    </div>

    <!-- 版本分页 -->
    <div v-if="totalGroupPages > 1" class="flex items-center justify-center gap-1 pt-2">
      <button class="rounded-lg px-2.5 py-1.5 text-xs transition-all active:scale-90"
        :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }"
        :disabled="groupPage <= 1" @click="goGroupPage(1)">首页</button>
      <button class="rounded-lg px-2.5 py-1.5 text-xs transition-all active:scale-90"
        :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }"
        :disabled="groupPage <= 1" @click="goGroupPage(groupPage - 1)">上一页</button>
      <template v-for="p in totalGroupPages" :key="p">
        <button v-if="Math.abs(p - groupPage) <= 2 || p === 1 || p === totalGroupPages"
          class="min-w-[2rem] rounded-lg px-2 py-1.5 text-xs font-medium transition-all active:scale-90"
          :style="p === groupPage ? { background: 'var(--accent-600)', color: '#fff' } : { background: 'var(--bg-secondary)', color: 'var(--text-muted)' }"
          @click="goGroupPage(p)">{{ p }}</button>
        <span v-else-if="Math.abs(p - groupPage) === 3" class="text-xs px-1" :style="{ color: 'var(--text-muted)' }">…</span>
      </template>
      <button class="rounded-lg px-2.5 py-1.5 text-xs transition-all active:scale-90"
        :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }"
        :disabled="groupPage >= totalGroupPages" @click="goGroupPage(groupPage + 1)">下一页</button>
      <button class="rounded-lg px-2.5 py-1.5 text-xs transition-all active:scale-90"
        :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }"
        :disabled="groupPage >= totalGroupPages" @click="goGroupPage(totalGroupPages)">末页</button>
      <span class="ml-2 text-xs" :style="{ color: 'var(--text-muted)' }">{{ groupPage }}/{{ totalGroupPages }} 页</span>
    </div>
  </div>
</template>
