<script setup lang="ts">
import { computed, ref } from "vue";
import PcBadge from "../atoms/PcBadge.vue";

export interface PillOption {
  value: string;
  label: string;
  tone?: "blue" | "green" | "amber" | "red" | "neutral";
}

const props = defineProps<{
  modelValue: string;
  options: PillOption[];
  disabled?: boolean;
}>();

const emit = defineEmits<{
  (e: "update:modelValue", value: string): void;
}>();

const open = ref(false);
const current = computed(
  () => props.options.find((o) => o.value === props.modelValue) ?? props.options[0],
);

function select(val: string) {
  emit("update:modelValue", val);
  open.value = false;
}
</script>

<template>
  <div class="relative inline-block">
    <button
      type="button"
      :disabled="disabled"
      @click="open = !open"
      class="inline-flex items-center rounded-[6px] hover:bg-pc-hover p-0.5 transition-colors cursor-pointer disabled:cursor-default"
    >
      <PcBadge :tone="current?.tone ?? 'neutral'">
        {{ current?.label ?? modelValue }}
      </PcBadge>
    </button>

    <div v-if="open" class="fixed inset-0 z-30" @click="open = false" />
    <div
      v-if="open"
      class="absolute left-0 top-full mt-1 z-40 min-w-[170px] p-1 bg-pc-bg border border-pc-border rounded-[8px] shadow-md flex flex-col gap-0.5"
    >
      <button
        v-for="opt in options"
        :key="opt.value"
        type="button"
        @click="select(opt.value)"
        class="flex items-center px-2 py-1 rounded-[5px] hover:bg-pc-hover text-left cursor-pointer"
        :class="opt.value === modelValue ? 'bg-pc-accent-soft' : ''"
      >
        <PcBadge :tone="opt.tone ?? 'neutral'">{{ opt.label }}</PcBadge>
      </button>
    </div>
  </div>
</template>
