<script setup>
import { onMounted, onUnmounted, ref } from "vue";
import { useAppStore } from "../stores/index";
import { useThemeStore } from "../stores/theme";
import { useRouter } from "vue-router";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  HomeIcon, PuzzlePieceIcon, CubeIcon,
  ArchiveBoxIcon, PaintBrushIcon,
  ClipboardDocumentListIcon, Cog6ToothIcon,
  UserCircleIcon, MagnifyingGlassIcon,
  ArrowDownTrayIcon, Bars3Icon,
  SunIcon, PhotoIcon, WifiIcon, LinkIcon,
  ExclamationTriangleIcon,
} from "@heroicons/vue/24/outline";

const store = useAppStore();
const theme = useThemeStore();
const router = useRouter();

let unlistenExit = null;
let appDir = "";
const showAlphaDialog = ref(false);
const alphaAgreeing = ref(false);
const showCrashDialog = ref(false);
const crashExitCode = ref(0);
const crashAnalysis = ref(null);
const crashFixing = ref(false);

onMounted(async () => {
  try {
    appDir = await invoke("get_default_install_dir");
    const cfg = await invoke("get_config", { appDir });
    theme.applySaved(cfg);
    if (!cfg.alpha_agreed) {
      showAlphaDialog.value = true;
    }
  } catch (_) {
    console.error("加载配置失败");
  }
  if (theme.currentTheme.class) {
    document.documentElement.className = theme.currentTheme.class;
  }

  // 监听游戏进程退出
  unlistenExit = await listen("game-exited", (event) => {
    store.setGameRunning(false);
    const code = event.payload?.exit_code;
    if (code !== 0) {
      crashExitCode.value = code;
      showCrashDialog.value = true;
      crashAnalysis.value = null;
      // 异步分析崩溃日志（用事件携带的版本号）
      const crashVersionId = event.payload?.version_id || store.selectedVersion;
      if (appDir && crashVersionId) {
        const vd = appDir + "/MC_versions/" + crashVersionId;
        invoke("analyze_crash_log", { versionDir: vd }).then(r => {
          crashAnalysis.value = r;
        }).catch(() => {});
      }
    }
  });

  store.startNetworkMonitor();
});

async function agreeAlpha() {
  alphaAgreeing.value = true;
  try {
    const cfg = await invoke("get_config", { appDir });
    cfg.alpha_agreed = true;
    await invoke("save_config", { appDir, config: cfg });
    showAlphaDialog.value = false;
  } catch (_) {
    showAlphaDialog.value = false;
  }
  finally { alphaAgreeing.value = false; }
}

async function rejectAlpha() {
  await invoke("exit_app");
}

function dismissCrash() {
  showCrashDialog.value = false;
  crashAnalysis.value = null;
}

async function autoFixSuggestion(suggestion) {
  if (!suggestion.auto_fixable || crashFixing.value) return;
  crashFixing.value = true;
  try {
    const vd = appDir + "/MC_versions/" + (store.selectedVersion || "");
    if (suggestion.action === "install" || suggestion.action === "replace") {
      const modId = suggestion.mod_id || suggestion.mod_name;
      await invoke("install_to_directory", {
        modId, gameVersionStr: null,
        versionDir: vd, subDir: "mods", loader: null,
      });
      store.toastSuccess(`已安装: ${suggestion.mod_name}`);
    } else if (suggestion.action === "update_loader") {
      store.toastInfo("请手动更新 Fabric Loader: " + suggestion.mod_name);
    }
  } catch (e) { store.toastError("修复失败: " + e); }
  finally { crashFixing.value = false; }
}

function goToLogs() {
  showCrashDialog.value = false;
  router.push("/logs");
}

function goToSettings() {
  showCrashDialog.value = false;
  router.push("/settings");
}

async function relaunchAfterCrash() {
  showCrashDialog.value = false;
  try {
    const version = store.selectedVersion;
    if (!version) { store.toastError("未找到版本信息"); return; }
    const cfg = await invoke("get_config", { appDir });
    const result = await invoke("launch_minecraft", {
      versionId: version,
      installDir: appDir,
      javaPath: (cfg.java_path || ""),
      memoryMb: cfg.memory_mb || 2048,
      jvmArgs: cfg.jvm_args || "",
      launchPreset: cfg.launch_preset || "high_quality",
    });
    if (result.success) { store.setGameRunning(true); store.toastSuccess(`Minecraft ${version} 已启动`); }
    else store.toastError("启动失败: " + result.message);
  } catch (e) { store.toastError("重新启动失败: " + e); }
}

