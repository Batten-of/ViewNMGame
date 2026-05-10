import { defineStore } from "pinia";
import { invoke } from "@tauri-apps/api/core";

export const useGamesStore = defineStore("games", {
  state: () => ({
    manifest: null,
    versions: [],
    selectedVersions: [],
    downloading: false,
    downloadProgress: null,
    installedVersions: [],
    currentInstallDir: "",
  }),
  actions: {
    async fetchManifest() {
      const data = await invoke("fetch_version_manifest");
      this.manifest = data;
      if (data?.versions) {
        this.versions = data.versions;
      }
    },
    async downloadVersion(versionId, installDir) {
      this.downloading = true;
      try {
        await invoke("download_version", { versionId, installDir });
      } finally {
        this.downloading = false;
        this.downloadProgress = null;
      }
    },
    async cancelDownload() {
      await invoke("cancel_download");
      this.downloading = false;
    },
    async deleteVersion(versionId, installDir) {
      await invoke("delete_version", { versionId, installDir });
      await this.loadInstalled(installDir);
    },
    async loadInstalled(installDir) {
      this.currentInstallDir = installDir;
      this.installedVersions = await invoke("get_installed_versions", { installDir });
    },
  },
});
