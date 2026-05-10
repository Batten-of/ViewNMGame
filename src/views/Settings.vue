<script setup>
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { appDataDir } from "@tauri-apps/api/path";
import { open } from "@tauri-apps/plugin-dialog";
import { useAppStore } from "../stores/index";
import { useThemeStore } from "../stores/theme";
import {
  CheckCircleIcon, XCircleIcon,
  InformationCircleIcon,
  FolderOpenIcon, DocumentTextIcon,
  PaintBrushIcon, SwatchIcon,
  Cog6ToothIcon, RocketLaunchIcon,
} from "@heroicons/vue/24/outline";

const store = useAppStore();
const theme = useThemeStore();
const appDir = ref("");
const javaInfo = ref(null);
const systemInfo = ref(null);
const config = ref({
  memory_mb: 2048, java_path: "", install_dir: "",
  jvm_args: "", window_width: 1200, window_height: 800,
  launch_preset: "high_quality",
});
const saving = ref(false);
const saved = ref(false);
const customHex = ref("");

async function checkEnvironment() {
  try { javaInfo.value = await invoke("check_java"); systemInfo.value = await invoke("detect_system"); }
  catch (e) { store.toastError("环境检查失败: " + e); }
}
async function loadConfig() {
  try { config.value = await invoke("get_config", { appDir: appDir.value }); }
  catch (e) { store.toastError("加载配置失败: " + e); }
}
async function saveConfig() {
  saving.value = true; saved.value = false;
  try {
    const merged = { ...config.value, theme_accent: theme.accent, theme_custom_color: theme.customColor };
    await invoke("save_config", { appDir: appDir.value, config: merged });
    saved.value = true;
    setTimeout(() => { saved.value = false; }, 2000);
  } catch (e) { store.toastError("保存失败: " + e); }
  finally { saving.value = false; }
}
async function selectJavaPath() {
  const s = await open({ multiple: false, title: "选择 Java", filters: [{ name: "可执行文件", extensions: ["exe","bat","cmd"] }] });
  if (s) config.value.java_path = s;
}
async function selectInstallDir() {
  const s = await open({ multiple: false, directory: true, title: "选择游戏安装目录" });
  if (s) config.value.install_dir = s;
}
function setTheme(key) { theme.setAccent(key); }
function pickColor(e) {
  const hex = e.target.value;
  customHex.value = hex;
  theme.setAccent("custom", hex);
}
function formatBytes(mb) { return mb >= 1024 ? (mb / 1024).toFixed(1) + " GB" : mb + " MB"; }

onMounted(async () => {
  appDir.value = await appDataDir();
  await loadConfig();
  if (theme.accent === "custom" && theme.customColor) customHex.value = theme.customColor;
  await checkEnvironment();
});
</script>

