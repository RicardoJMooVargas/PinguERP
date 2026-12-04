<script setup lang="ts">
withDefaults(
  defineProps<{
    modelValue: string;
    placeholder?: string;
    type?: string;
    align?: "left" | "right";
    size?: "sm" | "md" | "h1";
    readonly?: boolean;
  }>(),
  {
    placeholder: "",
    type: "text",
    align: "left",
    size: "md",
    readonly: false,
  },
);

const emit = defineEmits<{
  (e: "update:modelValue", value: string): void;
  (e: "blur"): void;
}>();

function onInput(ev: Event) {
  emit("update:modelValue", (ev.target as HTMLInputElement).value);
}
</script>

<template>
  <input
    :type="type"
    :value="modelValue"
    :placeholder="placeholder"
    :readonly="readonly"
    @input="onInput"
    @blur="emit('blur')"
    class="w-full bg-transparent rounded-[6px] outline-none transition-colors placeholder:text-pc-faint hover:bg-pc-hover/70 focus:bg-pc-bg focus:ring-1 focus:ring-pc-accent"
    :class="[
      align === 'right' ? 'text-right tabular-nums' : 'text-left',
      size === 'sm' && 'px-1.5 py-1 text-xs',
      size === 'md' && 'px-2 py-1 text-sm',
      size === 'h1' && 'px-1 py-0.5 text-3xl font-bold tracking-tight text-pc-text',
      readonly && 'cursor-default hover:bg-transparent focus:ring-0',
    ]"
  />
</template>
