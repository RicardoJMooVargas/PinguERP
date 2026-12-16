<script setup lang="ts">
import { formatDateShort, type TrashItemDto } from "@pingu/core-contracts";
import PcButton from "../atoms/PcButton.vue";

defineProps<{
  open: boolean;
  items: TrashItemDto[];
}>();

const emit = defineEmits<{
  (e: "close"): void;
  (e: "restore", item: TrashItemDto): void;
}>();
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-50 bg-black/25 flex items-start justify-center pt-4 sm:pt-[12vh] px-3 sm:px-4"
      @click.self="emit('close')"
    >
      <div class="w-full max-w-[540px] bg-pc-bg border border-pc-border rounded-[10px] shadow-xl overflow-hidden">
        <div class="flex items-center justify-between px-4 py-3 border-b border-pc-border">
          <div class="flex items-center gap-2">
            <span>🗑️</span>
            <h2 class="text-sm font-semibold text-pc-text">Papelera</h2>
          </div>
          <button
            type="button"
            @click="emit('close')"
            class="text-xs text-pc-muted hover:text-pc-text cursor-pointer px-1.5 py-0.5 rounded hover:bg-pc-hover"
          >
            ✕
          </button>
        </div>

        <div class="max-h-[380px] overflow-y-auto p-2">
          <div v-if="items.length === 0" class="py-10 text-center text-sm text-pc-faint">
            La papelera está vacía
          </div>

          <div
            v-for="item in items"
            :key="item.module + ':' + item.id"
            class="flex items-center justify-between gap-3 px-3 py-2 rounded-[6px] hover:bg-pc-hover transition-colors"
          >
            <div class="min-w-0 flex items-center gap-2.5">
              <span class="text-base shrink-0">{{ item.icon }}</span>
              <div class="min-w-0">
                <div class="text-sm font-medium text-pc-text truncate">{{ item.title }}</div>
                <div class="text-xs text-pc-faint truncate">
                  {{ item.subtitle || item.module }} · Eliminado {{ formatDateShort(item.deletedAt) }}
                </div>
              </div>
            </div>
            <PcButton size="sm" variant="soft" @click="emit('restore', item)">
              Restaurar
            </PcButton>
          </div>
        </div>
      </div>
    </div>
  </Teleport>
</template>
