<template>
  <main class="startup-page">

    <section class="welcome-content" aria-labelledby="welcome-title">
      <div class="welcome-mark" aria-hidden="true">
        <span class="mark-orbit mark-orbit-one"></span>
        <span class="mark-orbit mark-orbit-two"></span>
        <span class="mark-center">
          <i class="fa-solid fa-vault"></i>
        </span>
      </div>

      <p class="eyebrow">{{ t('startup.tagline') }}</p>
      <h1 id="welcome-title">{{ t('startup.welcome') }}</h1>
      <p class="welcome-description">{{ t('startup.description') }}</p>

      <div class="action-row">
        <button class="action-button action-button-primary" type="button" @click="emit('create')">
          <i class="fa-solid fa-plus" aria-hidden="true"></i>
          <span>{{ t('startup.create') }}</span>
        </button>
        <button class="action-button action-button-secondary" type="button" @click="emit('open')">
          <i class="fa-regular fa-folder-open" aria-hidden="true"></i>
          <span>{{ t('startup.open') }}</span>
        </button>
      </div>

      <div class="drop-zone" :class="{ 'drop-zone-active': isDragging }" aria-live="polite">
        <span class="drop-icon" aria-hidden="true">
          <i class="fa-solid fa-arrow-up-from-bracket"></i>
        </span>
        <div class="drop-copy">
          <p class="drop-title">{{ isDragging ? t('startup.dropActive') : t('startup.dropTitle') }}</p>
          <p class="drop-description">
            {{ droppedFileName ? t('startup.dropFile', { name: droppedFileName }) : t('startup.dropDescription') }}
          </p>
        </div>
        <span class="drop-hint">{{ t('startup.dropHint') }}</span>
      </div>
      <section class="recent" aria-labelledby="recent-title">
        <h2 id="recent-title"><i class="fa-solid fa-clock-rotate-left"></i> {{ t('startup.recent') }}</h2>
        <ul v-if="history.length" class="recent-list">
          <li v-for="path in history" :key="path">
            <button :title="path" @click="emit('open', path)">
              <i class="fa-solid fa-database"></i>
              <span><strong>{{ fileName(path) }}</strong><small>{{ path }}</small></span>
              <i class="fa-solid fa-chevron-right"></i>
            </button>
          </li>
        </ul>
        <p v-else class="recent-empty">{{ t('startup.noHistory') }}</p>
      </section>
    </section>

    <footer class="startup-footer">
      <nav class="footer-actions" :aria-label="t('startup.more')">
        <button class="footer-button" type="button" @click="emit('about')">
          <i class="fa-regular fa-circle-question" aria-hidden="true"></i>
          {{ t('common.about') }}
        </button>
        <span class="footer-divider" aria-hidden="true"></span>
        <button class="footer-button" type="button" @click="emit('settings')">
          <i class="fa-solid fa-gear" aria-hidden="true"></i>
          {{ t('common.settings') }}
        </button>
      </nav>
    </footer>
  </main>
</template>

