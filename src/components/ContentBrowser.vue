<script setup>
import { watch } from "vue";
import { useContentBrowser } from "../composables/useContentBrowser";
import RecommendBanner from "./RecommendBanner.vue";
import { MagnifyingGlassIcon, ArrowDownTrayIcon } from "@heroicons/vue/24/outline";
import Pagination from "./ui/Pagination.vue";

const props = defineProps({
  projectType: { type: String, required: true },   // "shader" | "resourcepack"
  subDir: { type: String, required: true },         // "shaderpacks" | "resourcepacks"
  loader: { type: String, default: null },           // default loader for install
  defaultLoaderSlugs: { type: Array, default: null }, // default loader filters for search
  onlineTabIcon: { type: Object, default: null },
  installedTabIcon: { type: Object, default: null },
  emptyIcon: { type: Object, default: null },
  searchPlaceholder: { type: String, default: "搜索..." },
  emptyTitle: { type: String, default: "暂无内容" },
  emptyDesc: { type: String, default: "切换到「在线浏览」标签搜索" },
  browseLabel: { type: String, default: "浏览" },
  disabledLabel: { type: String, default: "已禁用" },
});

const {
  installedVersions, targetVersion, installDir, activeTab,
  searchQuery, results, totalCount, loadingOnline,
  installingId, installProgress, showBanner, installedIdForBanner,
  installedFiles, loadingInstalled,
  loadInstalled, doSearch,
  install, toggleFile, deleteFile,
  extractGameVersion, detectLoader, formatSize, toMajorMinor,
  PAGE_SIZE, localPage,
} = useContentBrowser({
  projectType: props.projectType,
  subDir: props.subDir,
  loader: props.loader,
  defaultLoaderSlugs: props.defaultLoaderSlugs,
});

defineExpose({ loadInstalled });
</script>

