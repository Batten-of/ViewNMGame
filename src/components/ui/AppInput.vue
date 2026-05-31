<script setup>
const props = defineProps({
  modelValue: { type: String, default: "" },
  placeholder: { type: String, default: "" },
  type: { type: String, default: "text" },
  icon: { type: Object, default: null },
  clearable: { type: Boolean, default: false },
  size: { type: String, default: "md" },
});

const emit = defineEmits(["update:modelValue", "search", "clear"]);

function onKeyup(e) {
  if (e.key === "Enter") emit("search");
}

function onClear() {
  emit("update:modelValue", "");
  emit("clear");
}

const sizes = {
  sm: "py-1.5 text-xs",
  md: "py-2 text-sm",
  lg: "py-2.5 text-base",
};
</script>

<template>
  <div class="relative flex-1">
    <component
      v-if="icon"
      :is="icon"
      class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-faded"
    />
    <input
      :type="type"
      :value="modelValue"
      :placeholder="placeholder"
      :class="[
        'w-full rounded-lg outline-none transition-all',
        'bg-elevated text-heading placeholder:text-faded',
        sizes[size] || sizes.md,
        icon ? 'pl-10 pr-4' : 'px-4',
        'focus:ring-2 focus:ring-accent-500',
      ]"
      @input="emit('update:modelValue', ($event.target).value)"
      @keyup="onKeyup"
    />
    <button
      v-if="clearable && modelValue"
      class="absolute right-3 top-1/2 -translate-y-1/2 text-faded hover:text-heading text-lg leading-none"
      @click="onClear"
    >&times;</button>
  </div>
</template>