<script lang="ts" setup>
import { useI18n } from 'vue-i18n';
import { onBeforeUnmount, onMounted, ref } from 'vue';
import { isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { UnlistenFn } from '@tauri-apps/api/event';
import { fileName } from '../store';

const { t } = useI18n();

defineProps<{ history: string[] }>();
const emit = defineEmits<{ open: [path?: string]; create: []; about: []; settings: [] }>();
const isDragging = ref(false);
const droppedFileName = ref('');

let unlistenDragDrop: UnlistenFn | undefined;
let isUnmounted = false;

onMounted(async () => {
  if (!isTauri()) return;

  try {
    const unlisten = await getCurrentWindow().onDragDropEvent(({ payload }) => {
      if (payload.type === 'enter') {
        isDragging.value = true;
        return;
      }

      if (payload.type === 'leave') {
        isDragging.value = false;
        return;
      }

      if (payload.type === 'drop') {
        isDragging.value = false;

        const path = payload.paths[0];
        if (!path) return;

        droppedFileName.value = path.split(/[\\/]/).pop() || path;
        emit('open', path);
      }
    });

    if (isUnmounted) {
      unlisten();
    } else {
      unlistenDragDrop = unlisten;
    }
  } catch (error) {
    console.error('Failed to register the database drop listener.', error);
  }
});

onBeforeUnmount(() => {
  isUnmounted = true;
  unlistenDragDrop?.();
});
</script>

<style scoped>
.startup-page {
  display: flex;
  box-sizing: border-box;
  width: 100%;
  height: 100vh;
  flex-direction: column;
  overflow-x: hidden;
  overflow-y: auto;
  padding: 40px 48px 20px;
  color: var(--ink);
  background: var(--page-bg);
  font-family: Inter, "PingFang SC", "Microsoft YaHei", sans-serif;
  position: fixed;
  top: 0;
  user-select: none;
  -webkit-user-select: none;
}

.startup-page::before,
.startup-page::after {
  position: absolute;
  z-index: 0;
  width: 230px;
  height: 230px;
  border: 1px solid rgba(100, 116, 189, 0.08);
  border-radius: 50%;
  content: "";
  pointer-events: none;
}

.startup-page::before {
  top: 104px;
  left: -174px;
  box-shadow: 0 0 0 34px rgba(100, 116, 189, 0.025), 0 0 0 68px rgba(100, 116, 189, 0.02);
}

.startup-page::after {
  right: -183px;
  bottom: 58px;
  width: 275px;
  height: 275px;
  box-shadow: 0 0 0 35px rgba(100, 116, 189, 0.025), 0 0 0 70px rgba(100, 116, 189, 0.02);
}

.startup-header,
.welcome-content,
.startup-footer {
  position: relative;
  z-index: 1;
}

.startup-header,
.startup-footer,
.brand-lockup,
.privacy-note,
.footer-actions,
.footer-button {
  display: flex;
  align-items: center;
}

.startup-header {
  justify-content: space-between;
}

.startup-footer {
  justify-content: flex-end;
}

.brand-lockup {
  gap: 10px;
}

.brand-icon {
  display: grid;
  width: 30px;
  height: 30px;
  place-items: center;
  border-radius: 10px;
  color: #fff;
  background: linear-gradient(145deg, #7685ef, #5364d6);
  box-shadow: 0 5px 12px rgba(75, 91, 204, 0.2);
  font-size: 14px;
}

.brand-name {
  color: #2e3853;
  font-size: 16px;
  font-weight: 700;
  letter-spacing: -0.035em;
}

.privacy-note {
  gap: 7px;
  color: #8c94a8;
  font-size: 11px;
}

.privacy-note i {
  color: #7ca18f;
  font-size: 10px;
}

.welcome-content {
  display: flex;
  width: min(100%, 490px);
  flex: 1;
  align-self: center;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 12px 0 18px;
  text-align: center;
}

.welcome-mark {
  position: relative;
  display: grid;
  width: 86px;
  height: 78px;
  margin-bottom: 17px;
  place-items: center;
}

.mark-orbit {
  position: absolute;
  border: 1px solid rgba(97, 113, 207, 0.16);
  border-radius: 50%;
}

.mark-orbit-one {
  width: 65px;
  height: 65px;
}

.mark-orbit-two {
  width: 84px;
  height: 52px;
  transform: rotate(-31deg);
}

.mark-center {
  display: grid;
  width: 48px;
  height: 48px;
  place-items: center;
  border: 1px solid rgba(255, 255, 255, 0.75);
  border-radius: 16px;
  color: #fff;
  background: linear-gradient(145deg, #8290f1, #596bde);
  box-shadow: 0 10px 22px rgba(84, 102, 211, 0.25), inset 0 1px 0 rgba(255, 255, 255, 0.35);
  font-size: 20px;
  transform: rotate(-7deg);
}

.mark-center i {
  transform: rotate(7deg);
}

.eyebrow {
  margin: 0 0 9px;
  color: #6574d4;
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.08em;
}

h1 {
  margin: 0;
  color: var(--ink);
  font-size: clamp(26px, 4vw, 32px);
  font-weight: 700;
  letter-spacing: -0.045em;
  line-height: 1.25;
}

.welcome-description {
  margin: 10px 0 26px;
  color: var(--muted);
  font-size: 13px;
  line-height: 1.7;
}

.action-row {
  display: flex;
  width: 100%;
  justify-content: center;
  gap: 12px;
}

.action-button {
  display: inline-flex;
  min-width: 168px;
  height: 46px;
  align-items: center;
  justify-content: center;
  gap: 9px;
  padding: 0 20px;
  border: 1px solid transparent;
  border-radius: 12px;
  cursor: pointer;
  font: inherit;
  font-size: 13px;
  font-weight: 600;
  transition: background-color 160ms ease, border-color 160ms ease, box-shadow 160ms ease, transform 160ms ease;
}

.action-button:hover {
  transform: translateY(-1px);
}

.action-button:active {
  transform: translateY(0);
}

.action-button:focus-visible,
.footer-button:focus-visible {
  outline: 3px solid rgba(88, 104, 220, 0.3);
  outline-offset: 3px;
}

.action-button-primary {
  color: #fff;
  background: linear-gradient(135deg, #6979e8, #5264d6);
  box-shadow: 0 8px 17px rgba(83, 100, 209, 0.23);
}

.action-button-primary:hover {
  background: linear-gradient(135deg, #7382eb, var(--accent-dark));
  box-shadow: 0 10px 21px rgba(83, 100, 209, 0.29);
}

.action-button-secondary {
  border-color: #e1e5f0;
  color: #49536c;
  background: rgba(255, 255, 255, 0.78);
  box-shadow: 0 4px 12px rgba(42, 55, 100, 0.04);
}

.action-button-secondary:hover {
  border-color: #cbd2eb;
  background: #fff;
  box-shadow: 0 7px 16px rgba(42, 55, 100, 0.08);
}

.action-button-secondary i {
  color: #6877d9;
}

.drop-zone {
  display: flex;
  box-sizing: border-box;
  width: 100%;
  min-height: 84px;
  align-items: center;
  gap: 14px;
  margin-top: 23px;
  padding: 15px 17px;
  border: 1px dashed #cbd2e7;
  border-radius: 14px;
  background: rgba(255, 255, 255, 0.46);
  text-align: left;
  transition: border-color 160ms ease, background-color 160ms ease, box-shadow 160ms ease;
}

.drop-zone-active {
  border-color: var(--accent);
  background: rgba(238, 241, 255, 0.88);
  box-shadow: 0 0 0 4px rgba(88, 104, 220, 0.09);
}

.drop-icon {
  display: grid;
  width: 40px;
  height: 40px;
  flex: 0 0 40px;
  place-items: center;
  border-radius: 12px;
  color: #6574d4;
  background: #edf0ff;
  font-size: 15px;
}

.drop-copy {
  min-width: 0;
  flex: 1;
}

.drop-title,
.drop-description {
  overflow: hidden;
  margin: 0;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.drop-title {
  color: #3b4560;
  font-size: 12px;
  font-weight: 600;
}

.drop-description {
  margin-top: 5px;
  color: #9199ac;
  font-size: 11px;
}

.drop-hint {
  flex: 0 0 auto;
  padding: 5px 8px;
  border-radius: 7px;
  color: #7581b9;
  background: #f0f2fb;
  font-size: 10px;
}

.startup-footer {
  min-height: 28px;
  border-top: 1px solid rgba(211, 216, 232, 0.58);
  padding-top: 13px;
}

.footer-caption {
  color: #a0a7b7;
  font-size: 10px;
  letter-spacing: 0.025em;
}

.footer-actions {
  gap: 13px;
}

.footer-button {
  gap: 6px;
  padding: 4px 0;
  border: 0;
  color: #7d869b;
  background: transparent;
  cursor: pointer;
  font: inherit;
  font-size: 11px;
  transition: color 150ms ease;
}

.footer-button:hover {
  color: #515fbb;
}

.footer-button i {
  font-size: 11px;
}

.footer-divider {
  width: 1px;
  height: 13px;
  background: #dce0eb;
}

@media (max-width: 600px) {
  .startup-page {
    min-height: 100%;
    padding: 40px 22px 17px;
  }

  .action-row {
    flex-direction: column;
  }

  .action-button {
    width: 100%;
  }

  .drop-zone {
    gap: 10px;
    padding: 13px 12px;
  }

  .drop-hint {
    display: none;
  }

  .footer-caption {
    display: none;
  }

  .startup-footer {
    justify-content: center;
  }
}

@media (prefers-reduced-motion: reduce) {
  *,
  *::before,
  *::after {
    scroll-behavior: auto !important;
    transition-duration: 0.01ms !important;
  }
}

.recent { width: 100%; margin: 18px 0 0; text-align: left; }
.recent h2 { display: flex; align-items: center; gap: 8px; color: var(--secondary); font-size: 12px; font-weight: 600; }
.recent-empty { margin: 7px 0 0 21px; font-size: 12px; color: var(--muted); }
.recent-list { margin: 7px 0 0; padding: 0; max-height: 108px; overflow: auto; }
.recent-list button { display: flex; width: 100%; align-items: center; gap: 12px; padding: 6px 10px; border-radius: 9px; color: var(--accent); text-align: left; }
.recent-list button:hover { background: var(--soft); }
.recent-list span { min-width: 0; flex: 1; }
.recent-list strong, .recent-list small { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.recent-list strong { font-size: 12px; font-weight: 600; color: var(--ink); }
.recent-list small { font-size: 10px; color: var(--muted); }
.recent-list .fa-chevron-right { font-size: 10px; color: var(--muted); }
html[data-theme=dark] .drop-zone, html[data-theme=dark] .action-button-secondary { background: var(--surface); color: var(--ink); border-color: var(--line); }
html[data-theme=dark] .drop-title { color: var(--ink); }
html[data-theme=dark] .drop-icon, html[data-theme=dark] .drop-hint { color: var(--accent); background: var(--soft); }
html[data-theme=dark] .eyebrow, html[data-theme=dark] .footer-button { color: var(--secondary); }
</style>
