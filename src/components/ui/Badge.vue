<script setup>
defineProps({
  label: { type: String, default: "" },
  variant: { type: String, default: "default" }, // default | accent | danger
  size: { type: String, default: "sm" },          // sm | xs
});

const vBg = {
  default: "bg-surface",
  accent: "bg-accent-600/20",
  danger: "bg-err/20",
};
const vText = {
  default: "text-faded",
  accent: "text-accent-400",
  danger: "text-err",
};
</script>

<template>
  <span
    class="inline-block rounded px-1.5 py-0.5 text-[10px] font-medium"
    :class="[vBg[variant] || vBg.default, vText[variant] || vText.default]"
  >{{ label }}<slot /></span>
</template>
