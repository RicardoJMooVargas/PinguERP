<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import RichTextToolbar from "../molecules/RichTextToolbar.vue";
import { useViewport } from "../composables/useViewport";
import {
  createEmptyFormats,
  isRichTextEmpty,
  sanitizeRichText,
  type RichTextActiveFormats,
  type RichTextCommand,
} from "../utils/richText";

const props = withDefaults(
  defineProps<{
    modelValue?: string | null;
    placeholder?: string;
    readonly?: boolean;
    minHeight?: string;
    fillHeight?: boolean;
    autofocus?: boolean;
    toolbarPlacement?: "auto" | "top" | "bottom";
  }>(),
  {
    modelValue: "",
    placeholder: "Escribe una descripción...",
    readonly: false,
    minHeight: "160px",
    fillHeight: false,
    autofocus: false,
    toolbarPlacement: "auto",
  },
);

const emit = defineEmits<{
  (e: "update:modelValue", value: string): void;
  (e: "blur"): void;
}>();

const { isMobile } = useViewport();
const editorEl = ref<HTMLElement | null>(null);
const activeFormats = ref<RichTextActiveFormats>(createEmptyFormats());
const savedRange = ref<Range | null>(null);
let lastEmittedHtml = sanitizeRichText(props.modelValue);

const resolvedToolbarPosition = computed<"top" | "bottom">(() => {
  if (props.toolbarPlacement === "top" || props.toolbarPlacement === "bottom") {
    return props.toolbarPlacement;
  }
  return isMobile.value ? "bottom" : "top";
});

const readonlyHtml = computed(() => sanitizeRichText(props.modelValue));
const isEmpty = computed(() => isRichTextEmpty(props.modelValue));

function syncFromProps() {
  const el = editorEl.value;
  if (!el) return;
  const incoming = sanitizeRichText(props.modelValue);
  if (incoming !== lastEmittedHtml) {
    el.innerHTML = incoming;
    lastEmittedHtml = incoming;
    syncActiveFormats();
  }
}

function findAncestorTag(node: Node | null, tagNames: string[]): HTMLElement | null {
  let cur: Node | null = node;
  while (cur && cur !== editorEl.value) {
    if (cur.nodeType === 1) {
      const el = cur as HTMLElement;
      if (tagNames.includes(el.tagName.toLowerCase())) {
        return el;
      }
    }
    cur = cur.parentNode;
  }
  return null;
}

function syncActiveFormats() {
  if (props.readonly || typeof window === "undefined") return;
  const el = editorEl.value;
  if (!el) return;
  const sel = window.getSelection();
  if (!sel || sel.rangeCount === 0) return;
  const anchor = sel.anchorNode;
  if (!anchor || (anchor !== el && !el.contains(anchor))) return;

  const blockEl = findAncestorTag(anchor, ["h2", "h3", "blockquote", "p"]);
  const blockTag = blockEl?.tagName.toLowerCase();
  const block: RichTextActiveFormats["block"] =
    blockTag === "h2" || blockTag === "h3" || blockTag === "blockquote" ? blockTag : "p";

  activeFormats.value = {
    block,
    bold: document.queryCommandState("bold"),
    italic: document.queryCommandState("italic"),
    underline: document.queryCommandState("underline"),
    strike: document.queryCommandState("strikeThrough"),
    highlight: Boolean(findAncestorTag(anchor, ["mark"])),
    code: Boolean(findAncestorTag(anchor, ["code"])),
    bulletList: document.queryCommandState("insertUnorderedList"),
    orderedList: document.queryCommandState("insertOrderedList"),
    link: Boolean(findAncestorTag(anchor, ["a"])),
  };
}

function saveCurrentSelection() {
  const sel = window.getSelection();
  const el = editorEl.value;
  if (!sel || sel.rangeCount === 0 || !el) return;
  const range = sel.getRangeAt(0);
  if (el.contains(range.commonAncestorContainer)) {
    savedRange.value = range.cloneRange();
  }
}

function restoreSavedSelection() {
  const el = editorEl.value;
  if (!el) return;
  el.focus();
  if (!savedRange.value) return;
  const sel = window.getSelection();
  if (!sel) return;
  sel.removeAllRanges();
  sel.addRange(savedRange.value);
}

