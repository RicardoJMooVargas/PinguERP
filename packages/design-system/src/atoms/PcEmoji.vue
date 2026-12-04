<script setup lang="ts">
withDefaults(
  defineProps<{
    emoji?: string | null;
    size?: "sm" | "md" | "lg" | "xl";
  }>(),
  {
    emoji: "📄",
    size: "md",
  },
);
</script>

<template>
  <span
    class="inline-flex items-center justify-center leading-none select-none shrink-0"
    :class="[
      size === 'sm' && 'text-sm w-4 h-4',
      size === 'md' && 'text-base w-5 h-5',
      size === 'lg' && 'text-3xl w-10 h-10',
      size === 'xl' && 'text-[56px] w-16 h-16',
    ]"
  >
    {{ emoji || "📄" }}
  </span>
</template>
