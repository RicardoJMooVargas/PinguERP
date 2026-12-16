<script setup lang="ts">
import { computed, nextTick, onUnmounted, ref, watch } from "vue";
import PcButton from "../atoms/PcButton.vue";
import PcBadge from "../atoms/PcBadge.vue";
import { useViewport } from "../composables/useViewport";
import {
  isRichTextEmpty,
  richTextToPlainText,
  sanitizeRichText,
} from "../utils/richText";
import RichTextSurface from "./RichTextSurface.vue";

const props = withDefaults(
  defineProps<{
    modelValue?: string | null;
    variant?: "compact" | "expanded";
    readonly?: boolean;
    label?: string;
    icon?: string;
    placeholder?: string;
    maxLines?: number;
    minHeight?: string;
    toolbarPlacement?: "auto" | "top" | "bottom";
  }>(),
  {
    modelValue: "",
    variant: "compact",
    readonly: false,
    label: "Descripción",
    icon: "📝",
    placeholder: "Agregar descripción enriquecida...",
    maxLines: 2,
    minHeight: "170px",
    toolbarPlacement: "auto",
  },
);

const emit = defineEmits<{
  (e: "update:modelValue", value: string): void;
  (e: "open"): void;
  (e: "close"): void;
}>();

const { isMobile } = useViewport();

const triggerEl = ref<HTMLElement | null>(null);
const windowEl = ref<HTMLElement | null>(null);

const modalOpen = ref(false);
const closing = ref(false);
const backdropVisible = ref(false);
const windowStyle = ref<Record<string, string>>({});

const draftValue = ref("");
const initialSnapshot = ref("");
let originPoint: { rect: DOMRect; x: number; y: number } | null = null;
let closeTimer: number | null = null;

const sanitizedHtml = computed(() => sanitizeRichText(props.modelValue));
const isEmpty = computed(() => isRichTextEmpty(props.modelValue));
const canExpand = computed(() => !(props.readonly && isEmpty.value));

const wordStats = computed(() => {
  const text = richTextToPlainText(draftValue.value);
  if (!text) return "0 palabras · 0 caracteres";
  const words = text.split(/\s+/).filter(Boolean).length;
  return `${words} ${words === 1 ? "palabra" : "palabras"} · ${text.length} caracteres`;
});

function prefersReducedMotion(): boolean {
  return (
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

function clamp(v: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, v));
}

function buildFlipTransform(
  fromRect: DOMRect,
  targetRect: DOMRect,
  clickX: number,
  clickY: number,
): string {
  const targetCx = targetRect.left + targetRect.width / 2;
  const targetCy = targetRect.top + targetRect.height / 2;
  const dx = clickX - targetCx;
  const dy = clickY - targetCy;
  const sx = clamp(fromRect.width / Math.max(targetRect.width, 1), 0.16, 0.55);
  const sy = clamp(fromRect.height / Math.max(targetRect.height, 1), 0.12, 0.42);
  return `translate3d(${dx.toFixed(1)}px, ${dy.toFixed(1)}px, 0) scale(${sx.toFixed(3)}, ${sy.toFixed(3)})`;
}

function onExpandedUpdate(val: string) {
  emit("update:modelValue", val);
}

function onModalSurfaceUpdate(val: string) {
  draftValue.value = val;
  if (!props.readonly) {
    emit("update:modelValue", val);
  }
}

