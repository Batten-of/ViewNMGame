import { ref, onMounted, onUnmounted, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useAppStore } from "../stores/index";
import { extractGameVersion, detectLoader, toMajorMinor, formatSize } from "../utils/format";

/**
 * 通用的"在线浏览+本地管理"逻辑 — Shaders & Resourcepacks 共用
 * @param {Object} opts
 * @param {string} opts.projectType   - "shader" | "resourcepack"
 * @param {string} opts.subDir        - "shaderpacks" | "resourcepacks"
 * @param {string|null} opts.loader   - default loader for install (e.g. "iris")
 * @param {string[]|null} opts.defaultLoaderSlugs - default loader filters for search
 */
export function useContentBrowser(opts) {
  const store = useAppStore();

  const installedVersions = ref([]);
  const targetVersion = ref("");
  const installDir = ref("");
  const activeTab = ref("online");

  // 在线搜索
  const searchQuery = ref("");
  const selectedGameVersion = ref(null);
  const selectedLoaders = ref(opts.defaultLoaderSlugs || []);
  const results = ref([]);
  const totalCount = ref(0);
  const localPage = ref(1);
  const loadingOnline = ref(false);
  const installingId = ref("");
  const showBanner = ref(false);
  const installedIdForBanner = ref("");

  // 已安装
  const installedFiles = ref([]);
  const loadingInstalled = ref(false);

  const PAGE_SIZE = 20;
  let _reqSeq = 0;

  async function loadVersions() {
    try {
      installDir.value = await invoke("get_default_install_dir");
      installedVersions.value = await invoke("get_downloaded_items", { installDir: installDir.value });
      if (installedVersions.value.length > 0 && !targetVersion.value)
        targetVersion.value = installedVersions.value[0].name;
    } catch (e) { store.toastError("加载版本列表失败: " + e); }
  }

  async function loadInstalled() {
    if (!targetVersion.value) return;
    loadingInstalled.value = true;
    try {
      const vd = installDir.value + "/MC_versions/" + targetVersion.value;
      installedFiles.value = await invoke("get_installed_files", { versionDir: vd, subDir: opts.subDir });
    } catch (_) { installedFiles.value = []; }
    finally { loadingInstalled.value = false; }
  }

  async function doSearch(page) {
    const seq = ++_reqSeq;
    if (page) localPage.value = page;
    loadingOnline.value = true;
    try {
      const resp = await invoke("search_mods", {
        searchFilter: searchQuery.value.trim() || null,
        gameVersion: selectedGameVersion.value || null,
        projectType: opts.projectType,
        categorySlug: null, categorySlugs: null,
        loaderSlugs: selectedLoaders.value.length ? selectedLoaders.value : null,
        sort: null,
        offset: (localPage.value - 1) * PAGE_SIZE,
      });
      if (seq === _reqSeq) { results.value = resp.results || []; totalCount.value = resp.total_count || 0; }
    } catch (e) { if (seq === _reqSeq) store.toastError("搜索失败: " + e); results.value = []; }
    finally { loadingOnline.value = false; }
  }

  watch(targetVersion, (ver) => {
    if (!ver) return;
    selectedGameVersion.value = toMajorMinor(extractGameVersion(ver));
    doSearch(1);
  });

  async function install(item) {
    if (!targetVersion.value) { store.toastError("请选择目标版本"); return; }
    installingId.value = item.id;
    installedIdForBanner.value = item.id;
    showBanner.value = true; // 立即显示推荐横幅，不等下载完成
    try {
      const vd = installDir.value + "/MC_versions/" + targetVersion.value;
      const result = await invoke("install_to_directory", {
        modId: item.id, gameVersionStr: toMajorMinor(extractGameVersion(targetVersion.value)),
        versionDir: vd, subDir: opts.subDir, loader: opts.loader,
      });
      store.toastSuccess(result);
      if (activeTab.value === "installed") await loadInstalled();
    } catch (e) { store.toastError("安装失败: " + e); }
    finally { installingId.value = ""; }
  }

  async function toggleFile(file) {
    try {
      const result = await invoke("toggle_mod", { filePath: file.file_path, enable: file.disabled });
      store.toastSuccess(result);
      await loadInstalled();
    } catch (e) { store.toastError("操作失败: " + e); }
  }

  async function deleteFile(file) {
    if (!confirm(`确定删除 "${file.file_name}"？`)) return;
    try {
      const result = await invoke("delete_mod", { filePath: file.file_path });
      store.toastSuccess(result);
      await loadInstalled();
    } catch (e) { store.toastError("删除失败: " + e); }
  }

  onMounted(async () => { await loadVersions(); await doSearch(1); });
  // 监听下载进度
  const installProgress = ref({ downloaded_bytes: 0, total_bytes: 0, speed: 0 });
  let unlistenProgress = null;
  onMounted(() => {
    listen("mod-install-progress", (event) => {
      if (event.payload.id === installingId.value) installProgress.value = event.payload;
    }).then(fn => unlistenProgress = fn);
  });
  onUnmounted(() => { if (unlistenProgress) unlistenProgress(); });

  return {
    installedVersions, targetVersion, installDir, activeTab,
    searchQuery, selectedGameVersion, selectedLoaders,
    results, totalCount, localPage, loadingOnline,
    installingId, installProgress, showBanner, installedIdForBanner,
    installedFiles, loadingInstalled,
    loadVersions, loadInstalled, doSearch,
    install, toggleFile, deleteFile, PAGE_SIZE,
    extractGameVersion, detectLoader, toMajorMinor, formatSize,
    PAGE_SIZE,
  };
}
