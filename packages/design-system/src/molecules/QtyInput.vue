<script setup lang="ts">
import { ref, watch } from "vue";
import { formatQty, parseScaled, type UnitDto } from "@pingu/core-contracts";

const props = withDefaults(
  defineProps<{
    modelValue: number;
    unitId?: string;
    units?: UnitDto[];
    size?: "sm" | "md";
  }>(),
  {
    size: "md",
  },
);

const emit = defineEmits<{
  (e: "update:modelValue", value: number): void;
  (e: "update:unitId", value: string): void;
}>();

const focused = ref(false);
const text = ref(formatQty(props.modelValue));

watch(
  () => props.modelValue,
  (val) => {
    if (!focused.value) {
      text.value = formatQty(val);
    }
  },
);

function onFocus() {
  focused.value = true;
  text.value = formatQty(props.modelValue);
}

function commit() {
  focused.value = false;
  const parsed = parseScaled(text.value);
  text.value = formatQty(parsed);
  if (parsed !== props.modelValue) {
    emit("update:modelValue", parsed);
  }
}
</script>

<template>
  <div class="inline-flex items-center gap-1 w-full">
    <input
      type="text"
      :value="text"
      @focus="onFocus"
      @input="text = ($event.target as HTMLInputElement).value"
      @blur="commit"
      @keydown.enter="($event.target as HTMLInputElement).blur()"
      class="w-full min-w-[54px] bg-transparent rounded-[6px] outline-none text-right tabular-nums hover:bg-pc-hover/70 focus:bg-pc-bg focus:ring-1 focus:ring-pc-accent transition-colors"
      :class="size === 'sm' ? 'px-1.5 py-1 text-xs' : 'px-2 py-1 text-sm'"
    />
    <select
      v-if="units && units.length > 0"
      :value="unitId"
      @change="emit('update:unitId', ($event.target as HTMLSelectElement).value)"
      class="bg-pc-sidebar border border-pc-border rounded-[5px] text-xs px-1.5 py-1 text-pc-text outline-none cursor-pointer"
    >
      <option v-for="u in units" :key="u.id" :value="u.id">
        {{ u.code }}
      </option>
    </select>
  </div>
</template>