async function openFromTrigger(event?: MouseEvent) {
  if (!canExpand.value || modalOpen.value) return;
  if (closeTimer !== null) {
    window.clearTimeout(closeTimer);
    closeTimer = null;
  }

  const rect = triggerEl.value?.getBoundingClientRect() ??
    new DOMRect(window.innerWidth / 2 - 120, window.innerHeight / 2 - 20, 240, 40);
  const clickX = event && event.clientX > 0 ? event.clientX : rect.left + rect.width / 2;
  const clickY = event && event.clientY > 0 ? event.clientY : rect.top + rect.height / 2;

  originPoint = { rect, x: clickX, y: clickY };
  initialSnapshot.value = props.modelValue ?? "";
  draftValue.value = sanitizeRichText(props.modelValue);

  closing.value = false;
  backdropVisible.value = false;
  modalOpen.value = true;
  emit("open");

  await nextTick();
  const win = windowEl.value;
  if (!win) {
    backdropVisible.value = true;
    windowStyle.value = { opacity: "1", transform: "translate3d(0, 0, 0) scale(1, 1)" };
    return;
  }

  if (prefersReducedMotion()) {
    backdropVisible.value = true;
    windowStyle.value = { opacity: "1", transform: "none" };
    return;
  }

  const targetRect = win.getBoundingClientRect();
  windowStyle.value = {
    transform: buildFlipTransform(rect, targetRect, clickX, clickY),
    opacity: "0.22",
    transition: "none",
    transformOrigin: "center center",
    willChange: "transform, opacity",
  };

  void win.offsetWidth;
  requestAnimationFrame(() => {
    backdropVisible.value = true;
    windowStyle.value = {
      transform: "translate3d(0, 0, 0) scale(1, 1)",
      opacity: "1",
      transition:
        "transform 280ms cubic-bezier(0.16, 1, 0.3, 1), opacity 200ms ease-out",
      transformOrigin: "center center",
      willChange: "transform, opacity",
    };
  });
}

function closeWindow(revertChanges: boolean) {
  if (!modalOpen.value || closing.value) return;
  closing.value = true;

  if (revertChanges && !props.readonly) {
    emit("update:modelValue", initialSnapshot.value);
  }

  const win = windowEl.value;
  if (!win || prefersReducedMotion()) {
    backdropVisible.value = false;
    modalOpen.value = false;
    closing.value = false;
    emit("close");
    return;
  }

  const currentTriggerRect = triggerEl.value?.getBoundingClientRect() ?? originPoint?.rect;
  const targetRect = win.getBoundingClientRect();
  const destRect = currentTriggerRect ?? targetRect;
  const destX = originPoint?.x ?? destRect.left + destRect.width / 2;
  const destY = originPoint?.y ?? destRect.top + destRect.height / 2;

  backdropVisible.value = false;
  windowStyle.value = {
    transform: buildFlipTransform(destRect, targetRect, destX, destY),
    opacity: "0",
    transition:
      "transform 210ms cubic-bezier(0.4, 0, 1, 1), opacity 170ms ease-in",
    transformOrigin: "center center",
    willChange: "transform, opacity",
  };

  closeTimer = window.setTimeout(() => {
    modalOpen.value = false;
    closing.value = false;
    closeTimer = null;
    emit("close");
  }, 215);
}

function onGlobalKeyDown(event: KeyboardEvent) {
  if (modalOpen.value && event.key === "Escape") {
    event.preventDefault();
    event.stopPropagation();
    closeWindow(false);
  }
}

watch(modalOpen, (open) => {
  if (typeof window === "undefined") return;
  if (open) {
    window.addEventListener("keydown", onGlobalKeyDown, true);
  } else {
    window.removeEventListener("keydown", onGlobalKeyDown, true);
  }
});

onUnmounted(() => {
  if (typeof window !== "undefined") {
    window.removeEventListener("keydown", onGlobalKeyDown, true);
  }
  if (closeTimer !== null) {
    window.clearTimeout(closeTimer);
  }
});
</script>

