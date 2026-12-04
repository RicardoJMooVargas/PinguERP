<script setup lang="ts">
import type { ErpUiModule } from "@pingu/core-contracts";
import NotionShell from "./layouts/NotionShell.vue";

defineProps<{
  modules: ErpUiModule[];
}>();
</script>

<template>
  <NotionShell :modules="modules" />
</template>
