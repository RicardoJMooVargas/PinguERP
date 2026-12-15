<script setup lang="ts">
import { ref, watch } from "vue";
import { api } from "@pingu/core-contracts";
import PcButton from "../atoms/PcButton.vue";

// Module-level cache so switching view/edit or reopening docs has zero flicker
const dataUrlCache = new Map<string, string>();

const props = withDefaults(
  defineProps<{
    modelValue?: string | null;
    readonly?: boolean;
    placeholder?: string;
  }>(),
  {
    modelValue: null,
    readonly: false,
    placeholder: "Arrastra una imagen, selecciona un archivo o presiona Ctrl+V para pegar",
  },
);

const emit = defineEmits<{
  (e: "update:modelValue", value: string | null): void;
}>();

const fileInput = ref<HTMLInputElement | null>(null);
const previewUrl = ref<string | null>(null);
const busy = ref(false);
const dragOver = ref(false);
const errorMsg = ref<string | null>(null);
const lightboxOpen = ref(false);

async function loadPreview(relPath: string | null | undefined) {
  if (!relPath) {
    previewUrl.value = null;
    return;
  }
  const cached = dataUrlCache.get(relPath);
  if (cached) {
    previewUrl.value = cached;
    return;
  }
  try {
    const url = await api.attachments.readDataUrl(relPath);
    if (url) {
      dataUrlCache.set(relPath, url);
    }
    previewUrl.value = url;
  } catch (e) {
    console.error("Error leyendo imagen adjunta:", e);
    previewUrl.value = null;
  }
}

watch(
  () => props.modelValue,
  (val) => {
    loadPreview(val);
  },
  { immediate: true },
);

async function compressImage(
  blob: Blob,
): Promise<{ bytes: number[]; ext: string; dataUrl: string }> {
  const MAX_DIM = 1280;
  const bitmap = await createImageBitmap(blob);
  const scale = Math.min(1, MAX_DIM / Math.max(bitmap.width, bitmap.height));
  const width = Math.max(1, Math.round(bitmap.width * scale));
  const height = Math.max(1, Math.round(bitmap.height * scale));

  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d");
  if (!ctx) {
    bitmap.close();
    throw new Error("No se pudo inicializar el lienzo para comprimir la imagen.");
  }
  ctx.drawImage(bitmap, 0, 0, width, height);
  bitmap.close();

  const tryEncode = (mime: string, quality: number) =>
    new Promise<Blob | null>((resolve) =>
      canvas.toBlob((b) => resolve(b), mime, quality),
    );

  let outBlob = await tryEncode("image/webp", 0.85);
  let ext = "webp";
  if (!outBlob || outBlob.type !== "image/webp") {
    outBlob = await tryEncode("image/jpeg", 0.86);
    ext = "jpg";
  }
  if (!outBlob) {
    throw new Error("No se pudo comprimir la imagen.");
  }

  const arrBuf = await outBlob.arrayBuffer();
  const bytes = Array.from(new Uint8Array(arrBuf));
  const dataUrl = await new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result));
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(outBlob!);
  });

  return { bytes, ext, dataUrl };
}

async function processBlob(blob: Blob) {
  errorMsg.value = null;
  if (!blob.type.startsWith("image/")) {
    errorMsg.value = "El archivo seleccionado no es una imagen válida.";
    return;
  }
  busy.value = true;
  try {
    const { bytes, ext, dataUrl } = await compressImage(blob);
    const relPath = await api.attachments.save(bytes, ext);
    dataUrlCache.set(relPath, dataUrl);
    previewUrl.value = dataUrl;
    emit("update:modelValue", relPath);
  } catch (e) {
    console.error(e);
    errorMsg.value =
      e instanceof Error ? e.message : "No se pudo guardar la imagen.";
  } finally {
    busy.value = false;
  }
}

function openFileDialog() {
  if (props.readonly || busy.value) return;
  fileInput.value?.click();
}

async function onFileChange(ev: Event) {
  const input = ev.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = "";
  if (file) {
    await processBlob(file);
  }
}

async function onDrop(ev: DragEvent) {
  dragOver.value = false;
  if (props.readonly || busy.value) return;
  const file = ev.dataTransfer?.files?.[0];
  if (file) {
    await processBlob(file);
  }
}

async function onPasteEvent(ev: ClipboardEvent) {
  if (props.readonly || busy.value) return;
  const items = ev.clipboardData?.items;
  if (!items) return;
  for (const item of Array.from(items)) {
    if (item.type.startsWith("image/")) {
      ev.preventDefault();
      const file = item.getAsFile();
      if (file) {
        await processBlob(file);
        return;
      }
    }
  }
}

