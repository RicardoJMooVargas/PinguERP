<script setup lang="ts">
import { ref, watch } from "vue";
import { bpsToInputString, parseBps } from "@pingu/core-contracts";

const props = withDefaults(
  defineProps<{
    modelValue: number;
    size?: "sm" | "md";
  }>(),
  {
    size: "md",
  },
);

const emit = defineEmits<{
  (e: "update:modelValue", value: number): void;
}>();

const focused = ref(false);
const text = ref(bpsToInputString(props.modelValue));

watch(
  () => props.modelValue,
  (val) => {
    if (!focused.value) {
      text.value = bpsToInputString(val);
    }
  },
);

function onFocus() {
  focused.value = true;
  text.value = bpsToInputString(props.modelValue);
}

function commit() {
  focused.value = false;
  const parsed = parseBps(text.value);
  text.value = bpsToInputString(parsed);
  if (parsed !== props.modelValue) {
    emit("update:modelValue", parsed);
  }
}
</script>

<template>
  <div class="inline-flex items-center w-full">
    <input
      type="text"
      :value="text"
      @focus="onFocus"
      @input="text = ($event.target as HTMLInputElement).value"
      @blur="commit"
      @keydown.enter="($event.target as HTMLInputElement).blur()"
      class="w-full bg-transparent rounded-[6px] outline-none text-right tabular-nums hover:bg-pc-hover/70 focus:bg-pc-bg focus:ring-1 focus:ring-pc-accent transition-colors"
      :class="size === 'sm' ? 'px-1.5 py-1 text-xs' : 'px-2 py-1 text-sm'"
    />
    <span class="text-xs text-pc-faint ml-0.5 select-none">%</span>
  </div>
</template>
