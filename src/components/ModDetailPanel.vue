<script setup>
import { ArrowDownTrayIcon } from "@heroicons/vue/24/outline";
import { extractGameVersion, detectLoader, formatSize, formatDownloads, splitCategories } from "../utils/format";

const props = defineProps({
  detailMod: { type: Object, default: null },
  detailVersions: { type: Array, default: () => [] },
  detailDeps: { type: Array, default: () => [] },
  loadingDetail: { type: Boolean, default: false },
  loadingDeps: { type: Boolean, default: false },
  installingVersionId: { type: String, default: "" },
  installProgress: { type: Object, default: () => ({ downloaded_bytes: 0, total_bytes: 0, speed: 0 }) },
  targetVersion: { type: String, default: "" },
});

const emit = defineEmits(["back", "view-mod", "install-version"]);

function depTypeLabel(t) {
  if (t === "required") return "必须";
  if (t === "recommended") return "推荐";
  if (t === "optional") return "可选";
  return t;
}

function depTypeColor(t) {
  if (t === "required") return "var(--danger)";
  if (t === "recommended") return "var(--success)";
  return "var(--text-muted)";
}

function versionBestMatch(ver) {
  const targetGv = extractGameVersion(props.targetVersion);
  const targetLd = detectLoader(props.targetVersion);
  const matchGv = targetGv && ver.game_versions.includes(targetGv);
  const matchLd = !targetLd || ver.loaders.some(l => l.toLowerCase() === targetLd.toLowerCase());
  if (matchGv && matchLd) return 2;
  if (matchGv) return 1;
  return 0;
}
</script>

