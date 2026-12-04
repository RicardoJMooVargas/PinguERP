<script setup lang="ts">
import { computed } from "vue";
import { formatMoney } from "@pingu/core-contracts";

const props = withDefaults(
  defineProps<{
    scaled: number;
    currency?: string;
    muted?: boolean;
  }>(),
  {
    currency: "MXN",
    muted: false,
  },
);

const formatted = computed(() => formatMoney(props.scaled, props.currency));
</script>

<template>
  <span class="tabular-nums" :class="muted ? 'text-pc-muted' : 'text-pc-text'">
    {{ formatted }}
  </span>
</template>
