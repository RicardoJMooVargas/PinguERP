<script setup lang="ts">
withDefaults(
  defineProps<{
    tone?: "blue" | "green" | "amber" | "red" | "neutral";
  }>(),
  {
    tone: "neutral",
  },
);
</script>

<template>
  <span
    class="inline-flex items-center gap-1 px-2 py-0.5 rounded-[5px] text-xs font-medium leading-tight whitespace-nowrap"
    :class="[
      tone === 'blue' && 'bg-pc-accent-soft text-pc-accent-strong',
      tone === 'green' && 'bg-pc-success-bg text-pc-success',
      tone === 'amber' && 'bg-pc-warn-bg text-pc-warn',
      tone === 'red' && 'bg-pc-danger-bg text-pc-danger',
      tone === 'neutral' && 'bg-pc-sidebar text-pc-muted',
    ]"
  >
    <slot />
  </span>
</template>
