<template>
  <div class="title-bar" data-tauri-drag-region>
    <div v-if="isWindows" class="window-buttons">
      <button :aria-label="t('window.minimize')" @click="win?.minimize()"><i class="fa-solid fa-minus"></i></button>
      <button :aria-label="maximized ? t('window.restore') : t('window.maximize')" @click="win?.toggleMaximize()">
        <i :class="maximized ? 'fa-regular fa-window-restore' : 'fa-regular fa-square'"></i>
      </button>
      <button class="window-close" :aria-label="t('window.close')" @click="win?.close()"><i class="fa-solid fa-xmark"></i></button>
    </div>
  </div>
</template>
<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { platform } from '@tauri-apps/plugin-os';
import { onMounted, onBeforeUnmount, ref } from 'vue';

const { t } = useI18n();
const isWindows = isTauri() && platform() === 'windows';
const win = isWindows ? getCurrentWindow() : null;
const maximized = ref(false);
let disposed = false;
let unlisten: (() => void) | undefined;
async function sync() { if (win) maximized.value = await win.isMaximized(); }
onMounted(async () => {
  if (!win) return;
  unlisten = await win.onResized(sync);
  if (disposed) unlisten(); else await sync();
});
onBeforeUnmount(() => { disposed = true; unlisten?.(); });
</script>
<style scoped>
.title-bar { position: fixed; inset: 0 0 auto; height: 34px; z-index: 100; }
.window-buttons { display: flex; justify-content: flex-end; width: max-content; margin-left: auto; height: 32px; }
.window-buttons button { width: 45px; font-size: 12px; }
.window-buttons button:hover { background: var(--soft); }
.window-buttons .window-close:hover { background: #c83946; color: white; }
</style>
