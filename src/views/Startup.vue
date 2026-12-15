<template>
  <main class="startup-page" :style="{'padding-top': isWindows ? '24px' : '40px'}">
    <header class="startup-header">
      <div class="brand-lockup" aria-label="KeyBox">
        <span class="brand-icon" aria-hidden="true">
          <i class="fa-solid fa-key"></i>
        </span>
        <span class="brand-name">KeyBox</span>
      </div>

      <span class="privacy-note">
        <i class="fa-solid fa-lock" aria-hidden="true"></i>
        数据留在本地
      </span>
    </header>

    <section class="welcome-content" aria-labelledby="welcome-title">
      <div class="welcome-mark" aria-hidden="true">
        <span class="mark-orbit mark-orbit-one"></span>
        <span class="mark-orbit mark-orbit-two"></span>
        <span class="mark-center">
          <i class="fa-solid fa-vault"></i>
        </span>
      </div>

      <p class="eyebrow">安全，从井然有序开始</p>
      <h1 id="welcome-title">欢迎使用 KeyBox</h1>
      <p class="welcome-description">管理你的数据库与密钥，一切从这里开始。</p>

      <div class="action-row">
        <button class="action-button action-button-primary" type="button" @click="create">
          <i class="fa-solid fa-plus" aria-hidden="true"></i>
          <span>添加数据库</span>
        </button>
        <button class="action-button action-button-secondary" type="button" @click="open()">
          <i class="fa-regular fa-folder-open" aria-hidden="true"></i>
          <span>打开数据库</span>
        </button>
      </div>

      <div class="drop-zone" :class="{ 'drop-zone-active': isDragging }" aria-live="polite">
        <span class="drop-icon" aria-hidden="true">
          <i class="fa-solid fa-arrow-up-from-bracket"></i>
        </span>
        <div class="drop-copy">
          <p class="drop-title">{{ isDragging ? '松开以打开数据库' : '拖拽数据库文件到这里' }}</p>
          <p class="drop-description">
            {{ droppedFileName ? `已识别文件：${droppedFileName}` : '也可以使用上方按钮选择操作' }}
          </p>
        </div>
        <span class="drop-hint">拖放打开</span>
      </div>
    </section>

    <footer class="startup-footer">
      <nav class="footer-actions" aria-label="更多选项">
        <button class="footer-button" type="button" @click="about">
          <i class="fa-regular fa-circle-question" aria-hidden="true"></i>
          关于
        </button>
        <span class="footer-divider" aria-hidden="true"></span>
        <button class="footer-button" type="button" @click="settings">
          <i class="fa-solid fa-gear" aria-hidden="true"></i>
          设置
        </button>
      </nav>
    </footer>
  </main>
</template>

<script lang="ts" setup>
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { UnlistenFn } from '@tauri-apps/api/event';
import { platform } from '@tauri-apps/plugin-os';

const isWindows = computed(()=>{
  if(!isTauri()) return false;
  const os = platform()
  return os==='windows';
})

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
        // emit('open-database', path);
        open(path);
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

const open = (path: string | undefined)=>{
  if(!path){
    // TODO: Select
  }
}

const create = ()=>{

}

const about = ()=>{

}

const settings = ()=>{

}

onBeforeUnmount(() => {
  isUnmounted = true;
  unlistenDragDrop?.();
});
</script>

<style scoped>
.startup-page {
  --ink: #202943;
  --muted: #8089a0;
  --accent: #5868dc;
  --accent-dark: #4859ca;

  display: flex;
  box-sizing: border-box;
  width: 100%;
  height: 100vh;
  flex-direction: column;
  overflow: hidden;
  padding: 40px 48px 20px;
  color: var(--ink);
  background:
    radial-gradient(ellipse at 50% 46%, rgba(222, 228, 255, 0.72) 0, rgba(243, 245, 252, 0) 44%),
    linear-gradient(135deg, #f9faff 0%, #f4f6fb 54%, #f8f8fc 100%);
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
  color: #252e48;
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
    min-height: 500px;
    padding: 20px 22px 17px;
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
</style>
