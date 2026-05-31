<script setup>
import { computed } from "vue";

const props = defineProps({
  page: { type: Number, default: 1 },
  total: { type: Number, default: 1 },
  sibling: { type: Number, default: 2 },
});

const emit = defineEmits(["change"]);

const pages = computed(() => {
  const total = Math.max(1, props.total);
  const cur = props.page;
  const sib = props.sibling;
  const result = [];
  let start = Math.max(1, cur - sib);
  let end = Math.min(total, cur + sib);
  if (end - start < sib * 2) {
    if (start === 1) end = Math.min(total, start + sib * 2);
    else start = Math.max(1, end - sib * 2);
  }
  for (let i = start; i <= end; i++) result.push(i);
  return result;
});

function go(p) {
  if (p >= 1 && p <= props.total) emit("change", p);
}
</script>

<template>
  <div v-if="total > 1" class="flex items-center justify-center gap-1">
    <button class="h-7 w-7 rounded-lg text-xs text-faded disabled:opacity-30 transition-all active:scale-90"
      :disabled="page <= 1" @click="go(1)">⟪</button>
    <button class="h-7 w-7 rounded-lg text-xs text-faded disabled:opacity-30 transition-all active:scale-90"
      :disabled="page <= 1" @click="go(page - 1)">⟨</button>
    <button v-for="p in pages" :key="p"
      class="h-7 w-7 rounded-lg text-xs font-medium transition-all active:scale-90"
      :class="p === page ? 'bg-accent-600 text-heading' : 'text-faded hover:text-heading'"
      @click="go(p)">{{ p }}</button>
    <button class="h-7 w-7 rounded-lg text-xs text-faded disabled:opacity-30 transition-all active:scale-90"
      :disabled="page >= total" @click="go(page + 1)">⟩</button>
    <button class="h-7 w-7 rounded-lg text-xs text-faded disabled:opacity-30 transition-all active:scale-90"
      :disabled="page >= total" @click="go(total)">⟫</button>
  </div>
</template>
