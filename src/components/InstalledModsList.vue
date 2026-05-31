<script setup>
import { CubeIcon, FolderOpenIcon, MagnifyingGlassIcon, CheckCircleIcon, XCircleIcon, TrashIcon } from "@heroicons/vue/24/outline";
import { formatSize } from "../utils/format";

defineProps({
  versionModGroups: { type: Object, default: () => ({}) },
  groupedVersions: { type: Array, default: () => [] },
  loadingInstalled: { type: Boolean, default: false },
});

const emit = defineEmits(["toggle", "delete", "open-folder", "browse"]);

defineExpose();
</script>

<template>
  <div class="space-y-3">
    <div v-if="loadingInstalled" class="flex justify-center py-12">
      <div class="h-8 w-8 animate-spin rounded-full border-4 border-elevated" style="border-top-color: var(--accent-500)"></div>
    </div>

    <div v-else-if="!groupedVersions.length" class="rounded-xl bg-surface p-8 text-center space-y-4">
      <FolderOpenIcon class="h-10 w-10 mx-auto text-faded/30" />
      <div>
        <p class="text-sm text-faded">还没有安装模组</p>
        <p class="text-xs mt-1 text-faded/70">切换到在线浏览标签，搜索并安装你喜欢的模组</p>
      </div>
      <button class="inline-flex items-center gap-1.5 rounded-lg bg-accent-600 px-5 py-2.5 text-sm font-medium text-heading transition-all active:scale-95"
        @click="emit('browse')">
        <MagnifyingGlassIcon class="h-4 w-4" />浏览模组
      </button>
    </div>

    <div v-else v-for="ver in groupedVersions" :key="ver"
      class="rounded-xl border border-edge bg-surface overflow-hidden">
      <div class="flex items-center gap-2 px-4 py-3 border-b border-edge">
        <CubeIcon class="h-4 w-4 flex-shrink-0 text-accent-400" />
        <h3 class="text-sm font-semibold flex-1 text-heading">Minecraft {{ ver }}</h3>
        <span class="text-xs rounded-full bg-elevated px-2 py-0.5 text-faded">
          {{ versionModGroups[ver].length }} 个模组
        </span>
        <button class="flex items-center gap-1 rounded-lg bg-elevated px-3 py-1.5 text-xs text-faded transition-all active:scale-95"
          @click="emit('open-folder', ver)" title="打开模组文件夹">
          <FolderOpenIcon class="h-3.5 w-3.5" />打开文件夹
        </button>
      </div>

      <div class="divide-y divide-edge">
        <div v-for="mod in versionModGroups[ver]" :key="mod.file_path"
          class="flex items-center gap-4 px-4 py-3 transition-all"
          :style="{ opacity: mod.disabled ? 0.6 : 1 }">
          <div class="h-10 w-10 flex-shrink-0 rounded-lg flex items-center justify-center"
            :style="{ background: mod.disabled ? 'var(--bg-tertiary)' : 'var(--accent-600)22' }">
            <CubeIcon class="h-5 w-5" :style="{ color: mod.disabled ? 'var(--text-muted)' : 'var(--accent-400)' }" />
          </div>
          <div class="flex-1 min-w-0">
            <div class="flex items-center gap-2">
              <h3 class="truncate text-sm font-medium text-heading">{{ mod.mod_name }}</h3>
              <span v-if="mod.mod_version !== '-'" class="text-xs font-mono rounded bg-elevated px-1.5 py-0.5 text-faded">v{{ mod.mod_version }}</span>
              <span v-if="mod.disabled" class="text-xs rounded bg-err/20 px-1.5 py-0.5 text-err">已禁用</span>
            </div>
            <p class="text-xs mt-0.5 text-faded">{{ mod.file_name }} · {{ formatSize(mod.file_size) }}</p>
          </div>
          <div class="flex items-center gap-1.5 flex-shrink-0">
            <button v-if="mod.disabled"
              class="rounded-lg px-3 py-1.5 text-xs font-medium transition-all active:scale-95 flex items-center gap-1 bg-ok/20 text-ok"
              @click="emit('toggle', mod)">
              <CheckCircleIcon class="h-3.5 w-3.5" />启用
            </button>
            <button v-else
              class="rounded-lg px-3 py-1.5 text-xs font-medium transition-all active:scale-95 flex items-center gap-1 bg-elevated text-faded"
              @click="emit('toggle', mod)">
              <XCircleIcon class="h-3.5 w-3.5" />禁用
            </button>
            <button class="rounded-lg px-3 py-1.5 text-xs font-medium transition-all active:scale-95 flex items-center gap-1 bg-err/20 text-err"
              @click="emit('delete', mod)">
              <TrashIcon class="h-3.5 w-3.5" />删除
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
