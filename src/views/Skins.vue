<script setup>
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { appDataDir } from "@tauri-apps/api/path";
import { open } from "@tauri-apps/plugin-dialog";
import { ArrowUpTrayIcon, ArrowPathIcon } from "@heroicons/vue/24/outline";
import { useAppStore } from "../stores/index.js";

const store = useAppStore();
const appDir = ref("");
const skins = ref([]);
const renaming = ref(null);
const newName = ref("");
const loading = ref(true);
const uploading = ref(false);
const applying = ref(false);
const resetting = ref(false);

async function loadSkins() {
  try {
    skins.value = await invoke("list_skins", { appDir: appDir.value });
  } catch (e) {
    store.toastError("加载皮肤列表失败: " + e);
  } finally {
    loading.value = false;
  }
}

async function uploadSkin() {
  try {
    const selected = await open({
      multiple: false,
      filters: [{ name: "PNG 图片", extensions: ["png"] }],
    });
    if (selected) {
      uploading.value = true;
      await invoke("upload_skin", { appDir: appDir.value, sourcePath: selected });
      await loadSkins();
      store.toastSuccess("皮肤上传成功");
    }
  } catch (e) {
    store.toastError("上传失败: " + e);
  } finally {
    uploading.value = false;
  }
}

async function applySkin(name) {
  try {
    applying.value = name;
    await invoke("apply_skin", { appDir: appDir.value, skinName: name });
    await loadSkins();
    store.toastSuccess("皮肤已应用");
  } catch (e) {
    store.toastError("应用失败: " + e);
  } finally {
    applying.value = false;
  }
}

async function renameSkin(oldName) {
  if (!newName.value || !newName.value.endsWith(".png")) {
    store.toastError("文件名必须以 .png 结尾");
    return;
  }
  try {
    await invoke("rename_skin", {
      appDir: appDir.value,
      oldName,
      newName: newName.value,
    });
    renaming.value = null;
    newName.value = "";
    await loadSkins();
    store.toastSuccess("重命名成功");
  } catch (e) {
    store.toastError("重命名失败: " + e);
  }
}

async function deleteSkin(name) {
  if (!confirm(`确定删除皮肤 "${name}"？`)) return;
  try {
    await invoke("delete_skin", { appDir: appDir.value, skinName: name });
    await loadSkins();
    store.toastSuccess("皮肤已删除");
  } catch (e) {
    store.toastError("删除失败: " + e);
  }
}

async function resetSkin() {
  if (!confirm("确定重置为默认皮肤？当前应用的皮肤将被移除。")) return;
  try {
    resetting.value = true;
    await invoke("reset_skin", { appDir: appDir.value });
    await loadSkins();
    store.toastSuccess("皮肤已重置为默认");
  } catch (e) {
    store.toastError("重置失败: " + e);
  } finally {
    resetting.value = false;
  }
}

onMounted(async () => {
  try {
    appDir.value = await appDataDir();
    await loadSkins();
  } catch (e) {
    store.toastError("初始化失败: " + e);
  }
});
</script>

