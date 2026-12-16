<script setup lang="ts">
import { onMounted, ref } from "vue";
import { api, type ErpUiModule } from "@pingu/core-contracts";
import NotionShell from "./layouts/NotionShell.vue";
import QuickStartScreen from "./pages/QuickStartScreen.vue";

defineProps<{
  modules: ErpUiModule[];
}>();

const checkingOnboarding = ref(true);
const onboardingCompleted = ref(true);

onMounted(async () => {
  try {
    const boot = await api.app.bootstrap();
    onboardingCompleted.value = boot.onboardingCompleted;
  } catch (e) {
    console.error("Error verificando estado inicial:", e);
    onboardingCompleted.value = true;
  } finally {
    checkingOnboarding.value = false;
  }
});
</script>

<template>
  <div
    v-if="checkingOnboarding"
    class="h-screen w-screen bg-pc-bg text-pc-muted flex items-center justify-center text-sm gap-2 select-none"
  >
    <span class="text-xl">🐧</span>
    <span>Iniciando PinguCotization...</span>
  </div>
  <QuickStartScreen
    v-else-if="!onboardingCompleted"
    @completed="onboardingCompleted = true"
  />
  <NotionShell v-else :modules="modules" />
</template>
