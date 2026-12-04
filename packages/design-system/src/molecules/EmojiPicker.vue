<script setup lang="ts">
import { ref } from "vue";

const props = withDefaults(
  defineProps<{
    modelValue?: string | null;
    size?: "md" | "xl";
  }>(),
  {
    modelValue: "📄",
    size: "xl",
  },
);

const emit = defineEmits<{
  (e: "update:modelValue", value: string): void;
}>();

const open = ref(false);

const EMOJIS = [
  "📄", "🛒", "🏭", "🛠️", "🧾", "🐉", "☕", "👕", "🎨", "🖨️",
  "🧵", "📦", "🔧", "⚙️", "💡", "📐", "✂️", "🔩", "🪵", "🧪",
  "💎", "🎁", "🛍️", "🏷️", "💼", "👤", "👥", "🏢", "🚚", "💰",
  "💳", "💵", "📊", "📈", "✅", "⭐", "🔥", "⚡", "📌", "🔖",
  "🖥️", "📱", "📷", "🎮", "🎵", "📚", "🏆", "🎯", "🧩", "🪴",
  "🍰", "🥐", "🍕", "🧃", "🕯️", "🧼", "🔑", "🛡️", "🐧", "🚀",
];

function pick(emoji: string) {
  emit("update:modelValue", emoji);
  open.value = false;
}
</script>

<template>
  <div class="relative inline-block">
    <button
      type="button"
      @click="open = !open"
      title="Cambiar icono"
      class="inline-flex items-center justify-center rounded-[8px] hover:bg-pc-hover transition-colors cursor-pointer select-none"
      :class="props.size === 'xl' ? 'w-16 h-16 text-[52px]' : 'w-8 h-8 text-lg'"
    >
      {{ props.modelValue || "📄" }}
    </button>

    <div
      v-if="open"
      class="fixed inset-0 z-30"
      @click="open = false"
    />
    <div
      v-if="open"
      class="absolute left-0 top-full mt-1 z-40 w-[292px] p-2.5 bg-pc-bg border border-pc-border rounded-[8px] shadow-md grid grid-cols-10 gap-1"
    >
      <button
        v-for="e in EMOJIS"
        :key="e"
        type="button"
        @click="pick(e)"
        class="w-6 h-6 flex items-center justify-center rounded hover:bg-pc-hover text-base cursor-pointer"
      >
        {{ e }}
      </button>
    </div>
  </div>
</template>
