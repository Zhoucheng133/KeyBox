<template>
  <div class="title-box" data-tauri-drag-region>
    <div class="controls" v-if="isWindows">
      <!-- TODO Windows Control Buttons -->
    </div>
  </div>
</template>

<script lang="ts" setup>
import { isTauri } from '@tauri-apps/api/core';
import { platform } from '@tauri-apps/plugin-os'
import { computed } from 'vue';
const isWindows = computed(()=>{
  if(!isTauri()) return false;
  const os = platform()
  return os==='windows';
})
</script>

<style scoped>
.title-box{
  position: fixed;
  top: 0;
  left: 0;
  width: 100%;
  height: 40px;
  z-index: 100;
}
</style>