<script setup>
import { ref, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { ArrowUpTrayIcon, GlobeAltIcon, CubeIcon } from "@heroicons/vue/24/outline";

import { useAppStore } from "../stores/index";

const store = useAppStore();
const installDir = ref("");
const activeTab = ref("local");
const curseforgeId = ref("");
const installing = ref(false);
const progress = ref(null);
let unlisten = null;

async function importLocalZip() {
  try {
    const selected = await open({
      multiple: false,
      filters: [{ name: "ZIP / MRPACK 组合包", extensions: ["zip", "mrpack"] }],
    });
    if (!selected) return;

    installing.value = true;
    progress.value = { message: "开始安装...", progress: 0 };

    const result = await invoke("install_pack_from_zip", {
      zipPath: selected,
      versionDir: installDir.value,
    });
    store.toastSuccess(result);
  } catch (e) {
    store.toastError("安装失败: " + e);
  } finally {
    installing.value = false;
    progress.value = null;
  }
}

async function installFromCurseforge() {
  if (!curseforgeId.value) {
    store.toastError("请输入 CurseForge 项目 ID");
    return;
  }

  installing.value = true;
  progress.value = { message: "正在连接 CurseForge...", progress: 0 };

  try {
    const result = await invoke("install_pack_from_curseforge", {
      projectId: parseInt(curseforgeId.value),
      versionDir: installDir.value,
    });
    store.toastSuccess(result);
  } catch (e) {
    store.toastError("安装失败: " + e);
  } finally {
    installing.value = false;
    progress.value = null;
  }
}

onMounted(async () => {
  installDir.value = await invoke("get_default_install_dir");

  unlisten = await listen("pack-progress", (event) => {
    progress.value = event.payload;
  });
});

onUnmounted(() => {
  if (unlisten) unlisten();
});
</script>

<template>
  <div class="p-6 space-y-6">
    <h1 class="text-lg font-bold text-heading">组合包安装</h1>

    <!-- Tabs -->
    <div class="flex gap-1 rounded-lg bg-surface p-1">
      <button
        class="flex-1 rounded-md px-4 py-2 text-sm font-medium transition-colors"
        :class="activeTab === 'local' ? 'bg-accent-600 text-heading' : 'text-faded hover:text-heading'"
        @click="activeTab = 'local'"
      >
        本地导入
      </button>
      <button
        class="flex-1 rounded-md px-4 py-2 text-sm font-medium transition-colors"
        :class="activeTab === 'curseforge' ? 'bg-accent-600 text-heading' : 'text-faded hover:text-heading'"
        @click="activeTab = 'curseforge'"
      >
        CurseForge ID
      </button>
    </div>

    <!-- 进度条 -->
    <div v-if="progress" class="rounded-lg bg-surface p-4">
      <div class="mb-2 flex justify-between text-sm">
        <span class="text-body">{{ progress.message }}</span>
        <span class="text-faded">{{ progress.progress }}%</span>
      </div>
      <div class="h-2 overflow-hidden rounded-full bg-elevated">
        <div
          class="h-full rounded-full bg-accent-500 transition-all duration-300"
          :style="{ width: progress.progress + '%' }"
        ></div>
      </div>
    </div>

    <!-- 本地导入 -->
    <div v-if="activeTab === 'local'" class="rounded-lg bg-surface p-8 text-center">
      <CubeIcon class="h-12 w-12 mx-auto mb-4 text-accent-400 opacity-60" />
      <p class="mb-3 text-body font-medium">支持 CurseForge / Modrinth 标准格式组合包</p>
      <p class="mb-4 text-sm text-faded">自动解析 manifest，下载清单模组并应用覆盖文件</p>
      <p class="mb-6 text-xs text-faded/60">也支持无清单的传统 ZIP 包（按文件名启发式分类）</p>
      <button
        class="inline-flex items-center gap-2 rounded-lg bg-accent-600 px-6 py-3 text-heading hover:bg-accent-700 disabled:opacity-40 transition-colors"
        :disabled="installing"
        @click="importLocalZip"
      >
        <ArrowUpTrayIcon class="h-5 w-5" />
        {{ installing ? '安装中...' : '选择 .zip / .mrpack 文件' }}
      </button>
    </div>

    <!-- CurseForge ID -->
    <div v-else class="rounded-lg bg-surface p-8">
      <GlobeAltIcon class="h-12 w-12 mx-auto mb-4 text-accent-400 opacity-60" />
      <p class="mb-4 text-body font-medium">输入 CurseForge 项目 ID 安装组合包</p>
      <div class="flex gap-3">
        <input
          v-model="curseforgeId"
          type="number"
          placeholder="例如: 283105"
          class="flex-1 rounded-lg bg-elevated px-4 py-2.5 text-sm text-heading placeholder:text-faded outline-none focus:ring-2 focus:ring-accent-500"
        />
        <button
          class="inline-flex items-center gap-2 rounded-lg bg-accent-600 px-6 py-2.5 text-heading hover:bg-accent-700 disabled:opacity-40 transition-colors"
          :disabled="installing || !curseforgeId"
          @click="installFromCurseforge"
        >
          <GlobeAltIcon class="h-5 w-5" />
          安装
        </button>
      </div>
    </div>
  </div>
</template>
