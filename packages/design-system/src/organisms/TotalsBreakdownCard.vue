<script setup lang="ts">
import {
  formatPercent,
  formatQty,
  type RoundingMode,
  type RoundingTarget,
} from "@pingu/core-contracts";
import MoneyText from "../atoms/MoneyText.vue";
import RoundingControl from "../molecules/RoundingControl.vue";
import Callout from "./Callout.vue";

withDefaults(
  defineProps<{
    subtotalWithoutTaxScaled: number;
    taxTotalScaled: number;
    taxRateBps: number;
    totalWithTaxScaled: number;
    roundingAdjustmentScaled: number;
    unitPriceWithoutTaxScaled?: number;
    unitPriceWithTaxScaled?: number;
    batchQtyScaled?: number;
    batchUnitLabel?: string;
    roundingMode: RoundingMode;
    roundingStepScaled: number;
    roundingTarget: RoundingTarget;
    showUnitTargets?: boolean;
    showRoundingControls?: boolean;
  }>(),
  {
    batchQtyScaled: 10000,
    batchUnitLabel: "pieza",
    showUnitTargets: false,
    showRoundingControls: true,
  },
);

const emit = defineEmits<{
  (e: "update:roundingMode", value: RoundingMode): void;
  (e: "update:roundingStepScaled", value: number): void;
  (e: "update:roundingTarget", value: RoundingTarget): void;
}>();
</script>

<template>
  <Callout icon="🧾" tone="blue">
    <div class="flex flex-col gap-3">
      <div class="flex flex-wrap items-center justify-between gap-1.5">
        <h3 class="text-sm font-semibold text-pc-text">Desglose para el cliente</h3>
        <span
          v-if="roundingAdjustmentScaled !== 0"
          class="text-xs text-pc-accent-strong font-medium"
        >
          Ajuste por redondeo:
          <MoneyText :scaled="roundingAdjustmentScaled" />
        </span>
      </div>

      <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
        <div class="bg-pc-bg/85 rounded-[6px] px-3 py-2 border border-pc-border/70">
          <div class="text-[11px] text-pc-muted">Subtotal sin IVA</div>
          <div class="text-base font-semibold text-pc-text mt-0.5">
            <MoneyText :scaled="subtotalWithoutTaxScaled" />
          </div>
          <div
            v-if="showUnitTargets && batchQtyScaled > 10000 && unitPriceWithoutTaxScaled !== undefined"
            class="text-[11px] text-pc-faint mt-0.5"
          >
            <MoneyText :scaled="unitPriceWithoutTaxScaled" muted /> / {{ batchUnitLabel }}
          </div>
        </div>

        <div class="bg-pc-bg/85 rounded-[6px] px-3 py-2 border border-pc-border/70">
          <div class="text-[11px] text-pc-muted">
            IVA ({{ formatPercent(taxRateBps) }})
          </div>
          <div class="text-base font-semibold text-pc-text mt-0.5">
            <MoneyText :scaled="taxTotalScaled" />
          </div>
          <div
            v-if="showUnitTargets && batchQtyScaled > 10000"
            class="text-[11px] text-pc-faint mt-0.5"
          >
            Lote de {{ formatQty(batchQtyScaled) }} {{ batchUnitLabel }}
          </div>
        </div>

        <div class="bg-pc-bg rounded-[6px] px-3 py-2 border border-pc-accent">
          <div class="text-[11px] text-pc-accent-strong font-medium">Total con IVA</div>
          <div class="text-lg font-bold text-pc-text mt-0.5">
            <MoneyText :scaled="totalWithTaxScaled" />
          </div>
          <div
            v-if="showUnitTargets && batchQtyScaled > 10000 && unitPriceWithTaxScaled !== undefined"
            class="text-[11px] text-pc-muted mt-0.5"
          >
            <MoneyText :scaled="unitPriceWithTaxScaled" muted /> / {{ batchUnitLabel }}
          </div>
        </div>
      </div>

      <div v-if="showRoundingControls" class="pt-1 border-t border-pc-active/70 flex flex-wrap items-center justify-between gap-2">
        <span class="text-xs text-pc-muted font-medium">Redondeo:</span>
        <RoundingControl
          :mode="roundingMode"
          :step-scaled="roundingStepScaled"
          :target="roundingTarget"
          :show-unit-targets="showUnitTargets"
          @update:mode="emit('update:roundingMode', $event)"
          @update:step-scaled="emit('update:roundingStepScaled', $event)"
          @update:target="emit('update:roundingTarget', $event)"
        />
      </div>
    </div>
  </Callout>
</template>
