<script setup lang="ts">
/** 隐私模式（ZDR）、本地习惯学习、前文语境消歧与清除确认弹窗（Magpie SettingsGroup + SettingsCard 风格）。 */
import { computed, ref } from "vue";
import { Brain, EyeOff, MessageSquareText, Trash2 } from "lucide-vue-next";
import ClearLearningModal from "../ui/ClearLearningModal.vue";
import SettingsCard from "../ui/SettingsCard.vue";
import SettingsGroup from "../ui/SettingsGroup.vue";
import StatusBadge from "../ui/StatusBadge.vue";
import ToggleSwitch from "../ui/ToggleSwitch.vue";
import AppModeSection from "./AppModeSection.vue";
import { formatBytes } from "../../utils/format";
import { isWindowsPlatform } from "../../utils/platform";
import type {
  AppModeEntry,
  LearningStatus,
  RuntimeConfig,
  RuntimeConfigPatch,
} from "../../types/runtime";

const props = defineProps<{
  config: RuntimeConfig;
  learningStatus?: LearningStatus | null;
  appModes?: AppModeEntry[];
  loadingAppModes?: boolean;
  saving: boolean;
  online: boolean;
}>();

const emit = defineEmits<{
  (e: "patch-config", patch: RuntimeConfigPatch): void;
  (e: "clear-learning", includeStats: boolean): void;
  (e: "open-learned-tab"): void;
  (e: "refresh-app-modes"): void;
  (e: "set-app-mode", app: string, mode: "auto" | "zh" | "en"): void;
  (e: "reset-app-mode", app?: string): void;
}>();

const clearModalOpen = ref(false);

const learningSummaryText = computed(() => {
  if (props.config.privacy_mode) {
    return "当前已由隐私模式暂停，退出隐私模式后自动恢复既有学习记录";
  }
  const st = props.learningStatus;
  if (!st || !st.db_exists) {
    return isWindowsPlatform
      ? "本机尚无自动学习库，首次发生选词偏好或造词后将按需创建于当前用户私有目录"
      : "本机尚无自动学习库，首次发生选词偏好或造词后将按需创建（0600 权限）";
  }
  return `已生效 ${st.active_count.toLocaleString()} 条 · 待确认观察态 ${st.observing_count.toLocaleString()} 条 · 占用 ${formatBytes(st.db_bytes)}`;
});

function openClearModal() {
  clearModalOpen.value = true;
}

function confirmClearLearning(includeStats: boolean) {
  emit("clear-learning", includeStats);
}
</script>

<template>
  <SettingsGroup title="隐私模式与习惯学习">
    <template #actions>
      <StatusBadge v-if="config.privacy_mode" tone="primary" dot>
        严格无痕（ZDR）
      </StatusBadge>
    </template>

    <SettingsCard
      title="隐私模式（严格无痕 ZDR）"
      description="开启后正常使用中文神经网络输入，但不读不写本地习惯库、暂停统计采集并绕过跨会话缓存；关闭后恢复既有学习记录"
      :icon="EyeOff"
      :tone="config.privacy_mode ? 'primary' : 'default'"
    >
      <template #action>
        <ToggleSwitch
          :model-value="config.privacy_mode"
          :disabled="!online || saving"
          label="隐私模式（严格无痕 ZDR）"
          @update:model-value="(v) => emit('patch-config', { privacy_mode: v })"
        />
      </template>
    </SettingsCard>

    <SettingsCard
      title="本地用户输入习惯学习"
      :icon="Brain"
    >
      <template #description>
        <div>
          仅在模型出错时学习词库外新词（2 次确认生效）与冷门专名（3 次确认生效），不收录单字与常见词，连续犯错自动遗忘（绝不联网）
        </div>
        <div class="mt-1 flex flex-wrap items-center gap-2 text-[11.5px] text-text-secondary">
          <span>{{ learningSummaryText }}</span>
          <StatusBadge v-if="config.privacy_mode" tone="neutral">已由隐私模式暂停</StatusBadge>
        </div>
      </template>
      <template #action>
        <ToggleSwitch
          :model-value="config.learning_enabled"
          :disabled="!online || saving || config.privacy_mode"
          label="本地用户输入习惯学习"
          @update:model-value="(v) => emit('patch-config', { learning_enabled: v })"
        />
      </template>
    </SettingsCard>

    <SettingsCard
      title="模型前文语境消歧"
      :icon="MessageSquareText"
    >
      <template #description>
        <div class="flex flex-wrap items-center gap-2">
          <span>结合当前窗口最近上屏或光标左侧前文辅助同音词消歧（仅驻留内存，关闭后退回零前文单句解码）</span>
          <StatusBadge v-if="config.privacy_mode" tone="neutral">已由隐私模式暂停</StatusBadge>
        </div>
      </template>
      <template #action>
        <ToggleSwitch
          :model-value="config.context_disambiguation_enabled ?? true"
          :disabled="!online || saving || config.privacy_mode"
          label="模型前文语境消歧"
          @update:model-value="(v) => emit('patch-config', { context_disambiguation_enabled: v })"
        />
      </template>
    </SettingsCard>

    <div class="panel-surface overflow-hidden">
      <AppModeSection
        :config="config"
        :app-modes="appModes"
        :loading-app-modes="loadingAppModes"
        :saving="saving"
        :online="online"
        @patch-config="(p) => emit('patch-config', p)"
        @refresh-app-modes="emit('refresh-app-modes')"
        @set-app-mode="(a, m) => emit('set-app-mode', a, m)"
        @reset-app-mode="(a) => emit('reset-app-mode', a)"
      />
    </div>

    <SettingsCard
      title="清除全部个人学习记录"
      description="物理删除自动学习数据库及 WAL 附属文件并清零内存缓存；您手动维护的自定义短语与手动固定应用偏好不会受影响"
      :icon="Trash2"
      tone="danger"
    >
      <template #action>
        <button
          type="button"
          class="otoha-btn-secondary px-3 py-1.5 text-xs"
          @click="emit('open-learned-tab')"
        >
          管理已学词条
        </button>
        <button
          type="button"
          :disabled="!online || saving"
          class="inline-flex items-center gap-1.5 rounded-[8px] border border-error/40 bg-error-bg px-3 py-1.5 text-xs font-semibold text-error transition-colors hover:bg-error/20 disabled:opacity-45"
          @click="openClearModal"
        >
          <Trash2 class="h-3.5 w-3.5" />
          清除全部学习记录
        </button>
      </template>
    </SettingsCard>
  </SettingsGroup>

  <ClearLearningModal
    :open="clearModalOpen"
    :saving="saving"
    :online="online"
    @close="clearModalOpen = false"
    @confirm="confirmClearLearning"
  />
</template>
