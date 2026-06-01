<script setup>
import { ref, onMounted, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { TrashIcon, MagnifyingGlassIcon } from "@heroicons/vue/24/outline";
import { useAppStore } from "../stores/index.js";

const store = useAppStore();
const tab = ref("platform");
const installDir = ref("");
const installedVersions = ref([]);

// ===== 平台日志 =====
const logDates = ref([]);
const loadingDates = ref(true);
const selectedDate = ref("");
const platformEntries = ref([]);
const loadingPlatform = ref(false);
const devMode = ref(true); // 开发环境默认显示 DEBUG
const filterLevel = ref("");
const filterModule = ref("");
const searchText = ref("");
const detailEntry = ref(null);

// ===== 游戏日志 =====
const selectedGameVersion = ref("");
const gameLogContent = ref("");
const loadingGameLog = ref(false);

const levelColor = (lv) => ({ FATAL:"#fff", ERROR:"#ef4444", WARN:"#f59e0b", INFO:"#22c55e", DEBUG:"#6b7280" }[lv?.toUpperCase()]||"#fff");
const levelBg = (lv) => ({ FATAL:"#ef4444", ERROR:"#ef444422", WARN:"#f59e0b22", INFO:"#22c55e22", DEBUG:"#6b728022" }[lv?.toUpperCase()]||"transparent");

async function loadDates() {
  loadingDates.value = true;
  try { logDates.value = await invoke("get_log_dates"); if (logDates.value.length && !selectedDate.value) selectedDate.value = logDates.value[0]; }
  catch (_) { logDates.value = []; }
  finally { loadingDates.value = false; }
}
async function loadPlatformLogs() {
  if (!selectedDate.value) return;
  loadingPlatform.value = true;
  try {
    const r = await invoke("query_logs", { date: selectedDate.value, query: { level: filterLevel.value||null, module: filterModule.value||null, search: searchText.value||null, limit: 500, devMode: devMode.value } });
    platformEntries.value = (r || []).reverse(); // 最新在前
  } catch (_) { platformEntries.value = []; }
  finally { loadingPlatform.value = false; }
}
async function clearLogs() {
  if (!confirm(`清除 ${selectedDate.value||'所有'} 日志？`)) return;
  try { await invoke("clear_logs", { date: selectedDate.value||null }); store.toastSuccess("已清除"); platformEntries.value=[]; await loadDates(); }
  catch(e) { store.toastError("清除失败: "+e); }
}
function showDetail(entry) { detailEntry.value = detailEntry.value === entry ? null : entry; }

// 游戏日志：自动加载已安装版本
async function loadInstalledVersions() {
  try {
    installDir.value = await invoke("get_default_install_dir");
    installedVersions.value = await invoke("get_downloaded_items", { installDir: installDir.value });
  } catch (_) { installedVersions.value = []; }
}
async function readGameLog() {
  if (!selectedGameVersion.value) return;
  loadingGameLog.value = true;
  try {
    const vd = installDir.value + "/MC_versions/" + selectedGameVersion.value;
    const text = await invoke("get_game_log", { installDir: installDir.value, versionId: selectedGameVersion.value });
    gameLogContent.value = text || "日志文件为空";
  } catch(e) { store.toastError("读取失败: "+e); gameLogContent.value = ""; }
  finally { loadingGameLog.value = false; }
}

// 切换 Tab 时自动加载
watch(tab, (v) => { if (v === "platform") loadPlatformLogs(); else loadInstalledVersions(); });

onMounted(async () => {
  await loadDates();
  await loadPlatformLogs();
  try { installDir.value = await invoke("get_default_install_dir"); } catch(_) {}
});
</script>

<template>
  <div class="flex h-full flex-col p-6">
    <div class="flex gap-1 rounded-lg bg-surface p-1 mb-4">
      <button class="flex-1 rounded-md px-4 py-2 text-sm font-medium transition-all" :class="tab==='platform'?'bg-accent-600 text-heading':'text-faded'" @click="tab='platform'">平台日志</button>
      <button class="flex-1 rounded-md px-4 py-2 text-sm font-medium transition-all" :class="tab==='game'?'bg-accent-600 text-heading':'text-faded'" @click="tab='game'">游戏日志</button>
    </div>

    <!-- 平台日志 -->
    <div v-if="tab==='platform'" class="flex-1 flex flex-col overflow-hidden">
      <div class="flex flex-wrap items-center gap-2 mb-3">
        <select v-model="selectedDate" @change="loadPlatformLogs" class="rounded-lg bg-elevated text-heading px-3 py-1.5 text-sm outline-none">
          <option value="" disabled>选择日期</option>
          <option v-for="d in logDates" :key="d" :value="d">{{ d }}</option>
        </select>
        <select v-model="filterLevel" @change="loadPlatformLogs" class="rounded-lg bg-elevated text-heading px-2 py-1.5 text-xs outline-none">
          <option value="">全部级别</option><option value="FATAL">FATAL</option><option value="ERROR">ERROR</option><option value="WARN">WARN</option><option value="INFO">INFO</option><option value="DEBUG" v-if="devMode">DEBUG</option>
        </select>
        <button class="rounded-lg px-3 py-1.5 text-xs font-medium transition-all active:scale-95" :style="{ background:devMode?'#f59e0b':'var(--bg-tertiary)', color:devMode?'#000':'var(--text-muted)' }" @click="devMode=!devMode; loadPlatformLogs()">🛠 开发日志</button>
        <div class="relative flex-1 min-w-[140px]">
          <MagnifyingGlassIcon class="absolute left-2 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-faded"/>
          <input v-model="searchText" placeholder="搜索..." @keyup.enter="loadPlatformLogs" class="w-full rounded-lg bg-elevated text-heading placeholder:text-faded pl-7 pr-3 py-1.5 text-xs outline-none"/>
        </div>
        <button @click="clearLogs" class="rounded-lg bg-err/20 px-3 py-1.5 text-xs text-err transition-all active:scale-95">清空</button>
        <button @click="loadPlatformLogs" class="rounded-lg bg-accent-600 px-3 py-1.5 text-xs text-heading transition-all active:scale-95">刷新</button>
      </div>

      <div class="flex-1 overflow-auto rounded-xl border border-edge">
        <div v-if="loadingDates" class="flex justify-center py-12"><div class="h-6 w-6 animate-spin rounded-full border-2 border-elevated" style="border-top-color:var(--accent-500)"></div></div>
        <div v-else-if="!selectedDate" class="p-8 text-center text-sm text-faded">选择日期查看日志</div>
        <div v-else-if="loadingPlatform" class="flex justify-center py-12"><div class="h-6 w-6 animate-spin rounded-full border-2 border-elevated" style="border-top-color:var(--accent-500)"></div></div>
        <div v-else-if="!platformEntries.length" class="p-8 text-center text-sm text-faded">暂无日志</div>
        <table v-else class="w-full text-xs">
          <thead class="sticky top-0 z-10" style="background:var(--bg-secondary)">
            <tr class="border-b border-edge">
              <th class="px-3 py-2 text-left text-faded font-medium w-[100px]">时间</th>
              <th class="px-3 py-2 text-left text-faded font-medium w-[52px]">级别</th>
              <th class="px-3 py-2 text-left text-faded font-medium w-[72px]">模块</th>
              <th class="px-3 py-2 text-left text-faded font-medium w-[88px]">调用链</th>
              <th class="px-3 py-2 text-left text-faded font-medium">事件描述</th>
              <th class="px-3 py-2 text-left text-faded font-medium w-[24px]"></th>
            </tr>
          </thead>
          <tbody class="divide-y divide-edge">
            <template v-for="(e,i) in platformEntries" :key="i">
              <tr class="cursor-pointer hover:opacity-90" :style="{ background: i%2===0?'transparent':'var(--bg-tertiary)'+'33' }" @click="showDetail(e)">
                <td class="px-3 py-1.5 text-faded font-mono whitespace-nowrap">{{ (e.timestamp ? new Date(e.timestamp).toLocaleString('zh-CN', {year:'numeric',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',second:'2-digit'}) : '') }}</td>
                <td class="px-3 py-1.5"><span class="rounded px-1.5 py-0.5 text-[10px] font-bold" :style="{ background:levelBg(e.level), color:levelColor(e.level) }">{{ e.level }}</span></td>
                <td class="px-3 py-1.5 text-accent-400 font-medium">{{ e.module }}</td>
                <td class="px-3 py-1.5 text-faded font-mono text-[10px] max-w-[88px] truncate">{{ e.trace_id||'-' }}</td>
                <td class="px-3 py-1.5 text-heading">{{ e.message }}</td>
                <td class="px-3 py-1.5 text-faded">{{ detailEntry===e?'▲':'▶' }}</td>
              </tr>
              <tr v-if="detailEntry===e" class="bg-surface">
                <td colspan="6" class="px-4 py-3">
                  <div class="grid grid-cols-2 gap-x-4 gap-y-1 text-xs">
                    <div><span class="text-faded">时间戳：</span><span class="text-heading font-mono">{{ e.timestamp }}</span></div>
                    <div><span class="text-faded">级别：</span><span :style="{color:levelColor(e.level)}">{{ e.level }}</span></div>
                    <div><span class="text-faded">来源模块：</span><span class="text-accent-400">{{ e.module }}</span></div>
                    <div><span class="text-faded">调用链ID：</span><span class="text-heading font-mono">{{ e.trace_id||'-' }}</span></div>
                    <div class="col-span-2"><span class="text-faded">事件描述：</span><span class="text-heading">{{ e.message }}</span></div>
                    <div class="col-span-2 mt-1 p-2 rounded bg-elevated max-h-[200px] overflow-auto">
                      <span class="text-faded text-[10px]">上下文：</span>
                      <pre class="text-[10px] text-body mt-1 whitespace-pre-wrap">{{ e.context }}</pre>
                    </div>
                  </div>
                </td>
              </tr>
            </template>
          </tbody>
        </table>
      </div>
      <div class="mt-2 text-[10px] text-faded text-right">{{ platformEntries.length }} 条 / {{ selectedDate }} / {{ devMode?'含DEBUG':'生产模式' }}</div>
    </div>

    <!-- 游戏日志 -->
    <div v-else class="flex-1 flex flex-col">
      <div class="flex items-center gap-3 mb-3">
        <span class="text-sm text-faded">选择游戏版本：</span>
        <select v-model="selectedGameVersion" @change="readGameLog" class="rounded-lg bg-elevated text-heading px-3 py-1.5 text-sm outline-none min-w-[240px]">
          <option value="" disabled>选择已安装版本</option>
          <option v-for="v in installedVersions" :key="v.name" :value="v.name">{{ v.name }}</option>
        </select>
        <button @click="readGameLog" :disabled="!selectedGameVersion" class="rounded-lg bg-accent-600 px-4 py-2 text-sm text-heading transition-all active:scale-95 disabled:opacity-50">加载</button>
      </div>
      <div class="flex-1 overflow-auto rounded-xl border border-edge bg-surface p-4">
        <div v-if="loadingGameLog" class="flex justify-center py-12"><div class="h-6 w-6 animate-spin rounded-full border-2 border-elevated" style="border-top-color:var(--accent-500)"></div></div>
        <pre v-else class="text-xs text-body font-mono whitespace-pre-wrap">{{ gameLogContent || '选择版本并点击「加载」查看游戏日志' }}</pre>
      </div>
    </div>
  </div>
</template>
