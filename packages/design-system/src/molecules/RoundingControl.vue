<script setup lang="ts">
import type { RoundingMode, RoundingTarget } from "@pingu/core-contracts";
import MoneyInput from "./MoneyInput.vue";

withDefaults(
  defineProps<{
    mode: RoundingMode;
    stepScaled: number;
    target: RoundingTarget;
    showUnitTargets?: boolean;
  }>(),
  {
    showUnitTargets: false,
  },
);

const emit = defineEmits<{
  (e: "update:mode", value: RoundingMode): void;
  (e: "update:stepScaled", value: number): void;
  (e: "update:target", value: RoundingTarget): void;
}>();

const PRESET_STEPS = [
  { label: "$0.50", val: 5000 },
  { label: "$1", val: 10000 },
  { label: "$5", val: 50000 },
  { label: "$10", val: 100000 },
];
</script>

<template>
  <div class="flex flex-wrap items-center gap-2 text-xs">
    <select
      :value="mode"
      @change="emit('update:mode', ($event.target as HTMLSelectElement).value as RoundingMode)"
      class="bg-pc-bg border border-pc-border rounded-[6px] px-2 py-1 text-xs text-pc-text outline-none cursor-pointer"
    >
      <option value="none">Sin redondeo (exacto)</option>
      <option value="nearest">Al más cercano</option>
      <option value="ceil">Hacia arriba (proteger margen)</option>
      <option value="floor">Hacia abajo</option>
    </select>

    <template v-if="mode !== 'none'">
      <div class="flex items-center gap-1">
        <button
          v-for="p in PRESET_STEPS"
          :key="p.val"
          type="button"
          @click="emit('update:stepScaled', p.val)"
          class="px-1.5 py-0.5 rounded-[5px] border text-[11px] cursor-pointer transition-colors"
          :class="
            stepScaled === p.val
              ? 'bg-pc-accent-soft border-pc-accent text-pc-accent-strong font-medium'
              : 'bg-pc-bg border-pc-border text-pc-muted hover:bg-pc-hover'
          "
        >
          {{ p.label }}
        </button>
        <div class="w-16 bg-pc-bg border border-pc-border rounded-[6px] px-1">
          <MoneyInput
            :model-value="stepScaled"
            size="sm"
            @update:model-value="emit('update:stepScaled', $event)"
          />
        </div>
      </div>

      <select
        :value="target"
        @change="emit('update:target', ($event.target as HTMLSelectElement).value as RoundingTarget)"
        class="bg-pc-bg border border-pc-border rounded-[6px] px-2 py-1 text-xs text-pc-text outline-none cursor-pointer"
      >
        <option value="with_tax">Sobre Total c/IVA</option>
        <option value="without_tax">Sobre Subtotal s/IVA</option>
        <option v-if="showUnitTargets" value="unit_with_tax">Sobre Unitario c/IVA</option>
        <option v-if="showUnitTargets" value="unit_without_tax">Sobre Unitario s/IVA</option>
      </select>
    </template>
  </div>
</template>
