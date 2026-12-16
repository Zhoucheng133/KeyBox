import { defineStore } from 'pinia';
import { ref, watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';

export interface RecordFields {
  name: string;
  username: string;
  email: string;
  password: string;
}
export interface RecordSummary extends Omit<RecordFields, 'password'> {
  id: string;
  revision: number;
}
export type Theme = 'auto' | 'light' | 'dark';

function stored(key: string): unknown {
  try { return JSON.parse(localStorage.getItem('keybox.' + key) ?? 'null'); }
  catch { return null; }
}

function persist(key: string, value: unknown) {
  try { localStorage.setItem('keybox.' + key, JSON.stringify(value)); }
  catch { /* The current session still works when local storage is unavailable. */ }
}

export function fileName(path: string) {
  return path.split(/[\\/]/).pop() || path;
}

export function recordName(record: RecordSummary) {
  return record.name || record.username || record.email || '未命名记录';
}

export const useKeyBox = defineStore('keybox', () => {
  const savedTheme = stored('theme');
  const theme = ref<Theme>(savedTheme === 'light' || savedTheme === 'dark' ? savedTheme : 'auto');
  const autoOpen = ref(stored('autoOpen') !== false);
  const savedHistory = stored('history');
  const history = ref<string[]>(Array.isArray(savedHistory)
    ? [...new Set(savedHistory.filter((p): p is string => typeof p === 'string' && !!p))] : []);
  const dbPath = ref('');
  const records = ref<RecordSummary[]>([]);

  watch(theme, value => persist('theme', value));
  watch(autoOpen, value => persist('autoOpen', value));
  watch(history, value => persist('history', value));

  async function scanHistory() {
    const last = history.value[0];
    history.value = await invoke<string[]>('existing_files', { paths: history.value });
    return autoOpen.value && history.value.includes(last) ? last : undefined;
  }

  async function unlock(path: string, password: string, create: boolean) {
    records.value = await invoke<RecordSummary[]>('unlock_database', { path, password, create });
    dbPath.value = path;
    history.value = [path, ...history.value.filter(p => p !== path)];
  }

  async function changeMasterPassword(current: string, newPassword: string) {
    await invoke('change_master_password', { current, new: newPassword });
  }

  async function lock() {
    await invoke('lock_database');
    records.value = [];
    dbPath.value = '';
  }

  async function saveRecord(fields: RecordFields, record?: RecordSummary) {
    const item = await invoke<RecordSummary>('save_record', {
      fields, target: record ? [record.id, record.revision] : null,
    });
    records.value = record
      ? records.value.map(r => r.id === item.id ? item : r)
      : [item, ...records.value];
    return item.id;
  }

  async function deleteRecord(record: RecordSummary) {
    await invoke('delete_record', { id: record.id, revision: record.revision });
    records.value = records.value.filter(r => r.id !== record.id);
  }

  function readPassword(record: RecordSummary) {
    return invoke<string>('record_password', { id: record.id, revision: record.revision });
  }

  return { theme, autoOpen, history, dbPath, records, scanHistory, unlock, changeMasterPassword, lock, saveRecord, deleteRecord, readPassword };
});