<template>
  <div v-if="detailMod" class="space-y-5">
    <!-- 返回 -->
    <div class="flex items-center gap-3">
      <button class="flex items-center gap-1 rounded-lg bg-elevated px-3 py-1.5 text-sm text-faded transition-all active:scale-95"
        @click="emit('back')">
        <span class="text-lg leading-none">←</span> 返回
      </button>
      <h1 class="text-lg font-bold text-heading">模组详情</h1>
    </div>

    <!-- 基本信息 -->
    <div class="rounded-xl border border-edge bg-surface p-5 space-y-3">
      <div class="flex items-start gap-4">
        <img v-if="detailMod.logo_url" :src="detailMod.logo_url" :alt="detailMod.name"
          class="h-20 w-20 flex-shrink-0 rounded-xl object-cover" @error="e => e.target.style.display='none'" />
        <div v-else class="h-20 w-20 flex-shrink-0 rounded-xl bg-elevated flex items-center justify-center text-2xl">📦</div>
        <div class="min-w-0 flex-1">
          <h2 class="text-xl font-bold text-heading">{{ detailMod.name }}</h2>
          <p class="text-sm mt-1 text-faded">{{ detailMod.author }} · {{ formatDownloads(detailMod.downloads_count) }} 下载</p>
          <p class="text-sm mt-3 leading-relaxed text-body">{{ detailMod.summary }}</p>
          <div class="mt-3 flex flex-wrap gap-1.5">
            <span v-for="l in splitCategories(detailMod.categories_list).loaders" :key="l"
              class="rounded px-2 py-0.5 text-xs font-medium text-accent-400"
              style="background: var(--accent-600); background-opacity: 0.2">· {{ l }}</span>
            <span v-for="c in splitCategories(detailMod.categories_list).funcs" :key="c"
              class="rounded bg-elevated px-2 py-0.5 text-xs text-faded">{{ c }}</span>
          </div>
        </div>
      </div>
    </div>

    <!-- 版本列表 -->
    <div>
      <div class="flex items-center gap-2 mb-3">
        <h3 class="text-base font-semibold text-heading">可用版本</h3>
        <span class="text-xs rounded-full bg-elevated px-2 py-0.5 text-faded">{{ detailVersions.length }} 个版本</span>
      </div>

      <div v-if="loadingDetail" class="flex justify-center py-12">
        <div class="h-8 w-8 animate-spin rounded-full border-4 border-elevated" style="border-top-color: var(--accent-500)"></div>
      </div>

      <div v-else class="space-y-2">
        <div v-for="ver in detailVersions" :key="ver.id"
          class="rounded-xl bg-surface p-4 transition-all"
          :style="{
            border: versionBestMatch(ver) === 2 ? '2px solid var(--accent-400)' : versionBestMatch(ver) === 1 ? '1px solid var(--accent-600)' : '1px solid var(--border-color)',
            opacity: versionBestMatch(ver) === 0 ? 0.55 : 1,
          }">
          <div class="flex items-start justify-between gap-4">
            <div class="min-w-0 flex-1">
              <div class="flex items-center gap-2 flex-wrap">
                <span class="font-mono text-sm font-semibold text-heading">v{{ ver.version_number }}</span>
                <span v-if="versionBestMatch(ver) === 2" class="rounded bg-accent-600 px-2 py-0.5 text-[10px] font-bold text-heading">最佳匹配</span>
                <span v-else-if="versionBestMatch(ver) === 1" class="rounded px-2 py-0.5 text-[10px] text-accent-400" style="background: var(--accent-600); background-opacity: 0.2">版本匹配</span>
                <span class="text-xs text-faded">{{ ver.date_published.slice(0, 10) }}</span>
              </div>
              <div class="mt-1.5 flex flex-wrap gap-1">
                <span v-for="gv in ver.game_versions" :key="gv"
                  class="rounded bg-elevated px-1.5 py-0.5 text-[10px] font-mono text-faded">{{ gv }}</span>
                <span class="mx-1 text-faded">|</span>
                <span v-for="ld in ver.loaders" :key="ld"
                  class="rounded px-1.5 py-0.5 text-[10px] font-medium text-accent-400"
                  style="background: var(--accent-600); background-opacity: 0.13">{{ ld }}</span>
              </div>
            </div>

            <div class="flex flex-col items-end gap-1.5 flex-shrink-0">
              <div v-for="file in ver.files" :key="file.file_name" class="flex items-center gap-2">
                <span class="text-xs text-faded">{{ formatSize(file.file_size) }}</span>
                <button v-if="installingVersionId !== ver.id"
                  class="flex items-center gap-1 rounded-lg bg-accent-600 px-3 py-1.5 text-xs font-medium text-heading transition-all active:scale-95"
                  @click="emit('install-version', ver, file)">
                  <ArrowDownTrayIcon class="h-3.5 w-3.5" />安装
                </button>
                <div v-else class="w-36 space-y-1">
                  <div class="h-1 rounded-full bg-elevated overflow-hidden">
                    <div class="h-full rounded-full bg-accent-500 transition-all"
                      :style="{ width: installProgress.total_bytes > 0 ? Math.min(100, (installProgress.downloaded_bytes / installProgress.total_bytes) * 100) + '%' : '30%' }"></div>
                  </div>
                  <div class="text-[10px] text-faded">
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

    <!-- 关联模组 -->
    <div v-if="!loadingDeps || detailDeps.length">
      <div class="flex items-center gap-2 mb-3">
        <h3 class="text-base font-semibold text-heading">关联模组</h3>
        <span v-if="detailDeps.length" class="text-xs rounded-full bg-elevated px-2 py-0.5 text-faded">{{ detailDeps.length }} 个</span>
      </div>

      <div v-if="loadingDeps" class="flex justify-center py-8">
        <div class="h-6 w-6 animate-spin rounded-full border-3 border-elevated" style="border-top-color: var(--accent-500)"></div>
      </div>

      <div v-else-if="!detailDeps.length" class="text-xs py-4 text-faded">该模组暂无关联推荐</div>

      <div v-else class="grid grid-cols-1 sm:grid-cols-2 gap-2">
        <div v-for="dep in detailDeps" :key="dep.project_id"
          class="flex items-start gap-3 rounded-xl border border-edge bg-surface p-3 transition-all hover:opacity-90 cursor-pointer"
          @click="emit('view-mod', { id: dep.project_id, name: dep.title, logo_url: dep.icon_url, summary: dep.description, author: dep.slug, downloads_count: 0, categories_list: [], latest_version: '' })">
          <img v-if="dep.icon_url" :src="dep.icon_url" :alt="dep.title"
            class="h-10 w-10 flex-shrink-0 rounded-lg object-cover" @error="e => e.target.style.display='none'" />
          <div v-else class="h-10 w-10 flex-shrink-0 rounded-lg bg-elevated flex items-center justify-center text-lg">📦</div>
          <div class="min-w-0 flex-1">
            <div class="flex items-center gap-1.5">
              <h4 class="text-sm font-medium truncate text-heading">{{ dep.title }}</h4>
              <span class="text-[10px] rounded px-1 py-0.5 flex-shrink-0"
                :style="{ background: depTypeColor(dep.dependency_type) + '22', color: depTypeColor(dep.dependency_type) }">
                {{ depTypeLabel(dep.dependency_type) }}
              </span>
            </div>
            <p class="text-xs mt-0.5 line-clamp-1 text-faded">{{ dep.description }}</p>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
