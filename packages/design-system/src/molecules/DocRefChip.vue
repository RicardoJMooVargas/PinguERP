<script setup lang="ts">
import { computed } from "vue";
import { RouterLink } from "vue-router";
import { docRefToPath, type DocRef } from "@pingu/core-contracts";
import { useDocumentActions } from "../composables/useDocumentActions";

const props = withDefaults(
  defineProps<{
    docRef: DocRef;
    showSubtitle?: boolean;
  }>(),
  {
    showSubtitle: false,
  },
);

const to = computed(() => docRefToPath(props.docRef));
const { openDocumentContextMenu } = useDocumentActions();
</script>

<template>
  <RouterLink
    :to="to"
    @contextmenu.prevent="openDocumentContextMenu($event, docRef)"
    class="inline-flex items-center gap-1.5 px-2 py-0.5 rounded-[6px] text-sm text-pc-text hover:bg-pc-hover transition-colors max-w-full group"
  >
    <span class="shrink-0 leading-none">{{ docRef.icon || "📄" }}</span>
    <span class="truncate underline decoration-pc-border group-hover:decoration-pc-accent-strong underline-offset-3 font-medium">
      {{ docRef.title }}
    </span>
    <span v-if="showSubtitle && docRef.subtitle" class="text-xs text-pc-faint shrink-0">
      {{ docRef.subtitle }}
    </span>
  </RouterLink>
</template>
