<template>
  <TitleBar />
  <div :inert="!!dialog || busy">
    <Transition name="page" mode="out-in">
      <VaultView v-if="store.dbPath" @settings="show('settings')" @about="show('about')" @lock="lock" />
      <Startup v-else :history="store.history" @create="choose(true)" @open="choose(false, $event)"
        @settings="show('settings')" @about="show('about')" />
    </Transition>
  </div>

  <Transition name="modal">
    <Modal v-if="dialog" :key="dialog" :title="t(titles[dialog])" :icon="icons[dialog]" :busy="busy" @close="dismiss">
      <form v-if="dialog === 'create' || dialog === 'unlock'" novalidate @submit.prevent="authenticate">
        <div class="file-card">
          <i class="fa-regular fa-file-lines"></i>
          <div><strong>{{ fileName(path) }}</strong><small>{{ path }}</small></div>
        </div>
        <label for="master">{{ t('auth.master') }}</label>
        <PasswordInput id="master" v-model="password" data-focus :disabled="busy"
          :placeholder="dialog === 'create' ? t('auth.setMaster') : t('auth.enterMaster')" />
        <template v-if="dialog === 'create'">
          <label for="confirmation">{{ t('auth.confirm') }}</label>
          <PasswordInput id="confirmation" v-model="confirmation" :disabled="busy" :placeholder="t('auth.repeat')" />
          <p class="form-note">{{ t('auth.note') }}</p>
        </template>
        <p v-if="error" class="error-text" role="alert">{{ error }}</p>
        <div class="modal-actions">
          <button class="btn" type="button" :disabled="busy" @click="dismiss">{{ t('common.cancel') }}</button>
          <button class="btn primary" :disabled="busy">
            <i v-if="busy" class="fa-solid fa-circle-notch fa-spin"></i>
            {{ dialog === 'create' ? t('auth.create') : t('auth.unlock') }}
          </button>
        </div>
      </form>
      <template v-else-if="dialog === 'settings'">
        <fieldset class="theme-setting">
          <legend id="language-label">{{ t('settings.language') }}</legend>
          <SelectMenu v-model="locale" :options="languages" labelledby="language-label" />
        </fieldset>
        <fieldset class="theme-setting">
          <legend>{{ t('settings.theme') }}</legend>
          <div class="segments">
            <button v-for="option in themes" :key="option.value" :aria-pressed="store.theme === option.value"
              @click="store.theme = option.value"><i :class="option.icon"></i>{{ t('settings.' + option.value) }}</button>
          </div>
        </fieldset>
        <div class="setting-line">
          <div><strong id="auto-label">{{ t('settings.reopen') }}</strong><small>{{ t('settings.reopenHint') }}</small></div>
          <button class="switch" role="switch" aria-labelledby="auto-label" :aria-checked="store.autoOpen"
            @click="store.autoOpen = !store.autoOpen"><span></span></button>
        </div>
      </template>
      <div v-else-if="dialog === 'about'" class="about">
        <img src="/icon.png" alt="" width="68" height="68" />
        <h3>KeyBox</h3><span class="version">{{ t('about.version', { version }) }}</span>
        <p>{{ t('about.description') }}</p>
      </div>
      <template v-else>
        <p class="message" role="alert">{{ error }}</p>
        <div class="modal-actions"><button class="btn primary" @click="dismiss">{{ t('common.ok') }}</button></div>
      </template>
    </Modal>
  </Transition>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { listen } from '@tauri-apps/api/event';
import { open, save } from '@tauri-apps/plugin-dialog';
import { version } from '../package.json';
import Modal from './components/Modal.vue';
import PasswordInput from './components/PasswordInput.vue';
import SelectMenu from './components/SelectMenu.vue';
import TitleBar from './components/TitleBar.vue';
import Startup from './views/Startup.vue';
import VaultView from './views/Vault.vue';
import { fileName, useKeyBox } from './store';
import { languages, errorMessage } from './i18n';

