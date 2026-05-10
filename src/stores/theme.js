import { defineStore } from "pinia";
import { invoke } from "@tauri-apps/api/core";

const THEMES = {
  blue:  { name: "天蓝", class: "theme-blue",   primary: "#3b82f6" },
  green: { name: "翠绿", class: "theme-green",  primary: "#22c55e" },
  purple:{ name: "黛紫", class: "theme-purple", primary: "#a855f7" },
  rose:  { name: "玫红", class: "theme-rose",   primary: "#f43f5e" },
  amber: { name: "琥珀", class: "theme-amber",  primary: "#f59e0b" },
  cyan:  { name: "青蓝", class: "theme-cyan",   primary: "#06b6d4" },
};

// 从 hex 生成 9 阶色板
function hexToRgb(hex) {
  const v = parseInt(hex.replace("#", ""), 16);
  return { r: (v >> 16) & 255, g: (v >> 8) & 255, b: v & 255 };
}
function rgbStr(r, g, b) { return `${r} ${g} ${b}`; }
function generateScale(hex) {
  const { r, g, b } = hexToRgb(hex);
  // 从浅到深 9 个梯度
  const steps = [95, 88, 78, 65, 50, 35, 22, 12, 5];
  return steps.map((t) => {
    const f = t / 100;
    const nr = Math.round(r * f + 255 * (1 - f));
    const ng = Math.round(g * f + 255 * (1 - f));
    const nb = Math.round(b * f + 255 * (1 - f));
    return rgbStr(nr, ng, nb);
  });
}

export const useThemeStore = defineStore("theme", {
  state: () => ({
    accent: "blue",
    customColor: "",
    sidebarCollapsed: false,
  }),
  getters: {
    currentTheme: (s) => THEMES[s.accent] || { name: "自定义", primary: s.customColor || "#3b82f6" },
    themeList: () => Object.entries(THEMES).map(([k, v]) => ({ key: k, ...v })),
  },
  actions: {
    async setAccent(key, customHex) {
      if (key === "custom" && customHex) {
        this.accent = "custom";
        this.customColor = customHex;
        this._applyCustom(customHex);
      } else if (THEMES[key]) {
        this.accent = key;
        this.customColor = "";
        document.documentElement.className = THEMES[key].class;
      } else {
        return;
      }
      await this._persist();
    },
    _applyCustom(hex) {
      const scale = generateScale(hex);
      const root = document.documentElement;
      root.className = "";
      const names = ["50", "100", "200", "300", "400", "500", "600", "700", "800", "900"];
      names.forEach((n, i) => {
        root.style.setProperty(`--accent-${n}`, `rgb(${scale[i] || scale[scale.length - 1]})`);
      });
      root.style.setProperty("--accent-400", `rgb(${scale[3]})`);
      root.style.setProperty("--accent-500", `rgb(${scale[4]})`);
      root.style.setProperty("--accent-600", `rgb(${scale[5]})`);
    },
    async _persist() {
      try {
        const appDir = await invoke("get_default_install_dir");
        const cfg = await invoke("get_config", { appDir });
        cfg.theme_accent = this.accent;
        cfg.theme_custom_color = this.customColor;
        await invoke("save_config", { appDir, config: cfg });
      } catch (_) {}
    },
    applySaved(config) {
      const key = config?.theme_accent || "blue";
      if (key === "custom" && config?.theme_custom_color) {
        this.accent = "custom";
        this.customColor = config.theme_custom_color;
        this._applyCustom(config.theme_custom_color);
      } else if (THEMES[key]) {
        this.accent = key;
        this.customColor = "";
        document.documentElement.className = THEMES[key].class;
      }
    },
    toggleSidebar() {
      this.sidebarCollapsed = !this.sidebarCollapsed;
    },
  },
});
