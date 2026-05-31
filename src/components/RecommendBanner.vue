<script setup>
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { ArrowDownTrayIcon, XMarkIcon, LightBulbIcon } from "@heroicons/vue/24/outline";
import { useAppStore } from "../stores/index";

const props = defineProps({
  installedType: { type: String, required: true },
  installedModId: { type: String, required: true },
  loader: { type: String, default: null },
  gameVersion: { type: String, default: null },
  versionDir: { type: String, required: true },
});

const emit = defineEmits(["dismiss"]);

const store = useAppStore();
const items = ref([]);
const loading = ref(true);
const visible = ref(true);
const installingId = ref("");

const storageKey = `rec_dismiss_${props.installedModId}`;

async function load() {
  loading.value = true;
  try {
    items.value = await invoke("get_recommendations", {
      installedType: props.installedType,
      installedModId: props.installedModId,
      loader: props.loader,
      gameVersion: props.gameVersion,
    });
  } catch (_) {
    items.value = [];
  } finally {
    loading.value = false;
  }
}

async function installOne(item) {
  if (installingId.value) return;
  installingId.value = item.project_id;
  try {
    await invoke("install_to_directory", {
      modId: item.project_id,
      gameVersionStr: props.gameVersion,
      versionDir: props.versionDir,
      subDir: "mods",
      loader: props.loader,
    });
    store.toastSuccess(`已安装: ${item.title}`);
    items.value = items.value.filter(i => i.project_id !== item.project_id);
  } catch (e) {
    store.toastError(`安装失败: ${e}`);
  } finally {
    installingId.value = "";
  }
}

function dismiss() {
  visible.value = false;
  localStorage.setItem(storageKey, "1");
  emit("dismiss");
}

onMounted(() => {
  if (localStorage.getItem(storageKey)) {
    visible.value = false;
    return;
  }
  load();
});
</script>

<template>
  <div v-if="visible" class="rounded-xl overflow-hidden mb-4" :style="{ background: 'var(--bg-secondary)', border: '1px solid var(--accent-400)', borderLeftWidth: '3px' }">
    <!-- Header -->
    <div class="flex items-center justify-between px-4 py-3 border-b" :style="{ borderColor: 'var(--border-color)' }">
      <div class="flex items-center gap-2">
        <LightBulbIcon class="h-4 w-4" :style="{ color: 'var(--accent-400)' }" />
        <span class="text-sm font-semibold" :style="{ color: 'var(--text-primary)' }">推荐配套模组</span>
      </div>
      <button class="rounded p-1 transition-all active:scale-90" :style="{ color: 'var(--text-muted)' }" @click="dismiss">
        <XMarkIcon class="h-4 w-4" />
      </button>
    </div>

    <!-- Loading -->
    <div v-if="loading" class="flex items-center justify-center py-8">
      <div class="h-5 w-5 animate-spin rounded-full border-2" :style="{ borderColor: 'var(--bg-tertiary)', borderTopColor: 'var(--accent-500)' }"></div>
    </div>

    <!-- Empty -->
    <div v-else-if="!items.length" class="px-4 py-6 text-center text-xs text-faded">
      暂无推荐项，可能是网络异常或该内容暂无配套模组
    </div>

    <!-- Items Grid -->
    <div v-else class="grid grid-cols-1 sm:grid-cols-2 gap-px" :style="{ background: 'var(--border-color)' }">
      <div v-for="item in items" :key="item.project_id"
        class="flex items-center gap-3 p-3" :style="{ background: 'var(--bg-secondary)' }">
        <img v-if="item.icon_url" :src="item.icon_url" class="h-10 w-10 rounded-lg object-cover flex-shrink-0" @error="e => e.target.style.display='none'" />
        <div v-else class="h-10 w-10 rounded-lg flex-shrink-0 flex items-center justify-center" :style="{ background: 'var(--bg-tertiary)' }">
          <LightBulbIcon class="h-5 w-5" :style="{ color: 'var(--accent-400)' }" />
        </div>
        <div class="flex-1 min-w-0">
          <div class="flex items-center gap-1.5">
            <p class="truncate text-sm font-medium" :style="{ color: 'var(--text-primary)' }">{{ item.title }}</p>
            <span v-if="item.is_required" class="rounded px-1.5 py-0.5 text-[10px] font-medium flex-shrink-0" :style="{ background: '#ef444422', color: '#ef4444' }">必须</span>
          </div>
          <p class="truncate text-xs" :style="{ color: 'var(--text-muted)' }">{{ item.description }}</p>
        </div>
        <button
          class="rounded-lg px-3 py-1.5 text-xs font-medium text-white transition-all active:scale-95 disabled:opacity-50 flex-shrink-0"
          :style="{ background: 'var(--accent-600)' }"
          :disabled="installingId === item.project_id"
          @click="installOne(item)"
        >
          <ArrowDownTrayIcon v-if="installingId !== item.project_id" class="h-3.5 w-3.5" />
          {{ installingId === item.project_id ? '...' : '安装' }}
        </button>
      </div>
    </div>
  </div>
</template>
