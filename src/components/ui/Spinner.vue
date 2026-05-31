<script setup>
defineProps({
  size: { type: String, default: "md" },
});
const sizeMap = { sm: "h-4 w-4", md: "h-6 w-6", lg: "h-10 w-10" };
const borderMap = { sm: "border-2", md: "border-3", lg: "border-4" };
</script>

<template>
  <div
    class="animate-spin rounded-full"
    :class="[sizeMap[size] || sizeMap.md, borderMap[size] || borderMap.md]"
    style="border-color: var(--bg-tertiary); border-top-color: var(--accent-500)"
  ></div>
</template>