<template>
  <div class="p-6 space-y-6">
    <div class="flex items-center justify-between">
      <h1 class="text-lg font-bold" :style="{ color: 'var(--text-primary)' }">皮肤设置</h1>
      <div class="flex gap-2">
        <button
          class="flex items-center gap-1 rounded-lg px-4 py-2 text-sm text-white transition-all active:scale-95 disabled:opacity-50"
          :style="{ background: 'var(--accent-600)' }"
          :disabled="uploading"
          @click="uploadSkin"
        >
          <ArrowUpTrayIcon class="h-4 w-4" />
          {{ uploading ? "上传中..." : "上传皮肤" }}
        </button>
        <button
          class="flex items-center gap-1 rounded-lg px-4 py-2 text-sm transition-all active:scale-95 disabled:opacity-50"
          :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-secondary)' }"
          :disabled="resetting"
          @click="resetSkin"
        >
          <ArrowPathIcon class="h-4 w-4" />
          {{ resetting ? "重置中..." : "重置默认" }}
        </button>
      </div>
    </div>

    <!-- Loading -->
    <div v-if="loading" class="flex items-center justify-center py-20" :style="{ color: 'var(--text-muted)' }">
      <ArrowPathIcon class="h-5 w-5 animate-spin mr-2" />加载中...
    </div>

    <template v-else>
      <div class="flex flex-col md:flex-row gap-6">
        <!-- 左侧预览 -->
        <div class="flex flex-col items-center gap-3">
          <div class="flex items-center justify-center rounded-lg w-40 h-60" :style="{ background: 'var(--bg-secondary)' }">
            <div v-if="skins.find(s => s.is_active)" class="text-center">
              <div class="mx-auto mb-2 h-32 w-32 rounded-full flex items-center justify-center border-2" :style="{ background: 'var(--bg-tertiary)', borderColor: 'var(--border-color)' }">
                <span class="text-3xl" :style="{ color: 'var(--text-muted)' }">&#9787;</span>
              </div>
              <p class="px-2 text-xs truncate max-w-[140px]" :style="{ color: 'var(--text-muted)' }">
                {{ skins.find(s => s.is_active).name }}
              </p>
            </div>
            <div v-else class="text-center">
              <div class="mx-auto mb-2 h-32 w-32 rounded-full flex items-center justify-center border-2" :style="{ background: 'var(--bg-tertiary)', borderColor: 'var(--border-color)' }">
                <span class="text-3xl" :style="{ color: 'var(--text-muted)' }">?</span>
              </div>
              <p class="text-xs" :style="{ color: 'var(--text-muted)' }">无皮肤</p>
            </div>
          </div>
        </div>

        <!-- 右侧列表 -->
        <div class="flex-1 space-y-2">
          <h2 class="text-sm font-medium" :style="{ color: 'var(--text-muted)' }">皮肤列表 ({{ skins.length }})</h2>
          <div v-if="!skins.length" class="rounded-lg p-8 text-center space-y-3" :style="{ background: 'var(--bg-secondary)' }">
            <p class="text-sm" :style="{ color: 'var(--text-muted)' }">你还没有上传皮肤</p>
            <button
              class="inline-flex items-center gap-1 rounded-lg px-4 py-2 text-sm text-white transition-all active:scale-95"
              :style="{ background: 'var(--accent-600)' }"
              @click="uploadSkin"
            >
              <ArrowUpTrayIcon class="h-4 w-4" />上传你的第一个皮肤
            </button>
          </div>
          <div
            v-for="skin in skins"
            :key="skin.name"
            class="flex items-center gap-3 rounded-lg p-3" :style="{ background: 'var(--bg-secondary)' }"
          >
            <div class="h-10 w-10 flex-shrink-0 rounded-full flex items-center justify-center text-sm" :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }">
              &#9787;
            </div>

            <div v-if="renaming === skin.name" class="flex flex-1 items-center gap-2">
              <input
                v-model="newName"
                type="text"
                class="flex-1 rounded px-2 py-1 text-sm outline-none"
                :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-primary)' }"
                :placeholder="skin.name"
                @keyup.enter="renameSkin(skin.name)"
              />
              <button class="text-xs transition-colors" :style="{ color: 'var(--accent-400)' }" @click="renameSkin(skin.name)">确定</button>
              <button class="text-xs transition-colors" :style="{ color: 'var(--text-muted)' }" @click="renaming = null">取消</button>
            </div>
            <div v-else class="flex-1 min-w-0">
              <p class="truncate text-sm" :style="{ color: 'var(--text-primary)' }">{{ skin.name }}</p>
              <p class="text-xs" :style="{ color: 'var(--text-muted)' }">
                {{ (skin.size / 1024).toFixed(0) }} KB
                <span v-if="skin.is_active" class="ml-2" :style="{ color: 'var(--success)' }">当前使用</span>
              </p>
            </div>

            <div class="flex gap-1">
              <button
                v-if="!skin.is_active"
                class="rounded px-2 py-1 text-xs transition-all active:scale-95 disabled:opacity-50"
                :style="{ background: 'var(--success)', color: '#fff' }"
                :disabled="applying === skin.name"
                @click="applySkin(skin.name)"
              >
                {{ applying === skin.name ? "应用中..." : "应用" }}
              </button>
              <button
                class="rounded px-2 py-1 text-xs transition-all active:scale-95"
                :style="{ background: 'var(--bg-tertiary)', color: 'var(--text-muted)' }"
                @click="renaming = skin.name; newName = skin.name"
              >
                重命名
              </button>
              <button
                class="rounded px-2 py-1 text-xs transition-all active:scale-95"
                :style="{ background: 'var(--danger)', color: '#fff' }"
                @click="deleteSkin(skin.name)"
              >
                删除
              </button>
            </div>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>
