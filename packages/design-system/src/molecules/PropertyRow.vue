<script setup lang="ts">
defineProps<{
  icon?: string;
  label: string;
}>();
</script>

<template>
  <div class="grid grid-cols-1 sm:grid-cols-[170px_1fr] items-stretch sm:items-center min-h-[34px] py-1.5 sm:py-0.5 gap-1 sm:gap-2">
    <div class="flex items-center gap-2 text-xs text-pc-muted select-none truncate">
      <span v-if="icon" class="w-4 text-center text-pc-faint shrink-0">{{ icon }}</span>
      <span class="truncate">{{ label }}</span>
    </div>
    <div class="min-w-0 flex items-center">
      <slot />
    </div>
  </div>
</template>
