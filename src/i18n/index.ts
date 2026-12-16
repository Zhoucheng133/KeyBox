import { watch } from 'vue';
import { createI18n } from 'vue-i18n';
import { stored, persist } from '../store/preferences';
import zhCN from './zh-CN.json';
import zhTW from './zh-TW.json';
import en from './en.json';

export const languages = [
  { value: 'zh-CN', label: '简体中文' },
  { value: 'zh-TW', label: '繁體中文' },
  { value: 'en', label: 'English' },
] as const;

type Locale = typeof languages[number]['value'];
const saved = stored('locale');
const initialLocale = languages.find(language => language.value === saved)?.value ?? 'zh-CN';
export const i18n = createI18n<[typeof zhCN], Locale, false>({
  legacy: false,
  locale: initialLocale,
  fallbackLocale: 'zh-CN',
  messages: { 'zh-CN': zhCN, 'zh-TW': zhTW, en },
});

watch(i18n.global.locale, locale => {
  document.documentElement.lang = locale;
  persist('locale', locale);
}, { immediate: true, flush: 'sync' });

export function errorMessage(reason: unknown): string {
  if (typeof reason === 'object' && reason !== null && 'code' in reason &&
      typeof reason.code === 'string' && i18n.global.te('errors.' + reason.code)) {
    const detail = 'detail' in reason && typeof reason.detail === 'string' ? reason.detail : '';
    return i18n.global.t('errors.' + reason.code, { detail });
  }
  return reason instanceof Error ? reason.message : String(reason);
}
