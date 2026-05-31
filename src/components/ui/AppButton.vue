<script setup>
defineProps({
  variant: { type: String, default: "primary" }, // primary | secondary | danger | ghost
  size: { type: String, default: "md" },
  disabled: { type: Boolean, default: false },
  loading: { type: Boolean, default: false },
  block: { type: Boolean, default: false },
});

const emit = defineEmits(["click"]);

const base = "inline-flex items-center justify-center gap-1.5 rounded-lg font-medium transition-all active:scale-95 disabled:opacity-50 disabled:cursor-not-allowed";

const sizes = {
  xs: "px-2.5 py-1 text-xs",
  sm: "px-3 py-1.5 text-xs",
  md: "px-4 py-2 text-sm",
  lg: "px-6 py-3 text-base",
};

const variants = {
  primary: "bg-accent-600 text-heading hover:bg-accent-700",
  secondary: "bg-elevated text-faded hover:text-heading",
  danger: "bg-err/20 text-err hover:bg-err/30",
  ghost: "text-faded hover:text-heading hover:bg-surface",
};
</script>

<template>
  <button
    :class="[base, sizes[size] || sizes.md, variants[variant] || variants.primary, block ? 'w-full' : '']"
    :disabled="disabled || loading"
    @click="emit('click')"
  >
    <slot v-if="!loading" />
    <template v-else>...</template>
  </button>
</template>
