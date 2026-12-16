<script setup lang="ts">
import { ref } from "vue";
import { formatPercent } from "@pingu/core-contracts";
import MoneyText from "../atoms/MoneyText.vue";
import PcBadge from "../atoms/PcBadge.vue";
import PercentInput from "../molecules/PercentInput.vue";
import Callout from "./Callout.vue";

export interface CostBreakdownItem {
  label: string;
  amountScaled: number;
}

withDefaults(
  defineProps<{
    directCostTotalScaled: number;
    breakdownItems: CostBreakdownItem[];
    profitMarginBps: number;
    effectiveMarginBps: number;
    profitAmountScaled: number;
    editableMargin?: boolean;
    taxRateBps?: number;
  }>(),
  {
    editableMargin: true,
    taxRateBps: 1600,
  },
);

const emit = defineEmits<{
  (e: "update:profitMarginBps", value: number): void;
  (e: "update:taxRateBps", value: number): void;
}>();

const open = ref(true);
</script>

<template>
  <Callout icon="🔒" tone="neutral">
    <div class="flex flex-col gap-2">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <button
          type="button"
          @click="open = !open"
          class="flex items-center gap-2 text-left cursor-pointer"
        >
          <span class="text-sm font-semibold text-pc-text">
            Ajuste interno — no se muestra al cliente
          </span>
          <PcBadge tone="neutral">{{ open ? "Ocultar" : "Ver detalle" }}</PcBadge>
        </button>

        <div class="flex items-center gap-3 text-xs">
          <span class="text-pc-muted">
            Ganancia neta:
            <strong class="text-pc-success font-semibold">
              <MoneyText :scaled="profitAmountScaled" />
            </strong>
          </span>
          <PcBadge tone="green">
            Margen {{ formatPercent(effectiveMarginBps) }}
          </PcBadge>
        </div>
      </div>

      <div v-if="open" class="pt-2 border-t border-pc-border/80 flex flex-col gap-3">
        <div
          v-if="breakdownItems.length > 0"
          class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 gap-2"
        >
          <div
            v-for="item in breakdownItems"
            :key="item.label"
            class="bg-pc-bg rounded-[6px] px-2.5 py-1.5 border border-pc-border/70"
          >
            <div class="text-[11px] text-pc-muted truncate">{{ item.label }}</div>
            <div class="text-xs font-medium text-pc-text mt-0.5">
              <MoneyText :scaled="item.amountScaled" />
            </div>
          </div>
        </div>

        <div class="flex flex-wrap items-center justify-between gap-4 pt-1">
          <div class="text-xs text-pc-muted">
            Costo directo total:
            <strong class="text-pc-text font-semibold ml-1">
              <MoneyText :scaled="directCostTotalScaled" />
            </strong>
          </div>

          <div class="flex flex-wrap items-center gap-4">
            <div v-if="editableMargin" class="flex items-center gap-2">
              <span class="text-xs text-pc-muted">% Beneficio interno:</span>
              <div class="w-24 bg-pc-bg border border-pc-border rounded-[6px] px-1">
                <PercentInput
                  :model-value="profitMarginBps"
                  size="sm"
                  @update:model-value="emit('update:profitMarginBps', $event)"
                />
              </div>
            </div>

            <div v-if="editableMargin" class="flex items-center gap-2">
              <span class="text-xs text-pc-muted">IVA aplicado:</span>
              <div class="w-20 bg-pc-bg border border-pc-border rounded-[6px] px-1">
                <PercentInput
                  :model-value="taxRateBps"
                  size="sm"
                  @update:model-value="emit('update:taxRateBps', $event)"
                />
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </Callout>
</template>
