import { defineStore } from "pinia";

export const useHomeStore = defineStore("home", {
  state: () => ({
    hotRecommendations: [
      {
        id: 1,
        title: "Sodium",
        author: "CaffeineMC",
        summary: "现代化的 Minecraft 光影与性能优化模组，大幅提升帧率表现。",
      },
      {
        id: 2,
        title: "OptiFine",
        author: "sp614x",
        summary: "最经典的游戏优化模组，支持光影、高清纹理和性能优化。",
      },
      {
        id: 3,
        title: "Create",
        author: "Create Team",
        summary: "为 Minecraft 添加机械动力系统，实现自动化生产与建造。",
      },
      {
        id: 4,
        title: "JEI",
        author: "mezz",
        summary: "物品管理器，轻松查看所有物品的合成配方与用途。",
      },
      {
        id: 5,
        title: "Curios API",
        author: "TheIllusiveC4",
        summary: "扩展饰品栏位，支持同时佩戴多种饰品。",
      },
      {
        id: 6,
        title: "Alex's Mobs",
        author: "AlexMods",
        summary: "为 Minecraft 添加超过 90 种全新的生物，丰富游戏生态。",
      },
    ],
  }),
});
