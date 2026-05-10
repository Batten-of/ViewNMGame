<script setup>
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { appDataDir } from "@tauri-apps/api/path";
import { open } from "@tauri-apps/plugin-dialog";
import { ArrowUpTrayIcon, ArrowPathIcon } from "@heroicons/vue/24/outline";

const appDir = ref("");
const skins = ref([]);
const renaming = ref(null);
const newName = ref("");

async function loadSkins() {
  try {
    skins.value = await invoke("list_skins", { appDir: appDir.value });
  } catch (e) {
    console.error("加载皮肤列表失败:", e);
  }
}

async function uploadSkin() {
  try {
    const selected = await open({
      multiple: false,
      filters: [{ name: "PNG 图片", extensions: ["png"] }],
    });
    if (selected) {
      await invoke("upload_skin", { appDir: appDir.value, sourcePath: selected });
      await loadSkins();
    }
  } catch (e) {
    alert("上传失败: " + e);
  }
}

async function applySkin(name) {
  try {
    await invoke("apply_skin", { appDir: appDir.value, skinName: name });
    await loadSkins();
  } catch (e) {
    alert("应用失败: " + e);
  }
}

async function renameSkin(oldName) {
  if (!newName.value || !newName.value.endsWith(".png")) {
    alert("文件名必须以 .png 结尾");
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
  } catch (e) {
    alert("重命名失败: " + e);
  }
}

async function deleteSkin(name) {
  if (!confirm(`确定删除皮肤 "${name}"？`)) return;
  try {
    await invoke("delete_skin", { appDir: appDir.value, skinName: name });
    await loadSkins();
  } catch (e) {
    alert("删除失败: " + e);
  }
}

async function resetSkin() {
  try {
    await invoke("reset_skin", { appDir: appDir.value });
    await loadSkins();
  } catch (e) {
    alert("重置失败: " + e);
  }
}

onMounted(async () => {
  appDir.value = await appDataDir();
  await loadSkins();
});
</script>

<template>
  <div class="p-6 space-y-6">
    <div class="flex items-center justify-between">
      <h1 class="text-lg font-bold text-white">皮肤设置</h1>
      <div class="flex gap-2">
        <button
          class="flex items-center gap-1 rounded-lg bg-blue-600 px-4 py-2 text-sm text-white hover:bg-blue-700 transition-colors"
          @click="uploadSkin"
        >
          <ArrowUpTrayIcon class="h-4 w-4" />
          上传皮肤
        </button>
        <button
          class="flex items-center gap-1 rounded-lg bg-gray-600 px-4 py-2 text-sm text-white hover:bg-gray-500 transition-colors"
          @click="resetSkin"
        >
          <ArrowPathIcon class="h-4 w-4" />
          重置默认
        </button>
      </div>
    </div>

    <div class="flex flex-col md:flex-row gap-6">
      <!-- 左侧预览 -->
      <div class="flex flex-col items-center gap-3">
        <div class="flex items-center justify-center rounded-lg bg-gray-800 w-40 h-60">
          <div v-if="skins.find(s => s.is_active)" class="text-center">
            <div class="mx-auto mb-2 h-32 w-32 rounded-full bg-gray-600 flex items-center justify-center border-2 border-gray-500">
              <span class="text-3xl text-gray-400">&#9787;</span>
            </div>
            <p class="px-2 text-xs text-gray-400 truncate max-w-[140px]">
              {{ skins.find(s => s.is_active).name }}
            </p>
          </div>
          <div v-else class="text-center">
            <div class="mx-auto mb-2 h-32 w-32 rounded-full bg-gray-600 flex items-center justify-center border-2 border-gray-500">
              <span class="text-3xl text-gray-500">?</span>
            </div>
            <p class="text-xs text-gray-400">无皮肤</p>
          </div>
        </div>
      </div>

      <!-- 右侧列表 -->
      <div class="flex-1 space-y-2">
        <h2 class="text-sm font-medium text-gray-400">皮肤列表 ({{ skins.length }})</h2>
        <div v-if="!skins.length" class="rounded-lg bg-gray-800 p-6 text-center text-sm text-gray-500">
          暂无皮肤，点击"上传皮肤"添加
        </div>
        <div
          v-for="skin in skins"
          :key="skin.name"
          class="flex items-center gap-3 rounded-lg bg-gray-800 p-3"
        >
          <div class="h-10 w-10 flex-shrink-0 rounded-full bg-gray-600 flex items-center justify-center text-sm text-gray-400">
            &#9787;
          </div>

          <div v-if="renaming === skin.name" class="flex flex-1 items-center gap-2">
            <input
              v-model="newName"
              type="text"
              class="flex-1 rounded bg-gray-700 px-2 py-1 text-sm text-gray-200 outline-none"
              :placeholder="skin.name"
              @keyup.enter="renameSkin(skin.name)"
            />
            <button class="text-xs text-blue-400 hover:text-blue-300" @click="renameSkin(skin.name)">确定</button>
            <button class="text-xs text-gray-400 hover:text-gray-300" @click="renaming = null">取消</button>
          </div>
          <div v-else class="flex-1 min-w-0">
            <p class="truncate text-sm text-gray-200">{{ skin.name }}</p>
            <p class="text-xs text-gray-500">
              {{ (skin.size / 1024).toFixed(0) }} KB
              <span v-if="skin.is_active" class="ml-2 text-green-400">当前使用</span>
            </p>
          </div>

          <div class="flex gap-1">
            <button
              v-if="!skin.is_active"
              class="rounded bg-green-600/20 px-2 py-1 text-xs text-green-400 hover:bg-green-600/40 transition-colors"
              @click="applySkin(skin.name)"
            >
              应用
            </button>
            <button
              class="rounded bg-gray-600/20 px-2 py-1 text-xs text-gray-400 hover:bg-gray-600/40 transition-colors"
              @click="renaming = skin.name; newName = skin.name"
            >
              重命名
            </button>
            <button
              class="rounded bg-red-600/20 px-2 py-1 text-xs text-red-400 hover:bg-red-600/40 transition-colors"
              @click="deleteSkin(skin.name)"
            >
              删除
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