<template>
  <div class="p-6 space-y-6 max-w-3xl">
    <!-- 页面标题 -->
    <div class="flex items-center gap-3 pb-2 border-b" :style="{ borderColor: 'var(--border-color)' }">
      <div class="h-8 w-1 rounded-full" :style="{ background: 'var(--accent-500)' }"></div>
      <h1 class="text-xl font-bold" :style="{ color: 'var(--text-primary)' }">设置</h1>
    </div>

    <!-- ===== 个性化主题 ===== -->
    <section class="rounded-xl shadow-sm" :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
      <div class="flex items-center gap-2 px-5 pt-4 pb-3 border-b" :style="{ borderColor: 'var(--border-color)' }">
        <PaintBrushIcon class="h-4 w-4" :style="{ color: 'var(--accent-400)' }" />
        <h2 class="text-sm font-semibold" :style="{ color: 'var(--text-secondary)' }">个性化主题</h2>
      </div>

      <div class="p-5 space-y-5">
        <!-- 预设色块 -->
        <div class="flex flex-wrap gap-3">
          <button
            v-for="t in theme.themeList"
            :key="t.key"
            class="flex flex-col items-center gap-1.5 rounded-xl px-3 py-2.5 transition-all duration-200 active:scale-90"
            :style="{
              background: theme.accent === t.key ? t.primary + '18' : 'var(--bg-tertiary)',
              outline: theme.accent === t.key ? '2px solid ' + t.primary : '1px solid transparent',
              outlineOffset: '2px',
            }"
            @click="setTheme(t.key)"
          >
            <div class="h-7 w-7 rounded-full shadow-sm" :style="{ background: t.primary }"></div>
            <span class="text-xs font-medium" :style="{ color: 'var(--text-muted)' }">{{ t.name }}</span>
          </button>
        </div>

        <!-- 自定义色盘 -->
        <div class="flex items-center gap-4 rounded-lg p-3" :style="{ background: 'var(--bg-tertiary)' }">
          <SwatchIcon class="h-5 w-5 flex-shrink-0" :style="{ color: 'var(--text-muted)' }" />
          <span class="text-sm flex-1" :style="{ color: 'var(--text-secondary)' }">自定义颜色</span>
          <input
            type="color"
            :value="customHex || theme.currentTheme.primary"
            class="h-8 w-8 cursor-pointer rounded border-0 p-0"
            :style="{ background: 'none' }"
            @input="pickColor"
          />
          <span class="text-xs font-mono min-w-[4rem] text-right" :style="{ color: 'var(--text-muted)' }">
            {{ customHex || theme.currentTheme.primary }}
          </span>
        </div>

        <!-- 当前预览条 -->
        <div class="flex h-8 rounded-lg overflow-hidden">
          <div v-for="i in 9" :key="i" :style="{ flex: 1, background: `var(--accent-${['50','100','200','300','400','500','600','700','800','900'][i-1]})` }"></div>
        </div>
      </div>
    </section>

    <!-- ===== 环境检查 ===== -->
    <section class="rounded-xl shadow-sm" :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
      <div class="flex items-center gap-2 px-5 pt-4 pb-3 border-b" :style="{ borderColor: 'var(--border-color)' }">
        <InformationCircleIcon class="h-4 w-4" :style="{ color: 'var(--accent-400)' }" />
        <h2 class="text-sm font-semibold" :style="{ color: 'var(--text-secondary)' }">环境检查</h2>
      </div>
      <div class="p-5 space-y-3">
        <div v-if="javaInfo">
          <div class="flex items-center justify-between rounded-lg px-4 py-3" :style="{ background: 'var(--bg-tertiary)' }">
            <div class="flex items-center gap-3">
              <span class="text-sm font-medium" :style="{ color: 'var(--text-secondary)' }">Java</span>
              <span class="text-xs rounded px-1.5 py-0.5" :style="{
                background: javaInfo.installed ? 'var(--success)' : 'var(--danger)',
                color: '#fff',
                opacity: 0.85,
              }">{{ javaInfo.installed ? '已安装' : '未安装' }}</span>
            </div>
            <span class="text-sm font-mono" :style="{ color: 'var(--text-muted)' }">{{ javaInfo.version.slice(0, 60) }}</span>
          </div>
          <div v-if="!javaInfo.installed" class="mt-2 rounded-lg px-4 py-2 text-xs" :style="{ background: '#f59e0b33', color: '#f59e0b' }">
            Java 未安装，请访问 adoptium.net 下载
          </div>
          <div v-if="systemInfo" class="grid grid-cols-3 gap-2 mt-3">
            <div class="rounded-lg px-3 py-2.5" :style="{ background: 'var(--bg-tertiary)' }">
              <p class="text-[10px] uppercase tracking-wider" :style="{ color: 'var(--text-muted)' }">系统</p>
              <p class="text-sm font-medium mt-0.5" :style="{ color: 'var(--text-secondary)' }">{{ systemInfo.os }}</p>
            </div>
            <div class="rounded-lg px-3 py-2.5" :style="{ background: 'var(--bg-tertiary)' }">
              <p class="text-[10px] uppercase tracking-wider" :style="{ color: 'var(--text-muted)' }">架构</p>
              <p class="text-sm font-medium mt-0.5" :style="{ color: 'var(--text-secondary)' }">{{ systemInfo.arch }}</p>
            </div>
            <div class="rounded-lg px-3 py-2.5" :style="{ background: 'var(--bg-tertiary)' }">
              <p class="text-[10px] uppercase tracking-wider" :style="{ color: 'var(--text-muted)' }">CPU</p>
              <p class="text-sm font-medium mt-0.5" :style="{ color: 'var(--text-secondary)' }">{{ systemInfo.cpu_cores }} 核</p>
            </div>
          </div>
        </div>
        <div v-else class="py-4 text-center text-sm" :style="{ color: 'var(--text-muted)' }">正在检测环境...</div>
      </div>
    </section>

    <!-- ===== 运行配置 ===== -->
    <section class="rounded-xl shadow-sm" :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }">
      <div class="flex items-center gap-2 px-5 pt-4 pb-3 border-b" :style="{ borderColor: 'var(--border-color)' }">
        <Cog6ToothIcon class="h-4 w-4" :style="{ color: 'var(--accent-400)' }" />
        <h2 class="text-sm font-semibold" :style="{ color: 'var(--text-secondary)' }">运行配置</h2>
      </div>
      <div class="p-5 space-y-5">

        <!-- 启动预设 -->
        <div>
          <label class="mb-1.5 block text-sm font-medium" :style="{ color: 'var(--text-secondary)' }">启动预设</label>
          <div class="grid grid-cols-2 gap-2">
            <button
              v-for="p in [
                { key: 'low_spec', label: '低配优化', desc: '降低内存开销，提升低配机器流畅度' },
                { key: 'high_quality', label: '高配画质', desc: '最大化画质和渲染距离' },
                { key: 'pvp', label: 'PvP 低延迟', desc: '极低 GC 暂停，优化网络响应' },
                { key: 'large_modpack', label: '大型整合包', desc: '适配 250+ 模组的大型整合包' },
              ]" :key="p.key"
              class="rounded-lg px-3 py-3 text-left transition-all active:scale-95"
              :style="{
                background: config.launch_preset === p.key ? 'var(--accent-600)' : 'var(--bg-tertiary)',
                color: config.launch_preset === p.key ? '#fff' : 'var(--text-secondary)',
              }"
              @click="config.launch_preset = p.key"
            >
              <span class="block text-sm font-medium">{{ p.label }}</span>
              <span class="block text-xs mt-0.5" :style="{ opacity: config.launch_preset === p.key ? 0.85 : 0.6 }">{{ p.desc }}</span>
            </button>
          </div>
        </div>

        <!-- 内存 -->
        <div>
          <div class="flex items-center justify-between mb-2">
            <label class="text-sm font-medium" :style="{ color: 'var(--text-secondary)' }">内存分配</label>
            <span class="text-sm font-bold tabular-nums" :style="{ color: 'var(--accent-400)' }">{{ formatBytes(config.memory_mb) }}</span>
          </div>
          <input
            v-model.number="config.memory_mb"
            type="range" min="1024" max="16384" step="256"
            class="w-full h-1.5 rounded-full appearance-none cursor-pointer"
            :style="{ background: 'var(--bg-tertiary)', accentColor: 'var(--accent-500)' }"
          />
          <div class="flex justify-between text-xs mt-1" :style="{ color: 'var(--text-muted)' }">
            <span>1 GB</span><span>16 GB</span>
          </div>
        </div>

        <!-- Java 路径 -->
        <div>
          <label class="mb-1.5 block text-sm font-medium" :style="{ color: 'var(--text-secondary)' }">Java 路径</label>
          <div class="flex gap-2">
            <div
              class="flex flex-1 items-center gap-2.5 rounded-lg px-3.5 py-2.5 text-sm cursor-pointer transition-all hover:opacity-80"
              :style="{ background: 'var(--bg-tertiary)' }"
              @click="selectJavaPath"
            >
              <DocumentTextIcon class="h-4 w-4 flex-shrink-0" :style="{ color: 'var(--text-muted)' }" />
              <span class="truncate" :style="{ color: 'var(--text-secondary)' }">{{ config.java_path || '点击选择 Java 可执行文件...' }}</span>
            </div>
            <button
              class="rounded-lg px-4 py-2.5 text-sm text-white transition-all active:scale-95"
              :style="{ background: 'var(--accent-600)' }"
              @click="selectJavaPath"
            >浏览</button>
          </div>
        </div>

        <!-- 安装目录 -->
        <div>
          <label class="mb-1.5 block text-sm font-medium" :style="{ color: 'var(--text-secondary)' }">安装目录</label>
          <div class="flex gap-2">
            <div
              class="flex flex-1 items-center gap-2.5 rounded-lg px-3.5 py-2.5 text-sm cursor-pointer transition-all hover:opacity-80"
              :style="{ background: 'var(--bg-tertiary)' }"
              @click="selectInstallDir"
            >
              <FolderOpenIcon class="h-4 w-4 flex-shrink-0" :style="{ color: 'var(--text-muted)' }" />
              <span class="truncate" :style="{ color: 'var(--text-secondary)' }">{{ config.install_dir || '点击选择安装目录...' }}</span>
            </div>
            <button
              class="rounded-lg px-4 py-2.5 text-sm text-white transition-all active:scale-95"
              :style="{ background: 'var(--accent-600)' }"
              @click="selectInstallDir"
            >浏览</button>
          </div>
        </div>

        <!-- JVM 参数 -->
        <div>
          <label class="mb-1.5 block text-sm font-medium" :style="{ color: 'var(--text-secondary)' }">JVM 额外参数</label>
          <input
            v-model="config.jvm_args" type="text" placeholder="-XX:+UseG1GC"
            class="w-full rounded-lg px-3.5 py-2.5 text-sm outline-none transition-shadow"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-secondary)' }"
          />
        </div>
      </div>
    </section>

    <!-- 保存 -->
    <div class="flex items-center gap-4">
      <button
        class="rounded-lg px-6 py-2.5 text-sm font-medium text-white transition-all active:scale-95 disabled:opacity-40"
        :style="{ background: 'var(--accent-600)' }"
        :disabled="saving"
        @click="saveConfig"
      >{{ saving ? '保存中...' : '保存设置' }}</button>
      <span v-if="saved" class="text-sm flex items-center gap-1" :style="{ color: 'var(--success)' }">
        <CheckCircleIcon class="h-4 w-4" /> 已保存
      </span>
    </div>
  </div>
</template>

<style scoped>
.fade-enter-active, .fade-leave-active { transition: opacity 0.3s; }
.fade-enter-from, .fade-leave-to { opacity: 0; }
</style>
