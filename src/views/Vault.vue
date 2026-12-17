<template>
  <main class="vault-page">
    <div class="vault-shell" :inert="!!dialog || busy">
      <header class="vault-header">
        <span class="vault-mark"><i class="fa-solid fa-vault"></i></span>
        <div class="vault-title">
          <h1 :title="store.dbPath">{{ fileName(store.dbPath) }}</h1>
          <span><i class="fa-solid fa-lock-open"></i> {{ t('vault.unlocked') }}</span>
        </div>
        <button class="btn" @click="openChangePassword"><i class="fa-solid fa-key"></i> {{ t('vault.changePassword') }}</button>
        <button class="btn lock-button" @click="emit('lock')"><i class="fa-solid fa-lock"></i> {{ t('vault.lock') }}</button>
      </header>

      <div class="workspace">
        <aside class="index">
          <div class="index-heading"><h2>{{ t('vault.entries') }}</h2><span>{{ store.records.length }}</span>
            <button class="add" :aria-label="t('vault.add')" :title="t('vault.add')" @click="edit()"><i class="fa-solid fa-plus"></i></button>
          </div>
          <div class="search-box">
            <i class="fa-solid fa-magnifying-glass"></i>
            <input v-model="query" :placeholder="t('vault.search')" :aria-label="t('vault.search')" />
            <button v-if="query" :aria-label="t('vault.clear')" @click="query = ''"><i class="fa-solid fa-xmark"></i></button>
          </div>
          <ul class="record-list">
            <li v-for="item in filtered" :key="item.id">
              <button :class="{ selected: selected?.id === item.id }" :aria-pressed="selected?.id === item.id" @click="selectedId = item.id">
                <span class="initial">{{ initial(item) }}</span>
                <span class="record-caption"><strong>{{ recordName(item) }}</strong>
                  <small v-if="item.username || item.email">{{ item.username || item.email }}</small></span>
              </button>
            </li>
          </ul>
        </aside>

        <section class="detail" :aria-label="t('vault.details')">
          <template v-if="selected">
            <div class="detail-heading">
              <span class="tile"><i class="fa-solid fa-key"></i></span>
              <h2>{{ recordName(selected) }}</h2>
            </div>
            <dl class="detail-fields">
              <div v-if="selected.username">
                <dt>{{ t('entry.username') }}</dt>
                <dd class="record-value">
                  <span>{{ selected.username }}</span>
                  <button class="icon-button" :aria-label="t('vault.copyUsername')" :title="t('vault.copyUsername')" @click="copyText(selected.username, 'username')">
                    <i :class="copiedField === 'username' ? 'fa-solid fa-check' : 'fa-regular fa-copy'"></i>
                  </button>
                </dd>
              </div>
              <div v-if="selected.email">
                <dt>{{ t('entry.email') }}</dt>
                <dd class="record-value">
                  <span>{{ selected.email }}</span>
                  <button class="icon-button" :aria-label="t('vault.copyEmail')" :title="t('vault.copyEmail')" @click="copyText(selected.email, 'email')">
                    <i :class="copiedField === 'email' ? 'fa-solid fa-check' : 'fa-regular fa-copy'"></i>
                  </button>
                </dd>
              </div>
              <div>
                <dt>{{ t('entry.password') }}</dt>
                <dd class="secret">
                  <span>{{ revealed === null ? '••••••••' : revealed }}</span>
                  <div style="display: flex; gap: 4px;">
                    <button class="icon-button" :aria-label="revealed === null ? t('common.showPassword') : t('common.hidePassword')" :title="revealed === null ? t('common.showPassword') : t('common.hidePassword')" @click="toggleSecret">
                      <i :class="revealed === null ? 'fa-regular fa-eye' : 'fa-regular fa-eye-slash'"></i>
                    </button>
                    <button class="icon-button" :aria-label="t('vault.copyPassword')" :title="t('vault.copyPassword')" @click="copyPassword">
                      <i :class="copiedField === 'password' ? 'fa-solid fa-check' : 'fa-regular fa-copy'"></i>
                    </button>
                  </div>
                </dd>
              </div>
            </dl>
            <div class="detail-actions">
              <button class="btn" @click="edit(selected)"><i class="fa-solid fa-pen"></i> {{ t('vault.edit') }}</button>
              <button class="icon-button delete-button" :aria-label="t('vault.delete')" :title="t('vault.delete')" @click="askDelete"><i class="fa-regular fa-trash-can"></i></button>
            </div>
          </template>
          <div v-else class="empty-state">
            <span class="empty-icon"><i :class="query ? 'fa-solid fa-magnifying-glass' : 'fa-solid fa-key'"></i></span>
            <h2>{{ query ? t('vault.noResults') : t('vault.empty') }}</h2>
            <p>{{ query ? t('vault.searchHint') : t('vault.emptyHint') }}</p>
            <button class="btn primary" @click="query ? query = '' : edit()">{{ query ? t('vault.clear') : t('vault.add') }}</button>
          </div>
        </section>
      </div>
      <footer class="vault-footer">
        <button @click="emit('about')"><i class="fa-regular fa-circle-question"></i> {{ t('common.about') }}</button>
        <span></span><button @click="emit('settings')"><i class="fa-solid fa-gear"></i> {{ t('common.settings') }}</button>
      </footer>
    </div>

    <Transition name="modal">
      <Modal v-if="dialog" :title="dialogTitle" :icon="dialogIcon" :busy="busy" @close="dismiss">
        <form v-if="dialog === 'edit'" novalidate @submit.prevent="save">
          <label for="entry-name">{{ t('entry.name') }} <small>{{ t('entry.required') }}</small></label>
          <input id="entry-name" data-focus v-model="fields.name" :placeholder="t('entry.nameHint')" autocomplete="off" required />

          <div v-if="!showUsername && !showEmail" class="add-field-row">
            <button class="btn add-field-button" type="button" @click="showUsername = true">
              <i class="fa-solid fa-plus"></i> {{ t('entry.addUsername') }}
            </button>
            <button class="btn add-field-button" type="button" @click="showEmail = true">
              <i class="fa-solid fa-plus"></i> {{ t('entry.addEmail') }}
            </button>
          </div>
          <template v-else>
            <template v-if="showUsername">
              <label for="entry-user">{{ t('entry.username') }}</label>
              <input id="entry-user" v-model="fields.username" autocomplete="off" />
            </template>
            <button v-else class="btn add-field-button" type="button" @click="showUsername = true">
              <i class="fa-solid fa-plus"></i> {{ t('entry.addUsername') }}
            </button>

            <template v-if="showEmail">
              <label for="entry-email">{{ t('entry.email') }}</label>
              <input id="entry-email" v-model="fields.email" autocomplete="off" />
            </template>
            <button v-else class="btn add-field-button" type="button" @click="showEmail = true">
              <i class="fa-solid fa-plus"></i> {{ t('entry.addEmail') }}
            </button>
          </template>

          <label for="entry-pass">{{ t('entry.password') }} <small>{{ t('entry.required') }}</small></label>
          <PasswordInput id="entry-pass" v-model="fields.password" required />
          <p v-if="error" class="error-text" role="alert">{{ error }}</p>
          <div class="modal-actions">
            <button class="btn" type="button" :disabled="busy" @click="dismiss">{{ t('common.cancel') }}</button>
            <button class="btn primary" :disabled="busy">{{ t('entry.save') }}</button>
          </div>
        </form>
        <template v-else-if="dialog === 'delete' && selected">
          <p class="message">{{ t('entry.deleteConfirm', { name: recordName(selected) }) }}</p>
          <p v-if="error" class="error-text" role="alert">{{ error }}</p>
          <div class="modal-actions">
            <button class="btn" data-focus :disabled="busy" @click="dismiss">{{ t('common.cancel') }}</button>
            <button class="btn danger" :disabled="busy" @click="remove">{{ t('vault.delete') }}</button>
          </div>
        </template>
        <form v-else-if="dialog === 'password'" novalidate @submit.prevent="changePassword">
          <label for="current-master">{{ t('change.current') }}</label>
          <PasswordInput id="current-master" v-model="currentPassword" data-focus :disabled="busy" :placeholder="t('change.currentHint')" />
          <label for="new-master">{{ t('change.new') }}</label>
          <PasswordInput id="new-master" v-model="newPassword" :disabled="busy" :placeholder="t('change.newHint')" />
          <label for="confirm-master">{{ t('change.confirm') }}</label>
          <PasswordInput id="confirm-master" v-model="confirmPassword" :disabled="busy" :placeholder="t('change.confirmHint')" />
          <p class="form-note">{{ t('change.note') }}</p>
          <p v-if="error" class="error-text" role="alert">{{ error }}</p>
          <div class="modal-actions">
            <button class="btn" type="button" :disabled="busy" @click="dismiss">{{ t('common.cancel') }}</button>
            <button class="btn primary" :disabled="busy">{{ t('change.save') }}</button>
          </div>
        </form>
        <template v-else>
          <p class="message" role="alert">{{ error }}</p>
          <div class="modal-actions"><button class="btn primary" @click="dismiss">{{ t('common.ok') }}</button></div>
        </template>
      </Modal>
    </Transition>
  </main>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { computed, ref, watch } from 'vue';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import Modal from '../components/Modal.vue';
