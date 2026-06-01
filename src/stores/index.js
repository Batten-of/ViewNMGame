import { defineStore } from "pinia";
import { invoke } from "@tauri-apps/api/core";

export const useAppStore = defineStore("app", {
  state: () => ({
    gameRunning: false,
    selectedVersion: "",
    versionList: [],
    jdkCache: { data: null, time: 0 },
    downloadQueue: [],
    toasts: [],
    toastId: 0,
    networkOk: true,
    networkMessage: "",
    networkLatency: 0,
    networkTimer: null,
  }),
  actions: {
    setGameRunning(val) { this.gameRunning = val; },
    setSelectedVersion(ver) { this.selectedVersion = ver; },
    setVersionList(list) { this.versionList = list; },

    async checkNetwork() {
      try {
        const status = await invoke("check_network");
        const wasOk = this.networkOk;
        this.networkOk = status.ok;
        this.networkMessage = status.message;
        this.networkLatency = status.latency_ms;
        // 从正常变异常时提示
        if (wasOk && !status.ok) {
          this.toast(status.message, "error", 6000);
        }
      } catch (_) {
        this.networkOk = false;
        this.networkMessage = "网络检测失败";
      }
    },

    startNetworkMonitor() {
      if (this.networkTimer) return;
      this.checkNetwork();
      this.networkTimer = setInterval(() => this.checkNetwork(), 30000);
    },

    stopNetworkMonitor() {
      if (this.networkTimer) {
        clearInterval(this.networkTimer);
        this.networkTimer = null;
      }
    },

    addToQueue(versionId) {
      if (this.downloadQueue.find((q) => q.versionId === versionId)) return;
      this.downloadQueue.push({ versionId, status: "pending", progress: null });
    },
    removeFromQueue(versionId) {
      this.downloadQueue = this.downloadQueue.filter((q) => q.versionId !== versionId);
    },
    updateQueueProgress(versionId, progress) {
      const item = this.downloadQueue.find((q) => q.versionId === versionId);
      if (item) item.progress = progress;
    },
    setQueueStatus(versionId, status) {
      const item = this.downloadQueue.find((q) => q.versionId === versionId);
      if (item) { item.status = status; item.progress = null; }
    },
    clearCompleted() {
      this.downloadQueue = this.downloadQueue.filter((q) => q.status !== "completed");
    },

    // Toast 通知
    toast(message, type = "info", duration = 4000) {
      const id = ++this.toastId;
      this.toasts.push({ id, message, type, duration });
      setTimeout(() => { this.toasts = this.toasts.filter((t) => t.id !== id); }, duration);
    },
    toastSuccess(msg) { this.toast(msg, "success"); invoke("log_event", { level:"INFO", module:"UI", message: `✅ ${msg}` }).catch(()=>{}); },
    toastError(msg) { this.toast(msg, "error", 6000); invoke("log_event", { level:"ERROR", module:"UI", message: msg }).catch(()=>{}); },
    toastInfo(msg) { this.toast(msg, "info"); invoke("log_event", { level:"INFO", module:"UI", message: msg }).catch(()=>{}); },
  },
});
