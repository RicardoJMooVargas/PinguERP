export { default as PcButton } from "./atoms/PcButton.vue";
export { default as PcIconButton } from "./atoms/PcIconButton.vue";
export { default as PcEmoji } from "./atoms/PcEmoji.vue";
export { default as PcBadge } from "./atoms/PcBadge.vue";
export { default as MoneyText } from "./atoms/MoneyText.vue";
export { default as PcInlineInput } from "./atoms/PcInlineInput.vue";
export { default as PcCheckbox } from "./atoms/PcCheckbox.vue";

export { default as PropertyRow } from "./molecules/PropertyRow.vue";
export { default as DocRefChip } from "./molecules/DocRefChip.vue";
export { default as EmojiPicker } from "./molecules/EmojiPicker.vue";
export { default as SelectPill, type PillOption } from "./molecules/SelectPill.vue";
export { default as MoneyInput } from "./molecules/MoneyInput.vue";
export { default as PercentInput } from "./molecules/PercentInput.vue";
export { default as QtyInput } from "./molecules/QtyInput.vue";
export { default as RelationPicker, type RelationOption } from "./molecules/RelationPicker.vue";
export { default as RoundingControl } from "./molecules/RoundingControl.vue";
export { default as ImageAttachmentField } from "./molecules/ImageAttachmentField.vue";
export { default as ThemePickerPopover } from "./molecules/ThemePickerPopover.vue";

export { default as SidebarNav } from "./organisms/SidebarNav.vue";
export { default as TopBar, type BreadcrumbPart } from "./organisms/TopBar.vue";
export { default as InlineTable, type InlineTableColumn } from "./organisms/InlineTable.vue";
export { default as Callout } from "./organisms/Callout.vue";
export { default as TotalsBreakdownCard } from "./organisms/TotalsBreakdownCard.vue";
export { default as InternalPanel, type CostBreakdownItem } from "./organisms/InternalPanel.vue";
export { default as QuickFindDialog } from "./organisms/QuickFindDialog.vue";
export { default as TrashDialog } from "./organisms/TrashDialog.vue";
export { default as ContextMenu } from "./organisms/ContextMenu.vue";
export { default as ProjectFilesTree } from "./organisms/ProjectFilesTree.vue";
export type { FileTreeFolderNode } from "./organisms/ProjectFilesTreeNode.vue";
export { default as RichTextSurface } from "./organisms/RichTextSurface.vue";
export { default as PcRichTextEditor } from "./organisms/PcRichTextEditor.vue";

export {
  sanitizeRichText,
  richTextToPlainText,
  isRichTextEmpty,
  type RichTextCommand,
  type RichTextActiveFormats,
} from "./utils/richText";

export {
  default as ModuleHomeTemplate,
  type ModuleHomeGroup,
  type ModuleHomeGroupItem,
} from "./templates/ModuleHomeTemplate.vue";
export { default as DocumentPageTemplate } from "./templates/DocumentPageTemplate.vue";

export { usePageShell, type TopBarMenuAction } from "./composables/usePageShell";
export {
  useContextMenu,
  type ContextMenuEntry,
  type ContextMenuItem,
  type ContextMenuOptions,
  type ContextMenuSeparator,
} from "./composables/useContextMenu";
export {
  useDocumentActions,
  canDuplicateDoc,
  type DocumentActionCallbacks,
} from "./composables/useDocumentActions";
export {
  useTheme,
  initTheme,
  THEME_PRESETS,
  type ThemeColorMode,
  type ThemePresetId,
  type ThemePreset,
  type ThemeState,
} from "./composables/useTheme";
export { useViewport } from "./composables/useViewport";