import PasswordInput from '../components/PasswordInput.vue';
import { fileName, useKeyBox, type RecordFields, type RecordSummary } from '../store';
import { errorMessage } from '../i18n';

const { t } = useI18n();
const emit = defineEmits<{ lock: []; about: []; settings: [] }>();
const store = useKeyBox();
const query = ref('');
const filtered = computed(() => {
  const term = query.value.trim().toLocaleLowerCase();
  return store.records.filter(r => [r.name, r.username, r.email].some(value => value.toLocaleLowerCase().includes(term)));
});
const selectedId = ref('');
const selected = computed(() => filtered.value.find(r => r.id === selectedId.value) || filtered.value[0]);
function recordName(record: RecordSummary) {
  return record.name || record.username || record.email || t('entry.untitled');
}
const initial = (item: RecordSummary) => Array.from(recordName(item))[0].toLocaleUpperCase();
const revealed = ref<string | null>(null);
watch(selected, () => { revealed.value = null; }, { flush: 'sync' });
const copiedField = ref<string | null>(null);
let copyTimeout: number | null = null;

async function copyText(text: string, fieldKey: string) {
  if (!text) return;
  try {
    await writeText(text);
    copiedField.value = fieldKey;
    if (copyTimeout) clearTimeout(copyTimeout);
    copyTimeout = window.setTimeout(() => {
      if (copiedField.value === fieldKey) {
        copiedField.value = null;
      }
    }, 1500);
  } catch (reason) {
    report(reason);
  }
}

