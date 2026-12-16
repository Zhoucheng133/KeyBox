<template>
  <div class="password-input">
    <input v-bind="$attrs" v-model="password" :type="visible ? 'text' : 'password'" autocomplete="off" spellcheck="false" />
    <button type="button" tabindex="-1" class="icon-button" :aria-label="visible ? '隐藏密码' : '显示密码'" :aria-pressed="visible" @click="visible = !visible">
      <i :class="visible ? 'fa-regular fa-eye-slash' : 'fa-regular fa-eye'"></i>
    </button>
  </div>
</template>
<script setup lang="ts">
import { ref } from 'vue';
defineOptions({ inheritAttrs: false });
const password = defineModel<string>({ required: true });
const visible = ref(false);
</script>
