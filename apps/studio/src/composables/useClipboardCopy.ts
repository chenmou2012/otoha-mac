/** 带短时视觉反馈与卸载自动清理定时器的剪贴板复制 composable。 */
import { onBeforeUnmount, ref } from "vue";

export interface ClipboardCopyOptions {
  durationMs?: number;
  onSuccess?: (message?: string) => void;
  onError?: (message: string) => void;
}

export function useClipboardCopy(options: ClipboardCopyOptions = {}) {
  const defaultDuration = options.durationMs ?? 1600;
  const copiedKey = ref<string | null>(null);
  let timer: ReturnType<typeof setTimeout> | null = null;

  function clearTimer() {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
  }

  function reset() {
    clearTimer();
    copiedKey.value = null;
  }

  function isCopied(key = "default"): boolean {
    return copiedKey.value === key;
  }

  async function copy(
    text: string,
    key = "default",
    callOpts?: {
      successMessage?: string;
      errorMessage?: string;
      durationMs?: number;
    },
  ): Promise<boolean> {
    try {
      await navigator.clipboard.writeText(text);
      copiedKey.value = key;
      clearTimer();
      const duration = callOpts?.durationMs ?? defaultDuration;
      timer = setTimeout(() => {
        if (copiedKey.value === key) copiedKey.value = null;
        timer = null;
      }, duration);
      if (callOpts?.successMessage !== undefined) {
        options.onSuccess?.(callOpts.successMessage);
      }
      return true;
    } catch {
      options.onError?.(callOpts?.errorMessage ?? "剪贴板写入失败");
      return false;
    }
  }

  onBeforeUnmount(clearTimer);

  return {
    copiedKey,
    isCopied,
    copy,
    reset,
  };
}