<template>
  <div class="flex h-full flex-col p-6">
    <!-- Tabs -->
    <div class="flex gap-1 rounded-lg bg-surface p-1 mb-4">
      <button class="flex-1 rounded-md px-4 py-2 text-sm font-medium transition-all"
        :class="activeTab === 'online' ? 'bg-accent-600 text-heading' : 'text-faded'"
        @click="activeTab = 'online'">在线浏览</button>
      <button class="flex-1 rounded-md px-4 py-2 text-sm font-medium transition-all"
        :class="activeTab === 'installed' ? 'bg-accent-600 text-heading' : 'text-faded'"
        @click="activeTab = 'installed'; loadInstalled()">
        本地管理
        <span v-if="installedFiles.length" class="ml-1 text-xs opacity-75">({{ installedFiles.length }})</span>
      </button>
    </div>

    <!-- 版本选择 -->
    <div class="flex items-center gap-3 mb-4">
      <span class="text-sm text-faded">目标版本：</span>
      <select v-model="targetVersion"
        class="rounded-lg bg-elevated text-heading px-3 py-2 text-sm outline-none min-w-[160px]"
        @change="activeTab === 'installed' && loadInstalled()">
        <option value="" disabled>选择版本</option>
        <option v-for="v in installedVersions" :key="v.name" :value="v.name">{{ v.name }}</option>
      </select>
    </div>

    <div class="flex-1 overflow-y-auto pb-4">
      <!-- 推荐横幅 -->
      <RecommendBanner
        v-if="showBanner && installedIdForBanner"
        :installed-type="projectType"
        :installed-mod-id="installedIdForBanner"
        :loader="loader"
        :game-version="toMajorMinor(extractGameVersion(targetVersion))"
        :version-dir="installDir + '/MC_versions/' + targetVersion"
        @dismiss="showBanner = false"
      />

      <!-- 在线浏览 -->
      <div v-if="activeTab === 'online'" class="space-y-4">
        <div class="flex gap-3">
          <div class="relative flex-1">
            <MagnifyingGlassIcon class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-faded" />
            <input v-model="searchQuery" type="text" :placeholder="searchPlaceholder"
              class="w-full rounded-lg bg-elevated text-heading py-2 pl-10 pr-4 text-sm outline-none focus:ring-2 focus:ring-accent-500"
              @keyup.enter="doSearch(1)" />
          </div>
          <button class="rounded-lg bg-accent-600 px-4 py-2 text-sm text-heading transition-all active:scale-95"
            :disabled="loadingOnline" @click="doSearch(1)">搜索</button>
        </div>

        <div class="text-xs text-faded">共 {{ totalCount }} 个结果</div>

        <div v-if="loadingOnline" class="flex justify-center py-12">
          <div class="h-8 w-8 animate-spin rounded-full border-4 border-elevated" style="border-top-color: var(--accent-500)"></div>
        </div>

        <div v-else-if="results.length" class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
          <div v-for="item in results" :key="item.id"
            class="rounded-xl border border-edge bg-surface overflow-hidden transition-all hover:opacity-95">
            <div class="p-4">
              <div class="flex items-start gap-3">
                <img v-if="item.logo_url" :src="item.logo_url"
                  class="h-14 w-14 rounded-lg object-cover" @error="e => e.target.style.display='none'" />
                <div v-else class="h-14 w-14 rounded-lg bg-elevated flex items-center justify-center text-xl">🖼️</div>
                <div class="min-w-0 flex-1">
                  <h3 class="truncate text-sm font-semibold text-heading">{{ item.name }}</h3>
                  <p class="text-xs mt-0.5 text-faded">{{ item.author }}</p>
                </div>
              </div>
              <p class="mt-2 text-xs line-clamp-2 text-faded/80">{{ item.summary }}</p>
            </div>
            <div class="px-4 pb-4">
              <div v-if="installingId === item.id" class="space-y-1">
                <div class="h-1.5 rounded-full overflow-hidden bg-elevated">
                  <div class="h-full rounded-full bg-accent-500 transition-all duration-200"
                    :style="{ width: installProgress.total_bytes > 0 ? Math.min(100, (installProgress.downloaded_bytes / installProgress.total_bytes) * 100) + '%' : '30%' }"></div>
                </div>
                <div class="text-[10px] text-faded text-center">
                  {{ installProgress.total_bytes > 0 ? (installProgress.downloaded_bytes / 1048576).toFixed(1) + ' MB' : '准备中...' }}
                </div>
              </div>
              <button v-else-if="installedFiles.some(f => f.file_name.includes(item.name?.slice(0,8)) || f.file_name.includes(item.id))"
                class="w-full rounded-lg py-2 text-xs font-medium text-heading/40 bg-surface cursor-not-allowed" disabled>
                ✓ 已安装
              </button>
              <button v-else
                class="w-full flex items-center justify-center gap-1.5 rounded-lg py-2 text-xs font-medium text-heading transition-all active:scale-95 bg-accent-600"
                @click="install(item)">
                <ArrowDownTrayIcon class="h-3.5 w-3.5" />
                安装至 {{ targetVersion || '未选择' }}
              </button>
            </div>
          </div>
        </div>
        <Pagination v-if="results.length && totalCount > PAGE_SIZE"
          :page="localPage" :total="Math.ceil(totalCount / PAGE_SIZE)"
          @change="(p) => doSearch(p)" />
        <div v-else-if="!results.length && !loadingOnline" class="rounded-xl bg-surface p-8 text-center text-sm space-y-1">
          <p class="text-faded">未找到匹配的内容</p>
          <p class="text-xs text-faded/70">试试修改搜索关键词</p>
        </div>
      </div>

      <!-- 已安装 -->
      <div v-else class="space-y-2">
        <div v-if="!targetVersion" class="rounded-xl bg-surface p-8 text-center text-sm text-faded">请选择目标版本</div>
        <div v-else-if="loadingInstalled" class="flex justify-center py-12">
          <div class="h-6 w-6 animate-spin rounded-full border-2 border-elevated" style="border-top-color: var(--accent-500)"></div>
        </div>
        <div v-else-if="!installedFiles.length" class="rounded-xl bg-surface p-8 text-center space-y-4">
          <component :is="emptyIcon" v-if="emptyIcon" class="h-10 w-10 mx-auto text-faded/30" />
          <div>
            <p class="text-sm text-faded">{{ emptyTitle }}</p>
            <p class="text-xs mt-1 text-faded/70">{{ emptyDesc }}</p>
          </div>
          <button
            class="inline-flex items-center gap-1.5 rounded-lg bg-accent-600 px-5 py-2.5 text-sm font-medium text-heading transition-all active:scale-95"
            @click="activeTab = 'online'">
            <MagnifyingGlassIcon class="h-4 w-4" />{{ browseLabel }}
          </button>
        </div>
        <div v-else>
          <div class="text-sm mb-2 text-faded">共 {{ installedFiles.length }} 个文件</div>
          <div v-for="file in installedFiles" :key="file.file_path"
            class="flex items-center gap-4 rounded-xl border border-edge p-4 transition-all"
            :class="file.disabled ? 'bg-app opacity-60' : 'bg-surface'">
            <component :is="emptyIcon" v-if="emptyIcon" class="h-5 w-5 flex-shrink-0 text-accent-400" />
            <div class="flex-1 min-w-0">
              <h3 class="truncate text-sm font-medium text-heading">{{ file.file_name }}</h3>
              <p class="text-xs mt-0.5 text-faded">
                {{ formatSize(file.file_size) }}
                <span v-if="file.disabled" class="ml-2 rounded bg-err/20 px-1.5 py-0.5 text-[10px] text-err">{{ disabledLabel }}</span>
              </p>
            </div>
            <div class="flex items-center gap-1.5 flex-shrink-0">
              <button class="rounded-lg px-3 py-1.5 text-xs transition-all active:scale-95"
                :class="file.disabled ? 'bg-ok/20 text-ok' : 'bg-elevated text-faded'"
                @click="toggleFile(file)">{{ file.disabled ? '启用' : '禁用' }}</button>
              <button class="rounded-lg bg-err/20 px-3 py-1.5 text-xs text-err transition-all active:scale-95"
                @click="deleteFile(file)">删除</button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
