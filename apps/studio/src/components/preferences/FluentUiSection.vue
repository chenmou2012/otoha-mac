<script setup lang="ts">
/** Linux Fcitx5 流畅动效候选框（fcitx5-otoha-ui）设置分区：通过 studio_ui.json 与插件热同步。 */
import { Droplet, Palette, Sparkles, Type, Wind } from "lucide-vue-next";
import {
  FLUENT_FONT_SIZE_STEP,
  MAX_FLUENT_FONT_SIZE,
  MIN_FLUENT_FONT_SIZE,
} from "../../composables/useDashboardLayout";
import SegmentedControl from "../ui/SegmentedControl.vue";
import SettingsCard from "../ui/SettingsCard.vue";
import SettingsGroup from "../ui/SettingsGroup.vue";
import ToggleSwitch from "../ui/ToggleSwitch.vue";

export type FluentUiThemeMode = "auto" | "dark" | "light";
export type FluentUiPalette = "otoha" | "sakura";

defineProps<{
  enabled: boolean;
  themeMode: FluentUiThemeMode;
  palette: FluentUiPalette;
  fontSize: number;
  reducedMotion: boolean;
  saving: boolean;
}>();

const emit = defineEmits<{
  (
    e: "update",
    patch: {
      enabled?: boolean;
      themeMode?: FluentUiThemeMode;
      palette?: FluentUiPalette;
      fontSize?: number;
      reducedMotion?: boolean;
    },
  ): void;
}>();

const THEME_OPTIONS: { value: FluentUiThemeMode; label: string }[] = [
  { value: "auto", label: "跟随 Studio" },
  { value: "dark", label: "深色" },
  { value: "light", label: "浅色" },
];

const PALETTE_OPTIONS: { value: FluentUiPalette; label: string; dot: string }[] = [
  { value: "otoha", label: "音羽青蓝", dot: "#24c4b6" },
  { value: "sakura", label: "朦胧微樱", dot: "#e6a4b5" },
];
</script>

<template>
  <SettingsGroup
    title="流畅动效候选框（Fluent 2）"
    description="由纯 Rust 动效渲染器（otoha-ui-renderer）驱动，支持 macOS 与 Linux（KDE Wayland / X11）；关闭后即时回退经典静态 UI"
  >
    <SettingsCard
      title="启用 Fluent 2 流畅候选框"
      description="关闭后立即切回经典静态候选窗，无需重启输入法"
      :icon="Sparkles"
    >
      <template #action>
        <ToggleSwitch
          :model-value="enabled"
          :disabled="saving"
          label="启用 Fluent 2 流畅候选框"
          @update:model-value="(v) => emit('update', { enabled: v })"
        />
      </template>
    </SettingsCard>

    <template v-if="enabled">
      <SettingsCard
        title="候选框配色"
        description="默认自动跟随 Otoha Studio 当前深浅主题（96% 不透明 Mica 材质）"
        :icon="Palette"
      >
        <template #action>
          <SegmentedControl
            :model-value="themeMode"
            :options="THEME_OPTIONS"
            :disabled="saving"
            @update:model-value="(v) => emit('update', { themeMode: v })"
          />
        </template>
      </SettingsCard>

      <SettingsCard
        title="候选框色调"
        description="仅调整桌面输入法候选框风格（夜樱 / 雾樱自动随明暗切换），不影响 Otoha Studio 界面配色"
        :icon="Droplet"
      >
        <template #action>
          <SegmentedControl
            :model-value="palette"
            :options="PALETTE_OPTIONS"
            :disabled="saving"
            @update:model-value="(v) => emit('update', { palette: v })"
          />
        </template>
      </SettingsCard>

      <SettingsCard
        title="候选框字号"
        description="逻辑像素字号，在分数缩放显示器下自动按物理分辨率高清光栅化"
        :icon="Type"
      >
        <template #action>
          <div class="flex w-44 items-center gap-3">
            <input
              :value="fontSize"
              type="range"
              :min="MIN_FLUENT_FONT_SIZE"
              :max="MAX_FLUENT_FONT_SIZE"
              :step="FLUENT_FONT_SIZE_STEP"
              :disabled="saving"
              class="otoha-range flex-1"
              @change="
                (ev) =>
                  emit('update', {
                    fontSize: Number((ev.target as HTMLInputElement).value),
                  })
              "
            />
            <span class="mono-num w-14 text-right text-xs font-semibold text-text">
              {{ Number.isInteger(fontSize) ? fontSize : fontSize.toFixed(1) }} px
            </span>
          </div>
        </template>
      </SettingsCard>

      <SettingsCard
        title="减弱候选框动态效果"
        description="关闭呼出上浮、焦点胶囊滑动与 Tab 差异字微动效，保留高精 Mica 材质并瞬切落位"
        :icon="Wind"
      >
        <template #action>
          <ToggleSwitch
            :model-value="reducedMotion"
            :disabled="saving"
            label="减弱候选框动态效果"
            @update:model-value="(v) => emit('update', { reducedMotion: v })"
          />
        </template>
      </SettingsCard>
    </template>
  </SettingsGroup>
</template>