const { t, locale } = useI18n({ useScope: 'global' });

const store = useKeyBox();
const titles = { create: 'auth.create', unlock: 'auth.unlock', settings: 'common.settings', about: 'about.title', error: 'common.failed' } as const;
const icons = { create: 'fa-solid fa-plus', unlock: 'fa-solid fa-lock', settings: 'fa-solid fa-gear', about: 'fa-solid fa-vault', error: 'fa-solid fa-circle-exclamation' };
type Dialog = keyof typeof titles;
const dialog = ref<Dialog | null>(null);
const busy = ref(false);
const path = ref('');
const password = ref('');
const confirmation = ref('');
const error = ref('');
const themes = [
  { value: 'auto', icon: 'fa-solid fa-circle-half-stroke' },
  { value: 'light', icon: 'fa-regular fa-sun' },
  { value: 'dark', icon: 'fa-regular fa-moon' },
] as const;
const media = window.matchMedia('(prefers-color-scheme: dark)');
function applyTheme() {
  document.documentElement.dataset.theme = store.theme === 'auto' ? (media.matches ? 'dark' : 'light') : store.theme;
}
watch(() => store.theme, applyTheme, { immediate: true });
media.addEventListener('change', applyTheme);
onBeforeUnmount(() => media.removeEventListener('change', applyTheme));

let unlistenMenu: (() => void) | undefined;
async function syncMenuLocale() {
  if (!isTauri()) return;
  try { await invoke('set_app_menu', { locale: locale.value }); } catch {}
}
watch(locale, syncMenuLocale, { immediate: true });
onBeforeUnmount(() => unlistenMenu?.());

function show(kind: Dialog) {
  if (!busy.value && !dialog.value) dialog.value = kind;
}
function dismiss() {
  if (busy.value) return;
  dialog.value = null;
  password.value = '';
  confirmation.value = '';
  error.value = '';
  path.value = '';
}
function report(reason: unknown) {
  error.value = errorMessage(reason);
  dialog.value = 'error';
}
async function choose(create: boolean, recentPath?: string) {
  if (busy.value || dialog.value || store.dbPath) return;
  if (!isTauri()) { report({ code: 'desktopOnly' }); return; }
  busy.value = true;
  try {
    const filters = [{ name: t('picker.sqlite'), extensions: ['sqlite', 'db', 'sqlite3'] }, { name: t('picker.all'), extensions: ['*'] }];
    const selected = recentPath ?? (create
      ? await save({ title: t('auth.create'), defaultPath: t('picker.defaultName'), filters })
      : await open({ title: t('picker.open'), multiple: false, directory: false, filters }));
    if (!selected) return;
    if (!create) await invoke('inspect_database', { path: selected });
    path.value = selected;
    dialog.value = create ? 'create' : 'unlock';
  } catch (reason) { report(reason); }
  finally { busy.value = false; }
}
async function authenticate() {
  if (busy.value) return;
  const create = dialog.value === 'create';
  if (!password.value) { error.value = t('errors.masterRequired'); return; }
  if (create && password.value !== confirmation.value) { error.value = t('errors.mismatch'); return; }
  busy.value = true;
  error.value = '';
  try {
    await store.unlock(path.value, password.value, create);
    busy.value = false;
    dismiss();
  } catch (reason) { error.value = errorMessage(reason); }
  finally { busy.value = false; }
}
async function lock() {
  if (busy.value) return;
  busy.value = true;
  try { await store.lock(); }
  catch (reason) { report(reason); }
  finally { busy.value = false; }
}
onMounted(async () => {
  if (!isTauri()) return;
  unlistenMenu = await listen<string>('menu', ({ payload }) => {
    if (payload === 'settings' || payload === 'about') show(payload);
  });
  busy.value = true;
  let last: string | undefined;
  try {
    await getCurrentWindow().show();
    await store.lock();
    last = await store.scanHistory();
  } catch (reason) { report(reason); }
  finally { busy.value = false; }
  if (last) await choose(false, last);
});
</script>
