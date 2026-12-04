<script setup lang="ts">
withDefaults(
  defineProps<{
    title?: string;
    size?: "sm" | "md";
  }>(),
  {
    title: "",
    size: "md",
  },
);
</script>

<template>
  <button
    type="button"
    :title="title"
    class="inline-flex items-center justify-center rounded-[6px] text-pc-muted hover:text-pc-text hover:bg-pc-hover transition-colors cursor-pointer select-none"
    :class="size === 'sm' ? 'w-6 h-6 text-xs' : 'w-7 h-7 text-sm'"
  >
    <slot />
  </button>
</template>