function emitSanitizedFromDom() {
  const el = editorEl.value;
  if (!el) return;
  const clean = sanitizeRichText(el.innerHTML);
  lastEmittedHtml = clean;
  emit("update:modelValue", clean);
}

function toggleInlineTag(tagName: "code" | "mark") {
  const el = editorEl.value;
  const sel = window.getSelection();
  if (!el || !sel || sel.rangeCount === 0) return;

  const existing = findAncestorTag(sel.anchorNode, [tagName]);
  if (existing && existing.parentNode) {
    const parent = existing.parentNode;
    const range = document.createRange();
    range.selectNodeContents(existing);
    while (existing.firstChild) {
      parent.insertBefore(existing.firstChild, existing);
    }
    parent.removeChild(existing);
    sel.removeAllRanges();
    sel.addRange(range);
    return;
  }

  const range = sel.getRangeAt(0);
  if (!el.contains(range.commonAncestorContainer)) return;

  if (range.collapsed) {
    const wrapper = document.createElement(tagName);
    const placeholder = document.createTextNode(tagName === "code" ? "código" : "texto");
    wrapper.appendChild(placeholder);
    range.insertNode(wrapper);
    const newRange = document.createRange();
    newRange.selectNodeContents(wrapper);
    sel.removeAllRanges();
    sel.addRange(newRange);
    return;
  }

  const wrapper = document.createElement(tagName);
  wrapper.appendChild(range.extractContents());
  range.insertNode(wrapper);
  const newRange = document.createRange();
  newRange.selectNodeContents(wrapper);
  sel.removeAllRanges();
  sel.addRange(newRange);
}

function execCommandAction(cmd: RichTextCommand, value?: string) {
  if (props.readonly) return;
  const el = editorEl.value;
  if (!el) return;

  if (cmd === "link" || cmd === "unlink") {
    restoreSavedSelection();
  } else {
    el.focus();
  }

  switch (cmd) {
    case "paragraph":
      document.execCommand("formatBlock", false, "p");
      break;
    case "h2":
      document.execCommand(
        "formatBlock",
        false,
        activeFormats.value.block === "h2" ? "p" : "h2",
      );
      break;
    case "h3":
      document.execCommand(
        "formatBlock",
        false,
        activeFormats.value.block === "h3" ? "p" : "h3",
      );
      break;
    case "blockquote":
      document.execCommand(
        "formatBlock",
        false,
        activeFormats.value.block === "blockquote" ? "p" : "blockquote",
      );
      break;
    case "bold":
      document.execCommand("bold");
      break;
    case "italic":
      document.execCommand("italic");
      break;
    case "underline":
      document.execCommand("underline");
      break;
    case "strike":
      document.execCommand("strikeThrough");
      break;
    case "highlight":
      toggleInlineTag("mark");
      break;
    case "code":
      toggleInlineTag("code");
      break;
    case "bulletList":
      document.execCommand("insertUnorderedList");
      break;
    case "orderedList":
      document.execCommand("insertOrderedList");
      break;
    case "hr":
      document.execCommand("insertHorizontalRule");
      break;
    case "link":
      if (value) {
        const sel = window.getSelection();
        if (sel && sel.isCollapsed) {
          const a = document.createElement("a");
          a.href = value;
          a.target = "_blank";
          a.rel = "noopener noreferrer";
          a.textContent = value;
          const r = sel.getRangeAt(0);
          r.insertNode(a);
          r.setStartAfter(a);
          r.collapse(true);
        } else {
          document.execCommand("createLink", false, value);
        }
      }
      break;
    case "unlink":
      document.execCommand("unlink");
      break;
    case "undo":
      document.execCommand("undo");
      break;
    case "redo":
      document.execCommand("redo");
      break;
    case "clear": {
      document.execCommand("removeFormat");
      const codeEl = findAncestorTag(window.getSelection()?.anchorNode ?? null, ["code", "mark"]);
      if (codeEl && codeEl.parentNode) {
        while (codeEl.firstChild) {
          codeEl.parentNode.insertBefore(codeEl.firstChild, codeEl);
        }
        codeEl.parentNode.removeChild(codeEl);
      }
      break;
    }
  }

  emitSanitizedFromDom();
  syncActiveFormats();
}

