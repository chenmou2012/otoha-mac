<script setup lang="ts">
/** 清除全部个人学习记录二次确认弹窗（由偏好设置与词库自学习页共用）。 */
import { ref, watch } from "vue";
import { AlertTriangle, Trash2, X } from "lucide-vue-next";
import ModalDialog from "./ModalDialog.vue";

const props = defineProps<{
  open: boolean;
  saving: boolean;
  online?: boolean;
}>();

const emit = defineEmits<{
  (e: "close"): void;
  (e: "confirm", includeStats: boolean): void;
}>();

const includeStats = ref(false);

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      includeStats.value = false;
    }
  },
);

function confirmClear() {
  emit("confirm", includeStats.value);
  emit("close");
}
</script>

<template>
  <ModalDialog :open="open" max-width-class="max-w-[480px]" @close="emit('close')">
    <header class="flex items-center justify-between border-b border-border-subtle px-5 py-3.5">
      <div class="flex items-center gap-2.5">
        <AlertTriangle class="h-4 w-4 text-error" />
        <h3 class="text-sm font-semibold text-text">确认清除全部个人学习记录</h3>
      </div>
      <button
        type="button"
        class="otoha-btn-ghost p-1 text-text-muted"
        @click="emit('close')"
      >
        <X class="h-4 w-4" />
      </button>
    </header>
    <div class="space-y-3 px-5 py-4 text-xs leading-relaxed text-text-secondary">
      <p>
        此操作将不可恢复地物理删除本机 <code class="font-mono text-text">user_learning.db</code>（含 WAL / SHM 附属文件），并立即清零内存索引、会话上下文与预测缓存，包含全部自动学习的选词偏好、分段造词、上下文搭配、应用默认态统计与遗忘墓碑。
      </p>
      <div class="rounded-[8px] border border-border bg-bg-sunken/70 px-3.5 py-2.5 text-text-muted">
        您手动维护与导入的自定义短语（<code class="font-mono">user_phrases.json</code>）、手动固定应用偏好与输入方案设置将被完整保留。
      </div>
      <label class="flex cursor-pointer items-center gap-2 pt-1 text-xs text-text">
        <input v-model="includeStats" type="checkbox" class="accent-primary" />
        同时清空本地零明文打字统计（<code class="font-mono">stats.sqlite3</code>）
      </label>
    </div>
    <footer class="flex items-center justify-end gap-2 border-t border-border-subtle bg-bg-sunken/40 px-5 py-3">
      <button
        type="button"
        class="otoha-btn-secondary px-3.5 py-1.5 text-xs"
        @click="emit('close')"
      >
        取消
      </button>
      <button
        type="button"
        :disabled="(online === false) || saving"
        class="inline-flex items-center gap-1.5 rounded-[8px] bg-error px-3.5 py-1.5 text-xs font-semibold text-white transition-opacity hover:opacity-90 disabled:opacity-45"
        @click="confirmClear"
      >
        <Trash2 class="h-3.5 w-3.5" />
        确认彻底清除
      </button>
    </footer>
  </ModalDialog>
</template>
