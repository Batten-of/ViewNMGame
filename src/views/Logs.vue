<script setup>
import { ref, computed, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { TrashIcon, DocumentTextIcon, PlayIcon } from "@heroicons/vue/24/outline";
import { useAppStore } from "../stores/index.js";

const store = useAppStore();
const tab = ref("platform");
const appDir = ref("");
const installDir = ref("");

// ===== 平台日志 =====
const logDates = ref([]);
const loadingDates = ref(true);
const selectedDate = ref("");
const logEntries = ref([]);
const loadingEntries = ref(false);
const filterLevel = ref("");

const levelColors = {
  ERROR: "#ef4444", WARN: "#eab308", INFO: "#3b82f6", DEBUG: "#6b7280",
};

const LOG_PAGE_SIZE = 20;
const logPage = ref(1);

const filteredEntries = computed(() => {
  if (!filterLevel.value) return logEntries.value;
  return logEntries.value.filter((e) => e.level === filterLevel.value);
});

const totalLogPages = computed(() => Math.max(1, Math.ceil(filteredEntries.value.length / LOG_PAGE_SIZE)));
const paginatedEntries = computed(() => {
  const start = (logPage.value - 1) * LOG_PAGE_SIZE;
  return filteredEntries.value.slice(start, start + LOG_PAGE_SIZE);
});

async function loadDates() {
  try {
    loadingDates.value = true;
    logDates.value = await invoke("get_log_dates", { appDir: appDir.value });
  } catch (e) {
    store.toastError("加载日志日期失败: " + e);
  } finally {
    loadingDates.value = false;
  }
}

async function selectDate(date) {
  selectedDate.value = date;
  logPage.value = 1;
  try {
    loadingEntries.value = true;
    logEntries.value = await invoke("get_log_entries", { appDir: appDir.value, date });
  } catch (e) {
    store.toastError("加载日志条目失败: " + e);
    logEntries.value = [];
  } finally {
    loadingEntries.value = false;
  }
}

async function clearPlatform() {
  if (!confirm("确定清除所有平台日志？")) return;
  try {
    await invoke("clear_logs", { appDir: appDir.value, date: null });
    logDates.value = [];
    logEntries.value = [];
    store.toastSuccess("平台日志已清除");
  } catch (e) {
    store.toastError("清除日志失败: " + e);
  }
}

// ===== 游戏日志 =====
const installedVersions = ref([]);
const loadingVersions = ref(true);
const selectedGameVer = ref("");
const gameLogContent = ref("");
const loadingGameLog = ref(false);

async function loadGameVersions() {
  try {
    installDir.value = await invoke("get_default_install_dir");
    const items = await invoke("get_downloaded_items", { installDir: installDir.value });
    installedVersions.value = items;
    if (items.length > 0) selectedGameVer.value = items[0].name;
  } catch (e) {
    store.toastError("加载已安装版本失败: " + e);
  } finally {
    loadingVersions.value = false;
  }
}

async function loadGameLog() {
  if (!selectedGameVer.value) return;
  try {
    loadingGameLog.value = true;
    gameLogContent.value = await invoke("get_game_log", {
      installDir: installDir.value,
      versionId: selectedGameVer.value,
    });
  } catch (e) {
    store.toastError("读取游戏日志失败: " + e);
    gameLogContent.value = "读取失败";
  } finally {
    loadingGameLog.value = false;
  }
}

onMounted(async () => {
  try {
    appDir.value = await invoke("get_default_install_dir");
    await loadDates();
    if (logDates.value.length > 0) await selectDate(logDates.value[0].date);
    await loadGameVersions();
  } catch (e) {
    store.toastError("初始化日志页面失败: " + e);
  }
});
</script>

<template>
  <div class="p-6 space-y-4">
    <!-- Tabs -->
    <div class="flex gap-1 rounded-lg p-1" :style="{ background: 'var(--bg-secondary)' }">
      <button class="flex-1 rounded-md px-4 py-2 text-sm font-medium transition-all"
        :style="tab === 'platform' ? { background: 'var(--accent-600)', color: '#fff' } : { color: 'var(--text-muted)' }"
        @click="tab = 'platform'">平台日志</button>
      <button class="flex-1 rounded-md px-4 py-2 text-sm font-medium transition-all"
        :style="tab === 'game' ? { background: 'var(--accent-600)', color: '#fff' } : { color: 'var(--text-muted)' }"
        @click="tab = 'game'">游戏日志</button>
    </div>

    <!-- ===== 平台日志 ===== -->
    <div v-if="tab === 'platform'" class="flex gap-4">
      <div class="w-36 flex-shrink-0 space-y-1">
        <div v-if="loadingDates" class="text-center text-sm py-4" :style="{ color: 'var(--text-muted)' }">加载中...</div>
        <template v-else>
          <div v-for="d in logDates" :key="d.date"
            class="cursor-pointer rounded-lg px-3 py-2 text-sm transition-all"
            :style="selectedDate === d.date ? { background: 'var(--accent-600)', color: '#fff' } : { background: 'var(--bg-secondary)', color: 'var(--text-muted)' }"
            @click="selectDate(d.date)">
            {{ d.date }}
          </div>
          <button class="w-full rounded-lg px-3 py-1.5 text-xs transition-all active:scale-95"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
            @click="clearPlatform">清除日志</button>
          <div v-if="!logDates.length" class="text-center text-sm py-4" :style="{ color: 'var(--text-muted)' }">
            暂无日志记录
          </div>
        </template>
      </div>
      <div class="flex-1 space-y-1 max-h-[calc(100vh-200px)] overflow-y-auto">
        <div v-if="!selectedDate" class="flex h-40 items-center justify-center" :style="{ color: 'var(--text-muted)' }">请选择日期</div>
        <template v-else>
          <div class="mb-2 flex items-center gap-2">
            <select v-model="filterLevel" class="rounded px-2 py-1 text-xs outline-none"
              :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-primary)' }">
              <option value="">全部类型</option>
              <option value="ERROR">ERROR</option>
              <option value="WARN">WARN</option>
              <option value="INFO">INFO</option>
              <option value="DEBUG">DEBUG</option>
            </select>
          </div>
          <div v-if="loadingEntries" class="flex items-center justify-center py-10" :style="{ color: 'var(--text-muted)' }">加载中...</div>
          <template v-else>
            <div class="text-xs mb-1" :style="{ color: 'var(--text-muted)' }">
              共 {{ filteredEntries.length }} 条，第 {{ logPage }}/{{ totalLogPages }} 页
            </div>
            <div v-for="(entry, idx) in paginatedEntries" :key="idx"
              class="cursor-pointer rounded px-3 py-1.5 font-mono text-xs transition-all hover:opacity-80"
              :style="{ background: 'var(--bg-secondary)' }"
              @click="navigator.clipboard.writeText(`[${entry.time}] [${entry.level}] [${entry.module}] ${entry.message}`)">
              <span :style="{ color: 'var(--text-muted)' }">{{ entry.time }}</span>
              <span class="ml-2 inline-block rounded px-1.5 py-0.5 text-xs font-medium"
                :style="{ background: (levelColors[entry.level] || '#6b7280') + '33', color: levelColors[entry.level] || '#6b7280' }">{{ entry.level }}</span>
              <span class="ml-2" :style="{ color: 'var(--text-muted)' }">{{ entry.module }}</span>
              <span class="ml-2" :style="{ color: 'var(--text-primary)' }">{{ entry.message }}</span>
            </div>
            <div v-if="filteredEntries.length === 0" class="text-center py-10 text-sm" :style="{ color: 'var(--text-muted)' }">暂无日志条目</div>
            <!-- 分页 -->
            <div v-if="totalLogPages > 1" class="flex items-center justify-center gap-1 pt-2">
              <button class="rounded px-2 py-1 text-xs transition-all active:scale-90"
                :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }"
                :disabled="logPage <= 1" @click="logPage = 1">首页</button>
              <button class="rounded px-2 py-1 text-xs transition-all active:scale-90"
                :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }"
                :disabled="logPage <= 1" @click="logPage--">上一页</button>
              <span class="text-xs px-1" :style="{ color: 'var(--text-muted)' }">{{ logPage }} / {{ totalLogPages }}</span>
              <button class="rounded px-2 py-1 text-xs transition-all active:scale-90"
                :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }"
                :disabled="logPage >= totalLogPages" @click="logPage++">下一页</button>
              <button class="rounded px-2 py-1 text-xs transition-all active:scale-90"
                :style="{ background: 'var(--bg-secondary)', color: 'var(--text-muted)' }"
                :disabled="logPage >= totalLogPages" @click="logPage = totalLogPages">末页</button>
            </div>
          </template>
        </template>
      </div>
    </div>

    <!-- ===== 游戏日志 ===== -->
    <div v-else class="space-y-3">
      <div class="flex items-center gap-3">
        <span class="text-sm" :style="{ color: 'var(--text-secondary)' }">选择版本：</span>
        <select v-model="selectedGameVer" class="rounded-lg px-3 py-2 text-sm outline-none min-w-[140px]"
          :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-primary)' }"
          :disabled="loadingVersions"
          @change="loadGameLog">
          <option v-if="loadingVersions" value="">加载中...</option>
          <option v-for="v in installedVersions" :key="v.name" :value="v.name">{{ v.name }}</option>
        </select>
        <button class="rounded-lg px-3 py-2 text-sm text-white transition-all active:scale-95 disabled:opacity-50"
          :style="{ background: 'var(--accent-600)' }"
          :disabled="loadingGameLog"
          @click="loadGameLog">
          <DocumentTextIcon class="h-4 w-4 inline-block mr-1" />{{ loadingGameLog ? "加载中..." : "加载日志" }}
        </button>
      </div>
      <pre class="rounded-xl p-4 text-xs font-mono leading-relaxed overflow-auto max-h-[60vh] whitespace-pre-wrap"
        :style="{ background: '#0a0a0a', color: '#d4d4d4', border: '1px solid var(--border-color)' }">{{ gameLogContent || '选择版本后点击加载' }}</pre>
    </div>
  </div>
</template>
