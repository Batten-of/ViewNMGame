<script setup>
import { computed } from "vue";

const props = defineProps({
  icon: { type: Object, default: null },
  title: { type: String, default: "暂无数据" },
  description: { type: String, default: "" },
  actionLabel: { type: String, default: "" },
  actionIcon: { type: Object, default: null },
});

const emit = defineEmits(["action"]);
</script>

<template>
  <div class="rounded-xl bg-surface p-8 text-center space-y-4">
    <component
      v-if="icon"
      :is="icon"
      class="h-10 w-10 mx-auto text-faded/30"
    />
    <div>
      <p class="text-sm text-faded">{{ title }}</p>
      <p v-if="description" class="text-xs mt-1 text-faded/70">{{ description }}</p>
    </div>
    <button
      v-if="actionLabel"
      class="inline-flex items-center gap-1.5 rounded-lg bg-accent-600 px-5 py-2.5 text-sm font-medium text-heading transition-all active:scale-95"
      @click="emit('action')"
    >
      <component v-if="actionIcon" :is="actionIcon" class="h-4 w-4" />
      {{ actionLabel }}
    </button>
    <slot />
  </div>
</template>
