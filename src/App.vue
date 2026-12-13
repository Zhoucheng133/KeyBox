<template>
  <div class="underline">hello!</div>
</template>

<script lang="ts" setup>
import { getCurrentWindow } from '@tauri-apps/api/window';
import { onMounted } from 'vue';

onMounted(async ()=>{
  const appWindow = getCurrentWindow()
  appWindow.show();
})
</script>