async function copyPassword() {
  const item = selected.value;
  if (!item || busy.value) return;
  busy.value = true;
  try {
    const pwd = revealed.value !== null ? revealed.value : await store.readPassword(item);
    await copyText(pwd, 'password');
  } catch (reason) {
    report(reason);
  } finally {
    busy.value = false;
  }
}
const dialog = ref<'edit' | 'delete' | 'password' | 'error' | null>(null);
const editing = ref<RecordSummary>();
const busy = ref(false);
const error = ref('');
const blank = (): RecordFields => ({ name: '', username: '', email: '', password: '' });
const fields = ref(blank());
const showUsername = ref(false);
const showEmail = ref(false);
const currentPassword = ref('');
const newPassword = ref('');
const confirmPassword = ref('');
const dialogTitle = computed(() => dialog.value === 'edit' ? (editing.value ? t('entry.edit') : t('vault.add'))
  : dialog.value === 'delete' ? t('vault.delete') : dialog.value === 'password' ? t('change.title') : t('common.failed'));
const dialogIcon = computed(() => dialog.value === 'edit' ? 'fa-solid fa-pen' : dialog.value === 'delete' ? 'fa-regular fa-trash-can'
  : dialog.value === 'password' ? 'fa-solid fa-key' : 'fa-solid fa-circle-exclamation');
function dismiss() {
  if (busy.value) return;
  dialog.value = null;
  fields.value = blank();
  editing.value = undefined;
  showUsername.value = false;
  showEmail.value = false;
  currentPassword.value = '';
  newPassword.value = '';
  confirmPassword.value = '';
  error.value = '';
}
function report(reason: unknown) { error.value = errorMessage(reason); dialog.value = 'error'; }

async function toggleSecret() {
  if (revealed.value !== null) { revealed.value = null; return; }
  const item = selected.value;
  if (!item || busy.value) return;
  busy.value = true;
  try { revealed.value = await store.readPassword(item); }
  catch (reason) { report(reason); }
  finally { busy.value = false; }
}
async function edit(item?: RecordSummary) {
  if (busy.value) return;
  busy.value = true;
  revealed.value = null;
  try {
    fields.value = item ? { name: item.name, username: item.username, email: item.email, password: await store.readPassword(item) } : blank();
    editing.value = item;
    showUsername.value = !!fields.value.username;
    showEmail.value = !!fields.value.email;
    dialog.value = 'edit';
  } catch (reason) { report(reason); }
  finally { busy.value = false; }
}
async function save() {
  if (busy.value) return;
  const name = fields.value.name.trim();
  if (!name) { error.value = t('errors.nameRequired'); return; }
  if (!fields.value.password) { error.value = t('errors.passwordRequired'); return; }
  busy.value = true;
  try {
    selectedId.value = await store.saveRecord({ ...fields.value, name }, editing.value);
    if (!filtered.value.some(r => r.id === selectedId.value)) query.value = '';
    busy.value = false;
    dismiss();
  } catch (reason) { error.value = errorMessage(reason); }
  finally { busy.value = false; }
}
function openChangePassword() {
  if (busy.value || dialog.value) return;
  revealed.value = null;
  currentPassword.value = '';
  newPassword.value = '';
  confirmPassword.value = '';
  error.value = '';
  dialog.value = 'password';
}
async function changePassword() {
  if (busy.value) return;
  if (!currentPassword.value) { error.value = t('errors.currentRequired'); return; }
  if (!newPassword.value) { error.value = t('errors.newRequired'); return; }
  if (newPassword.value !== confirmPassword.value) { error.value = t('errors.newMismatch'); return; }
  busy.value = true;
  error.value = '';
  try {
    await store.changeMasterPassword(currentPassword.value, newPassword.value);
    busy.value = false;
    dismiss();
  } catch (reason) { error.value = errorMessage(reason); }
  finally { busy.value = false; }
}
function askDelete() { revealed.value = null; dialog.value = 'delete'; }
async function remove() {
  if (!selected.value || busy.value) return;
  busy.value = true;
  try {
    await store.deleteRecord(selected.value);
    busy.value = false;
    dismiss();
  } catch (reason) { error.value = errorMessage(reason); }
  finally { busy.value = false; }
}
</script>
