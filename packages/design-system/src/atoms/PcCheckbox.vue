<script setup lang="ts">
defineProps<{
  modelValue: boolean;
  label?: string;
}>();

const emit = defineEmits<{
  (e: "update:modelValue", value: boolean): void;
}>();
</script>

<template>
  <label class="inline-flex items-center gap-2 cursor-pointer select-none text-sm text-pc-text">
    <input
      type="checkbox"
      :checked="modelValue"
      @change="emit('update:modelValue', ($event.target as HTMLInputElement).checked)"
      class="w-4 h-4 rounded border border-pc-border accent-pc-accent-strong cursor-pointer"
    />
    <span v-if="label">{{ label }}</span>
  </label>
</template>
