<script setup>
defineProps({
  hover: { type: Boolean, default: true },
  clickable: { type: Boolean, default: false },
  padding: { type: String, default: "md" }, // sm | md | lg | none
});

const pads = { sm: "p-3", md: "p-4", lg: "p-6", none: "" };
</script>

<template>
  <div
    :class="[
      'rounded-xl border border-edge transition-all',
      pads[padding] || pads.md,
      hover ? 'hover:opacity-95' : '',
      clickable ? 'cursor-pointer' : '',
    ]"
    style="background: var(--bg-secondary)"
  >
    <slot />
  </div>
</template>
