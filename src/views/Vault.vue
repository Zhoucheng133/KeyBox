<template>
  <main class="vault-page">
    <div class="vault-shell" :inert="!!dialog || busy">
      <header class="vault-header">
        <span class="vault-mark"><i class="fa-solid fa-vault"></i></span>
        <div class="vault-title">
          <h1 :title="store.dbPath">{{ fileName(store.dbPath) }}</h1>
          <span><i class="fa-solid fa-lock-open"></i> 已解锁</span>
        </div>
        <button class="btn" @click="openChangePassword"><i class="fa-solid fa-key"></i> 修改密码</button>
        <button class="btn lock-button" @click="emit('lock')"><i class="fa-solid fa-lock"></i> 锁定</button>
      </header>

      <div class="workspace">
        <aside class="index">
          <div class="index-heading"><h2>密码记录</h2><span>{{ store.records.length }}</span>
            <button class="add" aria-label="添加记录" title="添加记录" @click="edit()"><i class="fa-solid fa-plus"></i></button>
          </div>
          <div class="search-box">
            <i class="fa-solid fa-magnifying-glass"></i>
            <input v-model="query" placeholder="搜索名称、用户名或邮箱" aria-label="搜索名称、用户名或邮箱" />
            <button v-if="query" aria-label="清空搜索" @click="query = ''"><i class="fa-solid fa-xmark"></i></button>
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

        <section class="detail" aria-label="记录详情">
          <template v-if="selected">
            <div class="detail-heading">
              <span class="tile"><i class="fa-solid fa-key"></i></span>
              <h2>{{ recordName(selected) }}</h2>
            </div>
            <dl class="detail-fields">
              <div v-if="selected.username">
                <dt>用户名</dt>
                <dd class="record-value">
                  <span>{{ selected.username }}</span>
                  <button class="icon-button" aria-label="复制用户名" title="复制用户名" @click="copyText(selected.username, 'username')">
                    <i :class="copiedField === 'username' ? 'fa-solid fa-check' : 'fa-regular fa-copy'"></i>
                  </button>
                </dd>
              </div>
              <div v-if="selected.email">
                <dt>电子邮箱</dt>
                <dd class="record-value">
                  <span>{{ selected.email }}</span>
                  <button class="icon-button" aria-label="复制电子邮箱" title="复制电子邮箱" @click="copyText(selected.email, 'email')">
                    <i :class="copiedField === 'email' ? 'fa-solid fa-check' : 'fa-regular fa-copy'"></i>
                  </button>
                </dd>
              </div>
              <div>
                <dt>密码</dt>
                <dd class="secret">
                  <span>{{ revealed === null ? '••••••••' : revealed }}</span>
                  <div style="display: flex; gap: 4px;">
                    <button class="icon-button" :aria-label="revealed === null ? '显示密码' : '隐藏密码'" :title="revealed === null ? '显示密码' : '隐藏密码'" @click="toggleSecret">
                      <i :class="revealed === null ? 'fa-regular fa-eye' : 'fa-regular fa-eye-slash'"></i>
                    </button>
                    <button class="icon-button" aria-label="复制密码" title="复制密码" @click="copyPassword">
                      <i :class="copiedField === 'password' ? 'fa-solid fa-check' : 'fa-regular fa-copy'"></i>
                    </button>
                  </div>
                </dd>
              </div>
            </dl>
            <div class="detail-actions">
              <button class="btn" @click="edit(selected)"><i class="fa-solid fa-pen"></i> 编辑</button>
              <button class="icon-button delete-button" aria-label="删除记录" title="删除记录" @click="askDelete"><i class="fa-regular fa-trash-can"></i></button>
            </div>
          </template>
          <div v-else class="empty-state">
            <span class="empty-icon"><i :class="query ? 'fa-solid fa-magnifying-glass' : 'fa-solid fa-key'"></i></span>
            <h2>{{ query ? '没有匹配的记录' : '还没有密码记录' }}</h2>
            <p>{{ query ? '试试其他名称、用户名或邮箱。' : '在这个密码库中保存你的第一条记录。' }}</p>
            <button class="btn primary" @click="query ? query = '' : edit()">{{ query ? '清空搜索' : '添加记录' }}</button>
          </div>
        </section>
      </div>
      <footer class="vault-footer">
        <button @click="emit('about')"><i class="fa-regular fa-circle-question"></i> 关于</button>
        <span></span><button @click="emit('settings')"><i class="fa-solid fa-gear"></i> 设置</button>
      </footer>
    </div>

    <Transition name="modal">
      <Modal v-if="dialog" :title="dialogTitle" :icon="dialogIcon" :busy="busy" @close="dismiss">
        <form v-if="dialog === 'edit'" novalidate @submit.prevent="save">
          <label for="entry-name">名称</label>
          <input id="entry-name" data-focus v-model="fields.name" placeholder="例如：工作邮箱" autocomplete="off" />
          <div class="form-pair">
            <div><label for="entry-user">用户名</label><input id="entry-user" v-model="fields.username" autocomplete="off" /></div>
            <div><label for="entry-email">电子邮箱</label><input id="entry-email" v-model="fields.email" autocomplete="off" /></div>
          </div>
          <label for="entry-pass">密码 <small>必填</small></label>
          <PasswordInput id="entry-pass" v-model="fields.password" required />
          <p v-if="error" class="error-text" role="alert">{{ error }}</p>
          <div class="modal-actions">
            <button class="btn" type="button" :disabled="busy" @click="dismiss">取消</button>
            <button class="btn primary" :disabled="busy">保存记录</button>
          </div>
        </form>
        <template v-else-if="dialog === 'delete' && selected">
          <p class="message">确定删除「{{ recordName(selected) }}」？删除后无法恢复这条记录。</p>
          <p v-if="error" class="error-text" role="alert">{{ error }}</p>
          <div class="modal-actions">
            <button class="btn" data-focus :disabled="busy" @click="dismiss">取消</button>
            <button class="btn danger" :disabled="busy" @click="remove">删除记录</button>
          </div>
        </template>
        <form v-else-if="dialog === 'password'" novalidate @submit.prevent="changePassword">
          <label for="current-master">原主密码</label>
          <PasswordInput id="current-master" v-model="currentPassword" data-focus :disabled="busy" placeholder="输入当前主密码" />
          <label for="new-master">新主密码</label>
          <PasswordInput id="new-master" v-model="newPassword" :disabled="busy" placeholder="输入新主密码" />
          <label for="confirm-master">重复新主密码</label>
          <PasswordInput id="confirm-master" v-model="confirmPassword" :disabled="busy" placeholder="再次输入新主密码" />
          <p class="form-note">主密码遗忘后无法恢复，请妥善保管。修改后当前会话仍然有效。</p>
          <p v-if="error" class="error-text" role="alert">{{ error }}</p>
          <div class="modal-actions">
            <button class="btn" type="button" :disabled="busy" @click="dismiss">取消</button>
            <button class="btn primary" :disabled="busy">确认修改</button>
          </div>
        </form>
        <template v-else>
          <p class="message" role="alert">{{ error }}</p>
          <div class="modal-actions"><button class="btn primary" @click="dismiss">知道了</button></div>
        </template>
      </Modal>
    </Transition>
  </main>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import Modal from '../components/Modal.vue';
