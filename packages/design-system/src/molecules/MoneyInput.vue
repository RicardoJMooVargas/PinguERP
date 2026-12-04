<script setup lang="ts">
import { ref, watch } from "vue";
import { parseScaled, scaledToInputString } from "@pingu/core-contracts";

const props = withDefaults(
  defineProps<{
    modelValue: number;
    placeholder?: string;
    align?: "left" | "right";
    size?: "sm" | "md";
  }>(),
  {
    placeholder: "0.00",
    align: "right",
    size: "md",
  },
);

const emit = defineEmits<{
  (e: "update:modelValue", value: number): void;
}>();

const focused = ref(false);
const text = ref(scaledToInputString(props.modelValue));

watch(
  () => props.modelValue,
  (val) => {
    if (!focused.value) {
      text.value = scaledToInputString(val);
    }
  },
);

function onFocus() {
  focused.value = true;
  text.value = scaledToInputString(props.modelValue);
}

function commit() {
  focused.value = false;
  const parsed = parseScaled(text.value);
  text.value = scaledToInputString(parsed);
  if (parsed !== props.modelValue) {
    emit("update:modelValue", parsed);
  }
}
</script>

<template>
  <div class="inline-flex items-center w-full">
    <span class="text-xs text-pc-faint mr-0.5 select-none">$</span>
    <input
      type="text"
      :value="text"
      :placeholder="placeholder"
      @focus="onFocus"
      @input="text = ($event.target as HTMLInputElement).value"
      @blur="commit"
      @keydown.enter="($event.target as HTMLInputElement).blur()"
      class="w-full bg-transparent rounded-[6px] outline-none tabular-nums hover:bg-pc-hover/70 focus:bg-pc-bg focus:ring-1 focus:ring-pc-accent transition-colors"
      :class="[
        align === 'right' ? 'text-right' : 'text-left',
        size === 'sm' ? 'px-1.5 py-1 text-xs' : 'px-2 py-1 text-sm',
      ]"
    />
  </div>
</template>
