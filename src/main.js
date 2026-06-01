import { createApp } from "vue";
import { createPinia } from "pinia";
import { invoke } from "@tauri-apps/api/core";
import router from "./router/index";
import App from "./App.vue";
import "./style.css";

const app = createApp(App);
app.use(createPinia());
app.use(router);

// 全局错误处理 → 记录到日志
app.config.errorHandler = (err, _instance, info) => {
  invoke("log_event", { level: "ERROR", module: "UI", message: `Vue错误: ${err} | 位置: ${info}` }).catch(() => {});
  console.error(err, info);
};

// 未捕获 Promise 错误
window.addEventListener("unhandledrejection", (event) => {
  invoke("log_event", { level: "ERROR", module: "UI", message: `未处理Promise错误: ${event.reason}` }).catch(() => {});
});

app.mount("#app");