onUnmounted(() => {
  if (unlistenExit) unlistenExit();
  store.stopNetworkMonitor();
});

const navItems = [
  { name: "首页", path: "/", icon: HomeIcon },
  { name: "游戏管理", path: "/games", icon: PuzzlePieceIcon },
  { name: "模组安装", path: "/mods", icon: CubeIcon },
  { name: "下载管理", path: "/downloads", icon: ArrowDownTrayIcon },
  { name: "光影管理", path: "/shaders", icon: SunIcon },
  { name: "资源包", path: "/resourcepacks", icon: PhotoIcon },
  { name: "V-Link 联机", path: "/vlink", icon: LinkIcon },
  { name: "组合包安装", path: "/packs", icon: ArchiveBoxIcon },
  { name: "皮肤设置", path: "/skins", icon: PaintBrushIcon },
  { name: "日志查看", path: "/logs", icon: ClipboardDocumentListIcon },
  { name: "设置", path: "/settings", icon: Cog6ToothIcon },
];
</script>

<template>
  <div class="flex h-screen flex-col" :style="{ background: 'var(--bg-primary)', color: 'var(--text-primary)' }">
    <!-- ===== 顶部栏 ===== -->
    <header
      class="fixed top-0 left-0 right-0 z-50 flex h-14 items-center px-4 shadow-lg"
      :style="{ background: 'var(--bg-secondary)', borderBottom: '1px solid var(--border-color)' }"
    >
      <div class="flex items-center gap-2.5">
        <img src="/logo.ico" alt="Logo" class="h-8 w-8" />
        <span class="text-lg font-bold tracking-tight" :style="{ color: 'var(--accent-400)' }">ViewNMGame</span>
      </div>

      <div class="mx-auto hidden sm:flex flex-1 justify-center px-4 max-w-xl">
        <div class="relative w-full">
          <MagnifyingGlassIcon class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2" style="color:var(--text-muted)" />
          <input
            type="text" placeholder="搜索..."
            class="w-full rounded-lg py-2 pl-10 pr-4 text-sm outline-none"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-primary)' }"
          />
        </div>
      </div>

      <div class="flex items-center gap-2">
        <button
          class="rounded-lg p-1.5 transition-colors hover:opacity-70"
          :style="{ color: 'var(--text-muted)' }"
          @click="theme.toggleSidebar()"
          title="切换侧栏"
        >
          <Bars3Icon class="h-5 w-5" />
        </button>
        <button
          class="rounded-lg p-1.5 transition-colors"
          :style="{ color: 'var(--text-muted)' }"
          @click="router.push('/settings')"
          title="设置"
        >
          <Cog6ToothIcon class="h-5 w-5" />
        </button>
        <div class="relative group ml-1">
          <UserCircleIcon class="h-6 w-6" :style="{ color: 'var(--text-muted)' }" />
          <span
            class="absolute -bottom-6 left-1/2 -translate-x-1/2 hidden group-hover:block whitespace-nowrap rounded px-2 py-0.5 text-xs shadow"
            :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
          >未登录</span>
        </div>
      </div>
    </header>

    <!-- QQ 反馈群横幅 -->
    <div class="fixed top-14 left-0 right-0 z-40 flex items-center justify-center gap-2 px-4 py-1.5 text-xs"
      style="background: linear-gradient(135deg, #12b7f5, #0d8ed9); color: #fff; box-shadow: 0 1px 3px rgba(0,0,0,0.2);">
      <span>💬 遇到问题？加入官方反馈 QQ 群：<b>527872467</b></span>
      <button class="rounded px-2 py-0.5 text-[10px] font-bold underline opacity-90 hover:opacity-100 active:scale-95"
        @click="navigator.clipboard.writeText('527872467'); store.toastSuccess('QQ 群号已复制')">复制群号</button>
    </div>

    <!-- 网络状态横幅（QQ 横幅下方） -->
    <div
      v-if="!store.networkOk"
      class="fixed z-40 flex items-center justify-center gap-2 px-4 py-1.5 text-xs font-medium left-0 right-0"
      :style="{
        top: '84px',
        background: store.networkLatency > 0 ? '#f59e0b' : '#ef4444',
        color: '#fff',
      }"
    >
      <ExclamationTriangleIcon class="h-4 w-4" />
      <span>{{ store.networkMessage || '网络不可用' }}</span>
      <button class="ml-2 underline opacity-80 hover:opacity-100" @click="store.checkNetwork()">重试</button>
    </div>

    <!-- ===== 主体 ===== -->
    <div class="flex flex-1 transition-all duration-300" :style="{ paddingTop: store.networkOk ? '84px' : '112px' }">
      <!-- 左侧导航 -->
      <aside
        class="fixed left-0 top-14 bottom-8 overflow-y-auto border-r transition-all duration-300 ease-in-out z-40"
        :style="{
          width: theme.sidebarCollapsed ? '56px' : '200px',
          background: 'var(--bg-secondary)',
          borderColor: 'var(--border-color)',
        }"
      >
        <nav class="flex flex-col py-2">
          <router-link
            v-for="item in navItems"
            :key="item.path"
            :to="item.path"
            :aria-label="item.name"
            :aria-current="$route.path === item.path ? 'page' : undefined"
            class="group flex items-center gap-3 px-4 py-2.5 text-sm transition-all duration-200 mx-2 rounded-lg"
            :style="{
              color: $route.path === item.path ? 'var(--accent-400)' : 'var(--text-muted)',
              background: $route.path === item.path ? 'color-mix(in srgb, var(--accent-400) 12%, transparent)' : 'transparent',
              justifyContent: theme.sidebarCollapsed ? 'center' : 'flex-start',
            }"
          >
            <component :is="item.icon" class="h-5 w-5 flex-shrink-0" />
            <span
              class="overflow-hidden whitespace-nowrap transition-all duration-300"
              :style="{
                width: theme.sidebarCollapsed ? '0' : 'auto',
                opacity: theme.sidebarCollapsed ? '0' : '1',
              }"
            >{{ item.name }}</span>
            <span
              v-if="$route.path === item.path && !theme.sidebarCollapsed"
              class="ml-auto h-1.5 w-1.5 rounded-full"
              :style="{ background: 'var(--accent-400)' }"
            ></span>
          </router-link>
        </nav>
      </aside>

      <!-- 主内容 -->
      <main
        class="flex-1 overflow-y-auto pb-8 transition-all duration-300 ease-in-out"
        :style="{
          marginLeft: theme.sidebarCollapsed ? '56px' : '200px',
          background: 'var(--bg-primary)',
        }"
      >
        <router-view v-slot="{ Component }">
          <transition name="page" mode="out-in">
            <component :is="Component" />
          </transition>
        </router-view>
      </main>
    </div>

    <!-- ===== 底部作者栏 ===== -->
    <footer
      class="fixed bottom-0 left-0 right-0 z-50 flex h-8 items-center justify-center px-4 text-xs shadow-sm"
      :style="{ background: 'var(--bg-secondary)', borderTop: '1px solid var(--border-color)', color: 'var(--text-muted)' }"
    >
      <span>作者：ViewNM Studio X ViewNM Game Studio</span>
    </footer>

    <!-- ===== A测公告弹窗 ===== -->
    <teleport to="body">
      <div
        v-if="showAlphaDialog"
        class="fixed inset-0 z-[200] flex items-center justify-center"
        :style="{ background: 'rgba(0,0,0,0.65)', backdropFilter: 'blur(4px)' }"
        @keydown.escape="rejectAlpha"
      >
        <div
          class="rounded-2xl shadow-2xl w-full max-w-lg mx-4 overflow-hidden"
          :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }"
        >
          <!-- 头部 -->
          <div class="px-6 pt-6 pb-4 text-center">
            <div class="inline-flex items-center gap-2 rounded-full px-4 py-1 text-xs font-bold mb-3"
              :style="{ background: '#f59e0b22', color: '#f59e0b', border: '1px solid #f59e0b44' }">
              <ExclamationTriangleIcon class="h-3.5 w-3.5" />
              先锋测试 A 测
            </div>
            <h2 class="text-xl font-bold" :style="{ color: 'var(--text-primary)' }">ViewNMGame 启动器</h2>
            <p class="text-sm mt-1" :style="{ color: 'var(--text-muted)' }">v0.2.0.1 · 内部先锋测试</p>
          </div>

          <!-- 内容 -->
          <div class="px-6 pb-2 space-y-3 text-sm" :style="{ color: 'var(--text-secondary)' }">
            <div class="rounded-xl p-4 space-y-2" :style="{ background: 'var(--bg-tertiary)' }">
              <p><strong>感谢参与 ViewNMGame 的先锋测试（A 测）！</strong></p>
              <p>本版本为早期测试版本，可能存在不稳定或未完善的功能。测试期间请注意以下条款：</p>
              <ul class="list-disc list-inside space-y-1 text-xs" :style="{ color: 'var(--text-muted)' }">
                <li>本软件仅供<span style="color: #f59e0b">个人测试使用</span>，<span style="color: #ef4444">禁止对外传播、分享或公开分发</span></li>
                <li>仅允许在<span style="color: #f59e0b">您自己的电脑</span>上安装和使用</li>
                <li>不得将本软件用于任何商业用途</li>
                <li>测试期间收集的反馈仅用于改进产品质量</li>
              </ul>
            </div>
            <p class="text-xs" :style="{ color: 'var(--text-muted)' }">
              点击「同意并继续」即表示您已阅读并同意以上测试条款。如您不同意，请点击「拒绝」或关闭此窗口，平台将自动退出。
            </p>
          </div>

          <!-- 按钮 -->
          <div class="px-6 pb-6 pt-4 flex gap-3">
            <button
              class="flex-1 rounded-xl px-4 py-2.5 text-sm font-medium transition-all active:scale-95"
              :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
              @click="rejectAlpha"
            >拒绝</button>
            <button
              class="flex-1 rounded-xl px-4 py-2.5 text-sm font-medium text-white transition-all active:scale-95 disabled:opacity-60"
              :style="{ background: 'var(--accent-600)' }"
              :disabled="alphaAgreeing"
              @click="agreeAlpha"
            >{{ alphaAgreeing ? '处理中...' : '同意并继续' }}</button>
          </div>
        </div>
      </div>
    </teleport>

    <!-- ===== 崩溃恢复弹窗 ===== -->
    <teleport to="body">
      <div
        v-if="showCrashDialog"
        class="fixed inset-0 z-[200] flex items-center justify-center"
        :style="{ background: 'rgba(0,0,0,0.65)', backdropFilter: 'blur(4px)' }"
        @keydown.escape="dismissCrash"
      >
        <div
          class="rounded-2xl shadow-2xl w-full max-w-md mx-4 overflow-hidden"
          :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--border-color)' }"
        >
          <div class="px-6 pt-6 pb-4 text-center">
            <div class="inline-flex items-center gap-2 rounded-full px-4 py-1 text-xs font-bold mb-3"
              :style="{ background: '#ef444422', color: '#ef4444', border: '1px solid #ef444444' }">
              <ExclamationTriangleIcon class="h-3.5 w-3.5" />
              游戏异常退出
            </div>
            <h2 class="text-xl font-bold" :style="{ color: 'var(--text-primary)' }">Minecraft 意外退出</h2>
            <p class="text-sm mt-1" :style="{ color: 'var(--text-muted)' }">
              退出码: {{ crashExitCode }}
              <template v-if="crashExitCode === 1"> (常见于模组冲突或内存不足)</template>
              <template v-else-if="crashExitCode === -1"> (进程异常终止)</template>
              <template v-else-if="crashExitCode === -1073740791 || crashExitCode === -1073741819"> (可能是显卡驱动问题)</template>
            </p>
          </div>

          <!-- 崩溃分析结果 -->
          <div v-if="crashAnalysis && crashAnalysis.suggestions.length" class="px-6 pb-2 space-y-2">
            <div class="rounded-lg p-3 text-sm font-bold"
              :style="{ background:'#f59e0b22', color:'#f59e0b', border:'1px solid #f59e0b44' }">
              ⚠ {{ crashAnalysis.summary }}
            </div>
            <div v-for="(s, i) in crashAnalysis.suggestions" :key="i"
              class="rounded-lg p-3 text-sm"
              :style="{ background:'var(--bg-tertiary)', border:'1px solid var(--border-color)' }">
              <p class="text-heading font-medium">{{ s.reason }}</p>
              <p v-if="s.target_version" class="text-xs text-faded mt-1">目标版本: {{ s.target_version }}</p>
              <button v-if="s.auto_fixable"
                class="mt-2 rounded-lg px-4 py-1.5 text-xs font-bold text-white transition-all active:scale-95 disabled:opacity-50"
                :style="{ background: crashFixing ? '#6b7280' : '#22c55e' }"
                :disabled="crashFixing"
                @click="autoFixSuggestion(s)">
                {{ crashFixing ? '修复中...' : '🔧 一键修复: ' + s.mod_name }}
              </button>
            </div>
          </div>
          <div v-else class="px-6 pb-2 space-y-3 text-sm" :style="{ color: 'var(--text-secondary)' }">
            <p :style="{ color: 'var(--text-muted)' }">游戏没有正常关闭。你可以尝试以下操作：</p>
            <ul class="space-y-2 text-xs" :style="{ color: 'var(--text-muted)' }">
              <li class="flex items-start gap-2"><span class="mt-0.5" :style="{ color: 'var(--accent-400)' }">1.</span>直接重新启动游戏</li>
              <li class="flex items-start gap-2"><span class="mt-0.5" :style="{ color: 'var(--accent-400)' }">2.</span>调整 JVM 参数或分配更多内存</li>
              <li class="flex items-start gap-2"><span class="mt-0.5" :style="{ color: 'var(--accent-400)' }">3.</span>查看日志文件</li>
            </ul>
          </div>

          <div class="px-6 pb-4 pt-2 space-y-2">
            <button
              class="w-full rounded-xl px-4 py-2.5 text-sm font-medium text-white transition-all active:scale-95"
              :style="{ background: 'var(--accent-600)' }"
              @click="relaunchAfterCrash"
            >重新启动</button>
            <div class="flex gap-3">
              <button
                class="flex-1 rounded-xl px-4 py-2 text-sm transition-all active:scale-95"
                :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
                @click="goToSettings"
              >调整设置</button>
              <button
                class="flex-1 rounded-xl px-4 py-2 text-sm transition-all active:scale-95"
                :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
                @click="goToLogs"
              >查看日志</button>
            </div>
            <button
              class="w-full rounded-xl px-4 py-2.5 text-sm transition-all active:scale-95"
              :style="{ background: 'transparent', color: 'var(--text-muted)' }"
              @click="dismissCrash"
            >我知道了</button>
          </div>
        </div>
      </div>
    </teleport>

    <!-- ===== Toast 通知 ===== -->
    <div class="fixed top-16 right-4 z-[100] flex flex-col gap-2 max-w-sm">
      <transition-group name="toast">
        <div
          v-for="t in store.toasts" :key="t.id"
          class="rounded-xl px-4 py-3 text-sm shadow-2xl flex items-center gap-2 backdrop-blur-md transition-all"
          :style="{
            background: (t.type === 'success' ? '#22c55e' : t.type === 'error' ? '#ef4444' : 'var(--accent-500)') + '22',
            border: '1px solid ' + (t.type === 'success' ? '#22c55e' : t.type === 'error' ? '#ef4444' : 'var(--accent-500)'),
            color: t.type === 'success' ? '#22c55e' : t.type === 'error' ? '#ef4444' : 'var(--accent-500)',
          }"
        >
          <span class="text-base">{{ {success:'✓',error:'✕',info:'ℹ'}[t.type] || 'ℹ' }}</span>
          <span>{{ t.message }}</span>
          <button class="ml-auto text-xs opacity-60 hover:opacity-100" @click="store.toasts = store.toasts.filter(x => x.id !== t.id)">✕</button>
        </div>
      </transition-group>
    </div>
  </div>
</template>



<style scoped>
.toast-enter-active { transition: all 0.3s ease-out; }
.toast-leave-active { transition: all 0.2s ease-in; }
.toast-enter-from { opacity: 0; transform: translateX(40px); }
.toast-leave-to { opacity: 0; transform: translateX(40px); }

.page-enter-active { transition: all 0.2s ease-out; }
.page-leave-active { transition: all 0.15s ease-in; }
.page-enter-from { opacity: 0; transform: translateY(8px); }
.page-leave-to { opacity: 0; transform: translateY(-8px); }
</style>
