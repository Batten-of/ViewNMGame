import { createRouter, createWebHistory } from "vue-router";
import DefaultLayout from "../layouts/DefaultLayout.vue";

const routes = [
  {
    path: "/",
    component: DefaultLayout,
    children: [
      { path: "", name: "Home", component: () => import("../views/Home.vue") },
      { path: "games", name: "Games", component: () => import("../views/Games.vue") },
      { path: "mods", name: "Mods", component: () => import("../views/Mods.vue") },
      { path: "downloads", name: "Downloads", component: () => import("../views/Downloads.vue") },
      { path: "packs", name: "Packs", component: () => import("../views/Packs.vue") },
      { path: "skins", name: "Skins", component: () => import("../views/Skins.vue") },
      { path: "shaders", name: "Shaders", component: () => import("../views/Shaders.vue") },
      { path: "resourcepacks", name: "Resourcepacks", component: () => import("../views/Resourcepacks.vue") },
      { path: "logs", name: "Logs", component: () => import("../views/Logs.vue") },
      { path: "vlink", name: "VLink", component: () => import("../views/VLink.vue") },
      { path: "settings", name: "Settings", component: () => import("../views/Settings.vue") },
      { path: ":pathMatch(.*)*", redirect: "/" }, // 404 → 首页
    ],
  },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

export default router;
