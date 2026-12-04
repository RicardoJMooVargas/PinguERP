<script setup lang="ts">
withDefaults(
  defineProps<{
    icon?: string;
    tone?: "blue" | "neutral" | "green" | "amber";
  }>(),
  {
    icon: "💡",
    tone: "blue",
  },
);
</script>

<template>
  <div
    class="rounded-[8px] px-4 py-3.5 flex items-start gap-3 border"
    :class="[
      tone === 'blue' && 'bg-pc-accent-soft/75 border-pc-active',
      tone === 'neutral' && 'bg-pc-sidebar border-pc-border',
      tone === 'green' && 'bg-pc-success-bg/60 border-pc-success-bg',
      tone === 'amber' && 'bg-pc-warn-bg/60 border-pc-warn-bg',
    ]"
  >
    <span class="text-lg leading-none mt-0.5 shrink-0 select-none">{{ icon }}</span>
    <div class="flex-1 min-w-0">
      <slot />
    </div>
  </div>
</template>
