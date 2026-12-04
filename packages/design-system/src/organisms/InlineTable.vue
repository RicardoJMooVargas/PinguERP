<script setup lang="ts">
export interface InlineTableColumn {
  key: string;
  label: string;
  align?: "left" | "right";
  width?: string;
}

withDefaults(
  defineProps<{
    columns: InlineTableColumn[];
    rows: any[];
    addLabel?: string;
    emptyText?: string;
    readonly?: boolean;
  }>(),
  {
    addLabel: "+ Agregar línea",
    emptyText: "Sin líneas registradas",
    readonly: false,
  },
);

const emit = defineEmits<{
  (e: "add"): void;
  (e: "remove", index: number): void;
}>();
</script>

<template>
  <div class="w-full overflow-x-auto">
    <table class="w-full border-collapse text-sm">
      <thead>
        <tr class="border-b border-pc-border text-xs text-pc-muted">
          <th
            v-for="col in columns"
            :key="col.key"
            :style="col.width ? { width: col.width } : undefined"
            class="py-1.5 px-2 font-medium whitespace-nowrap"
            :class="col.align === 'right' ? 'text-right' : 'text-left'"
          >
            {{ col.label }}
          </th>
          <th v-if="!readonly" class="w-8" />
        </tr>
      </thead>
      <tbody>
        <tr
          v-for="(row, idx) in rows"
          :key="row.id || idx"
          class="group border-b border-pc-border/60 hover:bg-pc-hover/40 transition-colors"
        >
          <slot name="row" :row="row" :index="idx" />
          <td v-if="!readonly" class="py-1 px-1 text-right align-middle">
            <button
              type="button"
              title="Quitar línea"
              @click="emit('remove', idx)"
              class="opacity-0 group-hover:opacity-100 w-6 h-6 inline-flex items-center justify-center rounded text-xs text-pc-faint hover:text-pc-danger hover:bg-pc-danger-bg transition-opacity cursor-pointer"
            >
              ✕
            </button>
          </td>
        </tr>
        <tr v-if="rows.length === 0">
          <td
            :colspan="columns.length + (readonly ? 0 : 1)"
            class="py-3 px-2 text-xs text-pc-faint text-center"
          >
            {{ emptyText }}
          </td>
        </tr>
      </tbody>
    </table>

    <div v-if="!readonly" class="mt-1">
      <button
        type="button"
        @click="emit('add')"
        class="px-2 py-1 rounded-[6px] text-xs text-pc-muted hover:text-pc-text hover:bg-pc-hover transition-colors cursor-pointer"
      >
        {{ addLabel }}
      </button>
    </div>
  </div>
</template>
