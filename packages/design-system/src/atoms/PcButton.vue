<script setup lang="ts">
withDefaults(
  defineProps<{
    variant?: "ink" | "soft" | "ghost" | "danger";
    size?: "sm" | "md";
    type?: "button" | "submit";
    disabled?: boolean;
  }>(),
  {
    variant: "soft",
    size: "md",
    type: "button",
    disabled: false,
  },
);
</script>

<template>
  <button
    :type="type"
    :disabled="disabled"
    class="inline-flex items-center justify-center gap-1.5 rounded-[6px] font-medium transition-colors cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed select-none"
    :class="[
      size === 'sm' ? 'px-2.5 py-1 text-xs' : 'px-3 py-1.5 text-sm',
      variant === 'ink' && 'bg-pc-ink text-pc-ink-fg hover:bg-pc-ink-hover',
      variant === 'soft' && 'bg-pc-accent-soft text-pc-accent-strong hover:bg-pc-active',
      variant === 'ghost' && 'bg-transparent text-pc-text hover:bg-pc-hover',
      variant === 'danger' && 'bg-pc-danger-bg text-pc-danger hover:opacity-90',
    ]"
  >
    <slot />
  </button>
</template>