async function pasteFromClipboardButton() {
  if (props.readonly || busy.value) return;
  errorMsg.value = null;
  if (!navigator.clipboard || typeof navigator.clipboard.read !== "function") {
    errorMsg.value = "Haz clic en el recuadro y presiona Ctrl+V para pegar la imagen.";
    return;
  }
  try {
    const clipboardItems = await navigator.clipboard.read();
    for (const item of clipboardItems) {
      const imageType = item.types.find((t) => t.startsWith("image/"));
      if (imageType) {
        const blob = await item.getType(imageType);
        await processBlob(blob);
        return;
      }
    }
    errorMsg.value = "No se encontró ninguna imagen en el portapapeles.";
  } catch {
    errorMsg.value = "Haz clic en el recuadro y presiona Ctrl+V para pegar la imagen.";
  }
}

function removeImage() {
  if (props.readonly) return;
  errorMsg.value = null;
  previewUrl.value = null;
  emit("update:modelValue", null);
}
</script>

<template>
  <div class="w-full">
    <input
      ref="fileInput"
      type="file"
      accept="image/*"
      class="hidden"
      @change="onFileChange"
    />

    <!-- READ-ONLY / PRINT VIEW -->
    <template v-if="readonly">
      <div v-if="previewUrl" class="py-1">
        <button
          type="button"
          title="Ver imagen en tamaño completo"
          @click="lightboxOpen = true"
          class="group relative inline-block rounded-[8px] border border-pc-border bg-pc-sidebar/40 p-1 hover:border-pc-accent transition-colors cursor-zoom-in"
        >
          <img
            :src="previewUrl"
            alt="Imagen de referencia del documento"
            class="max-h-[180px] max-w-[320px] rounded-[6px] object-contain block"
          />
        </button>
      </div>
      <span v-else class="px-2 text-sm text-pc-muted">—</span>
    </template>

    <!-- EDIT MODE -->
    <template v-else>
      <div
        tabindex="0"
        @paste="onPasteEvent"
        @dragover.prevent="dragOver = true"
        @dragleave="dragOver = false"
        @drop.prevent="onDrop"
        class="rounded-[8px] border border-dashed transition-colors p-2.5 outline-none focus:border-pc-accent focus:bg-pc-accent-soft/20"
        :class="
          dragOver
            ? 'border-pc-accent bg-pc-accent-soft/40'
            : 'border-pc-border bg-pc-sidebar/40 hover:border-pc-accent/70'
        "
      >
        <div v-if="previewUrl" class="flex flex-wrap items-center gap-3">
          <button
            type="button"
            title="Ver imagen completa"
            @click="lightboxOpen = true"
            class="rounded-[6px] border border-pc-border bg-pc-bg p-0.5 cursor-zoom-in shrink-0"
          >
            <img
              :src="previewUrl"
              alt="Vista previa"
              class="h-20 w-28 object-cover rounded-[5px] block"
            />
          </button>

          <div class="flex flex-wrap items-center gap-1.5">
            <PcButton size="sm" variant="soft" :disabled="busy" @click="openFileDialog">
              📁 Cambiar
            </PcButton>
            <PcButton
              size="sm"
              variant="soft"
              :disabled="busy"
              @click="pasteFromClipboardButton"
            >
              📋 Pegar
            </PcButton>
            <PcButton size="sm" variant="danger" :disabled="busy" @click="removeImage">
              ✕ Quitar
            </PcButton>
          </div>
        </div>

        <div v-else class="flex flex-wrap items-center justify-between gap-2">
          <span class="text-xs text-pc-muted">
            {{ busy ? "Comprimiendo y guardando imagen..." : placeholder }}
          </span>
          <div class="flex items-center gap-1.5 shrink-0">
            <PcButton size="sm" variant="soft" :disabled="busy" @click="openFileDialog">
              📁 Archivo
            </PcButton>
            <PcButton
              size="sm"
              variant="soft"
              :disabled="busy"
              @click="pasteFromClipboardButton"
            >
              📋 Pegar (Ctrl+V)
            </PcButton>
          </div>
        </div>

        <p v-if="errorMsg" class="mt-1.5 text-[11px] text-pc-danger">
          {{ errorMsg }}
        </p>
      </div>
    </template>

    <!-- LIGHTBOX PREVIEW -->
    <Teleport to="body">
      <div
        v-if="lightboxOpen && previewUrl"
        class="pc-no-print fixed inset-0 z-50 bg-black/65 backdrop-blur-xs flex items-center justify-center p-6 cursor-zoom-out"
        @click="lightboxOpen = false"
      >
        <img
          :src="previewUrl"
          alt="Imagen completa"
          class="max-h-[88vh] max-w-[92vw] rounded-[10px] shadow-2xl border border-white/20 bg-pc-bg object-contain"
        />
      </div>
    </Teleport>
  </div>
</template>
