<template>
  <div class="password-input">
    <input v-bind="$attrs" v-model="password" :type="visible ? 'text' : 'password'" autocomplete="off" spellcheck="false" />
    <button type="button" tabindex="-1" class="icon-button" :aria-label="visible ? t('common.hidePassword') : t('common.showPassword')" :aria-pressed="visible" @click="visible = !visible">
      <i :class="visible ? 'fa-regular fa-eye-slash' : 'fa-regular fa-eye'"></i>
    </button>
  </div>
</template>
<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { ref } from 'vue';

const { t } = useI18n();
defineOptions({ inheritAttrs: false });
const password = defineModel<string>({ required: true });
const visible = ref(false);
</script>
