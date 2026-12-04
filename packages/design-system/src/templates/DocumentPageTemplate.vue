<script setup lang="ts">
import PcEmoji from "../atoms/PcEmoji.vue";
import PcInlineInput from "../atoms/PcInlineInput.vue";
import EmojiPicker from "../molecules/EmojiPicker.vue";

withDefaults(
  defineProps<{
    icon?: string | null;
    title: string;
    subtitle?: string;
    readonlyTitle?: boolean;
    editableIcon?: boolean;
  }>(),
  {
    icon: "📄",
    subtitle: "",
    readonlyTitle: false,
    editableIcon: true,
  },
);

const emit = defineEmits<{
  (e: "update:icon", value: string): void;
  (e: "update:title", value: string): void;
}>();
</script>

<template>
  <div class="max-w-[920px] mx-auto px-8 py-9 pb-20">
    <!-- Document Icon + Title -->
    <div class="mb-6">
      <div class="mb-2">
        <EmojiPicker
          v-if="editableIcon"
          :model-value="icon"
          size="xl"
          @update:model-value="emit('update:icon', $event)"
        />
        <PcEmoji v-else :emoji="icon" size="xl" />
      </div>

      <PcInlineInput
        :model-value="title"
        size="h1"
        placeholder="Sin título"
        :readonly="readonlyTitle"
        @update:model-value="emit('update:title', $event)"
      />
      <p v-if="subtitle" class="text-xs text-pc-muted px-1 mt-1">{{ subtitle }}</p>
    </div>

    <!-- Properties Block -->
    <div
      v-if="$slots.properties"
      class="border-y border-pc-border/80 py-3 mb-7 flex flex-col gap-0.5"
    >
      <slot name="properties" />
    </div>

    <!-- Document Blocks -->
    <div class="flex flex-col gap-7">
      <slot />
    </div>

    <!-- Optional Add Block Menu -->
    <div v-if="$slots['add-block']" class="mt-7 pt-4 border-t border-pc-border/60">
      <slot name="add-block" />
    </div>
  </div>
</template>
