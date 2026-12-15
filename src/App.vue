<template>
  <TitleBar />
  <Transition name="fade">  
    <Startup v-if="dbPath==''" />
  </Transition>
</template>

<script lang="ts" setup>
import { getCurrentWindow } from '@tauri-apps/api/window';
import { onMounted } from 'vue';
import TitleBar from './components/TitleBar.vue';
import { storeToRefs } from "pinia";
import store from './store/index.ts';
import Startup from './views/Startup.vue';
import { isTauri } from '@tauri-apps/api/core';

const { dbPath }=storeToRefs(store());

onMounted(async ()=>{
  if(isTauri()){
    const appWindow = getCurrentWindow()
    appWindow.show();
  }
})
</script>

<style scoped>
.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}

.fade-enter-to,
.fade-leave-from {
  transition: opacity 0.5s ease;
}

.fade-enter-active,
.fade-leave-active {
  opacity: 1;
}
</style>