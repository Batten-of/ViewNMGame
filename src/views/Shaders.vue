<script setup>
import ContentBrowser from "../components/ContentBrowser.vue";
import { SunIcon } from "@heroicons/vue/24/outline";
</script>

<template>
  <ContentBrowser
    project-type="shader"
    sub-dir="shaderpacks"
    loader="iris"
    :default-loader-slugs="['iris']"
    :online-tab-icon="SunIcon"
    :installed-tab-icon="SunIcon"
    :empty-icon="SunIcon"
    search-placeholder="搜索光影..."
    empty-title="还没有安装光影"
    empty-desc="切换到「在线浏览」标签，搜索并安装你喜爱的光影"
    browse-label="浏览光影"
    disabled-label="已禁用"
  />
</template>