<template>
  <!-- CONTEXTO 1: Editor amplio desplegado directamente -->
  <RichTextSurface
    v-if="variant === 'expanded'"
    :model-value="modelValue ?? ''"
    :placeholder="placeholder"
    :readonly="readonly"
    :min-height="minHeight"
    :toolbar-placement="toolbarPlacement"
    @update:model-value="onExpandedUpdate"
  />

  <!-- CONTEXTO 2: Compacto (primeras líneas + ventana animada al clic) -->
  <div v-else class="w-full min-w-0">
    <div
      ref="triggerEl"
      :role="canExpand ? 'button' : undefined"
      :tabindex="canExpand ? 0 : undefined"
      @click="openFromTrigger($event)"
      @keydown.enter.prevent="openFromTrigger()"
      @keydown.space.prevent="openFromTrigger()"
      class="group relative w-full rounded-[7px] px-2 py-1.5 transition-colors"
      :class="
        canExpand
          ? 'cursor-pointer hover:bg-pc-hover/70 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-pc-accent'
          : 'cursor-default'
      "
    >
      <div
        v-if="!isEmpty"
        class="pc-rich-prose pc-rich-clamp pr-14"
        :style="{ '--pc-rich-lines': String(maxLines) }"
        v-html="sanitizedHtml"
      />
      <div v-else class="text-sm text-pc-faint pr-14">
        {{ readonly ? "—" : placeholder }}
      </div>

      <span
        v-if="canExpand"
        class="pc-no-print absolute top-1.5 right-2 inline-flex items-center gap-1 px-1.5 py-0.5 rounded-[5px] text-[11px] font-medium bg-pc-sidebar/90 border border-pc-border text-pc-muted opacity-80 sm:opacity-0 sm:group-hover:opacity-100 sm:group-focus-visible:opacity-100 transition-opacity"
      >
        ⤢ {{ readonly ? "Ver" : "Editar" }}
      </span>
    </div>

    <!-- Ventana expandida con animación FLIP desde el clic -->
    <Teleport to="body">
      <div
        v-if="modalOpen"
        class="pc-no-print fixed inset-0 z-50 flex items-center justify-center transition-colors duration-200"
        :class="[
          isMobile ? 'p-0' : 'p-4 sm:p-6',
          backdropVisible ? 'bg-black/40 backdrop-blur-[2px]' : 'bg-black/0',
        ]"
        @click.self="closeWindow(false)"
      >
        <div
          ref="windowEl"
          :style="windowStyle"
          class="flex flex-col bg-pc-bg text-pc-text overflow-hidden"
          :class="
            isMobile
              ? 'fixed inset-0 w-full h-[100dvh] rounded-none pt-[var(--pc-safe-top)]'
              : 'w-[min(840px,92vw)] h-[min(640px,84vh)] rounded-[14px] border border-pc-border shadow-2xl'
          "
        >
          <!-- Barra superior de la ventana -->
          <header class="flex items-center justify-between gap-3 px-4 py-3 border-b border-pc-border bg-pc-sidebar/60 shrink-0">
            <div class="flex items-center gap-2 min-w-0">
              <span class="text-lg leading-none shrink-0">{{ icon }}</span>
              <div class="min-w-0">
                <h3 class="text-sm font-semibold text-pc-text truncate">{{ label }}</h3>
                <p class="text-[11px] text-pc-muted truncate">{{ wordStats }}</p>
              </div>
              <PcBadge v-if="readonly" tone="neutral">Solo lectura</PcBadge>
            </div>

            <div class="flex items-center gap-1.5 shrink-0">
              <PcButton
                v-if="!readonly"
                size="sm"
                variant="ghost"
                @click="closeWindow(true)"
              >
                Cancelar
              </PcButton>
              <PcButton size="sm" variant="ink" @click="closeWindow(false)">
                {{ readonly ? "Cerrar" : "Listo" }}
              </PcButton>
            </div>
          </header>

          <!-- Cuerpo completo del editor enriquecido -->
          <div class="flex-1 min-h-0 p-3 sm:p-4 flex flex-col">
            <RichTextSurface
              :model-value="draftValue"
              :placeholder="placeholder"
              :readonly="readonly"
              :fill-height="true"
              :autofocus="!readonly"
              :toolbar-placement="toolbarPlacement"
              @update:model-value="onModalSurfaceUpdate"
            />
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>
