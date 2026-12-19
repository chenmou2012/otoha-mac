<script setup lang="ts">
/** 通用模态弹窗壳层：内置 Teleport、Escape 关闭、遮罩点击关闭与 ARIA dialog 语义。 */
import { onBeforeUnmount, onMounted } from "vue";

const props = withDefaults(
  defineProps<{
    open: boolean;
    maxWidthClass?: string;
    backdropClass?: string;
    panelClass?: string;
    closeOnBackdrop?: boolean;
    closeOnEscape?: boolean;
    ariaLabel?: string;
  }>(),
  {
    maxWidthClass: "max-w-[480px]",
    backdropClass: "bg-black/55 backdrop-blur-[3px]",
    panelClass: "rounded-[12px] border border-border-strong bg-bg-panel",
    closeOnBackdrop: true,
    closeOnEscape: true,
    ariaLabel: undefined,
  },
);

const emit = defineEmits<{
  (e: "close"): void;
}>();

function handleEscape(e: KeyboardEvent) {
  if (props.closeOnEscape && props.open && e.key === "Escape") {
    emit("close");
  }
}

onMounted(() => window.addEventListener("keydown", handleEscape));
onBeforeUnmount(() => window.removeEventListener("keydown", handleEscape));
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-50 flex items-center justify-center p-4"
      :class="backdropClass"
      @click.self="closeOnBackdrop && emit('close')"
    >
      <div
        role="dialog"
        aria-modal="true"
        :aria-label="ariaLabel"
        class="flex w-full flex-col overflow-hidden"
        :class="[maxWidthClass, panelClass]"
        style="box-shadow: var(--shadow-modal)"
      >
        <slot />
      </div>
    </div>
  </Teleport>
</template>
