<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { api, type ErpUiModule } from "@pingu/core-contracts";
import NotionShell from "./layouts/NotionShell.vue";
import QuickStartScreen from "./pages/QuickStartScreen.vue";

defineProps<{
  modules: ErpUiModule[];
}>();

const checkingOnboarding = ref(true);
const onboardingCompleted = ref(true);
let unlistenReset: (() => void) | null = null;

function handleResetOnboarding() {
  onboardingCompleted.value = false;
}

onMounted(async () => {
  window.addEventListener("pingu:reset-onboarding", handleResetOnboarding);
  if ("__TAURI_INTERNALS__" in window) {
    try {
      const { listen } = await import("@tauri-apps/api/event");
      unlistenReset = await listen("pingu:reset-onboarding", handleResetOnboarding);
    } catch {
      // Ignore outside Tauri runtime
    }
  }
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

onUnmounted(() => {
  window.removeEventListener("pingu:reset-onboarding", handleResetOnboarding);
  unlistenReset?.();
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