function onPaste(event: ClipboardEvent) {
  if (props.readonly) return;
  const html = event.clipboardData?.getData("text/html") ?? "";
  const plain = event.clipboardData?.getData("text/plain") ?? "";
  const clean = html ? sanitizeRichText(html) : sanitizeRichText(plain);
  if (clean) {
    document.execCommand("insertHTML", false, clean);
  }
  emitSanitizedFromDom();
  syncActiveFormats();
}

function onKeyDown(event: KeyboardEvent) {
  if (props.readonly) return;
  const mod = event.ctrlKey || event.metaKey;
  if (!mod) return;
  const key = event.key.toLowerCase();
  if (key === "b") {
    event.preventDefault();
    execCommandAction("bold");
  } else if (key === "i") {
    event.preventDefault();
    execCommandAction("italic");
  } else if (key === "u") {
    event.preventDefault();
    execCommandAction("underline");
  } else if (key === "e") {
    event.preventDefault();
    execCommandAction("code");
  } else if (event.shiftKey && key === "x") {
    event.preventDefault();
    execCommandAction("strike");
  }
}

function handleFocusOut() {
  emitSanitizedFromDom();
  emit("blur");
}

function focusEnd() {
  const el = editorEl.value;
  if (!el) return;
  el.focus();
  const sel = window.getSelection();
  if (!sel) return;
  const range = document.createRange();
  range.selectNodeContents(el);
  range.collapse(false);
  sel.removeAllRanges();
  sel.addRange(range);
  syncActiveFormats();
}

watch(
  () => props.modelValue,
  () => syncFromProps(),
);

onMounted(async () => {
  if (editorEl.value) {
    const initial = sanitizeRichText(props.modelValue);
    editorEl.value.innerHTML = initial;
    lastEmittedHtml = initial;
  }
  if (typeof document !== "undefined") {
    document.addEventListener("selectionchange", syncActiveFormats);
  }
  if (props.autofocus && !props.readonly) {
    await nextTick();
    focusEnd();
  }
});

onUnmounted(() => {
  if (typeof document !== "undefined") {
    document.removeEventListener("selectionchange", syncActiveFormats);
  }
});
</script>

<template>
  <!-- Modo solo lectura -->
  <div
    v-if="readonly"
    class="rounded-[8px] border border-pc-border bg-pc-bg px-3 py-2.5 overflow-y-auto"
    :class="fillHeight ? 'h-full' : ''"
    :style="!fillHeight ? { minHeight } : undefined"
  >
    <div v-if="!isEmpty" class="pc-rich-prose" v-html="readonlyHtml" />
    <div v-else class="text-sm text-pc-faint italic">{{ placeholder }}</div>
  </div>

  <!-- Modo edición enriquecida -->
  <div
    v-else
    class="pc-rich-surface flex overflow-hidden transition-shadow"
    :class="[
      resolvedToolbarPosition === 'bottom' ? 'flex-col-reverse' : 'flex-col',
      fillHeight ? 'h-full' : '',
    ]"
  >
    <RichTextToolbar
      :active-formats="activeFormats"
      :position="resolvedToolbarPosition"
      @prepare-link="saveCurrentSelection"
      @command="execCommandAction"
    />

    <div
      class="relative flex-1 min-h-0 overflow-y-auto px-3.5 py-2.5 cursor-text"
      :style="!fillHeight ? { minHeight } : undefined"
      @click="editorEl?.focus()"
    >
      <div
        v-if="isEmpty"
        class="pointer-events-none select-none text-sm text-pc-faint absolute inset-x-3.5 top-2.5"
      >
        {{ placeholder }}
      </div>
      <div
        ref="editorEl"
        contenteditable="true"
        class="pc-rich-prose min-h-full outline-none"
        @input="emitSanitizedFromDom"
        @keyup="syncActiveFormats"
        @mouseup="syncActiveFormats"
        @focus="syncActiveFormats"
        @blur="handleFocusOut"
        @paste.prevent="onPaste"
        @keydown="onKeyDown"
      />
    </div>
  </div>
</template>