import PasswordInput from '../components/PasswordInput.vue';
import { fileName, recordName, useKeyBox, type RecordFields, type RecordSummary } from '../store';
const emit = defineEmits<{ lock: []; about: []; settings: [] }>();
const store = useKeyBox();
const query = ref('');
const filtered = computed(() => {
  const term = query.value.trim().toLocaleLowerCase();
  return store.records.filter(r => [r.name, r.username, r.email].some(value => value.toLocaleLowerCase().includes(term)));
});
const selectedId = ref('');
const selected = computed(() => filtered.value.find(r => r.id === selectedId.value) || filtered.value[0]);
const initial = (item: RecordSummary) => Array.from(recordName(item))[0].toLocaleUpperCase();
const revealed = ref<string | null>(null);
watch(selected, () => { revealed.value = null; }, { flush: 'sync' });
const copiedField = ref<string | null>(null);
let copyTimeout: number | null = null;

async function copyText(text: string, fieldKey: string) {
  if (!text || busy.value) return;
  try {
    await navigator.clipboard.writeText(text);
    copiedField.value = fieldKey;
    if (copyTimeout) clearTimeout(copyTimeout);
    copyTimeout = window.setTimeout(() => {
      if (copiedField.value === fieldKey) {
        copiedField.value = null;
      }
    }, 1500);
  } catch (err) {
    console.error('Failed to copy text:', err);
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
const currentPassword = ref('');
const newPassword = ref('');
const confirmPassword = ref('');
const dialogTitle = computed(() => dialog.value === 'edit' ? (editing.value ? '编辑记录' : '添加记录')
  : dialog.value === 'delete' ? '删除记录' : dialog.value === 'password' ? '修改主密码' : '操作未完成');
const dialogIcon = computed(() => dialog.value === 'edit' ? 'fa-solid fa-pen' : dialog.value === 'delete' ? 'fa-regular fa-trash-can'
  : dialog.value === 'password' ? 'fa-solid fa-key' : 'fa-solid fa-circle-exclamation');
function dismiss() {
  if (busy.value) return;
  dialog.value = null;
  fields.value = blank();
  editing.value = undefined;
  currentPassword.value = '';
  newPassword.value = '';
  confirmPassword.value = '';
  error.value = '';
}
function report(reason: unknown) { error.value = String(reason); dialog.value = 'error'; }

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
    dialog.value = 'edit';
  } catch (reason) { report(reason); }
  finally { busy.value = false; }
}
async function save() {
  if (busy.value) return;
  if (!fields.value.password) { error.value = '请填写记录密码。'; return; }
  busy.value = true;
  try {
    selectedId.value = await store.saveRecord(fields.value, editing.value);
    if (!filtered.value.some(r => r.id === selectedId.value)) query.value = '';
    busy.value = false;
    dismiss();
  } catch (reason) { error.value = String(reason); }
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
  if (!currentPassword.value) { error.value = '请输入原主密码。'; return; }
  if (!newPassword.value) { error.value = '请输入新主密码。'; return; }
  if (newPassword.value !== confirmPassword.value) { error.value = '两次输入的新主密码不一致。'; return; }
  busy.value = true;
  error.value = '';
  try {
    await store.changeMasterPassword(currentPassword.value, newPassword.value);
    busy.value = false;
    dismiss();
  } catch (reason) { error.value = String(reason); }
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
  } catch (reason) { error.value = String(reason); }
  finally { busy.value = false; }
}
</script>
