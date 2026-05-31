<script setup>
import ContentBrowser from "../components/ContentBrowser.vue";
import { PhotoIcon } from "@heroicons/vue/24/outline";
</script>

<template>
  <ContentBrowser
    project-type="resourcepack"
    sub-dir="resourcepacks"
    :loader="null"
    :default-loader-slugs="null"
    :online-tab-icon="PhotoIcon"
    :installed-tab-icon="PhotoIcon"
    :empty-icon="PhotoIcon"
    search-placeholder="搜索资源包..."
    empty-title="还没有安装资源包"
    empty-desc="切换到「在线浏览」标签，搜索并安装你喜爱的资源包"
    browse-label="浏览资源包"
    disabled-label="已禁用"
  />
</template>
