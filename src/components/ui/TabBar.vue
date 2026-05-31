<script setup>
defineProps({
  tabs: { type: Array, required: true }, // [{label, value, badge?}]
  modelValue: { type: String, required: true },
});

const emit = defineEmits(["update:modelValue", "change"]);
</script>

<template>
  <div class="flex gap-1 rounded-lg bg-surface p-1">
    <button
      v-for="tab in tabs" :key="tab.value"
      class="flex-1 rounded-md px-4 py-2 text-sm font-medium transition-all"
      :class="modelValue === tab.value ? 'bg-accent-600 text-heading' : 'text-faded hover:text-heading'"
      @click="emit('update:modelValue', tab.value); emit('change', tab.value)"
    >
      {{ tab.label }}
      <span v-if="tab.badge !== undefined" class="ml-1 text-xs opacity-75">({{ tab.badge }})</span>
    </button>
  </div>
</template>
