<template>
  <div class="title-box" data-tauri-drag-region>
    <div class="controls" v-if="os=='windows'">
      <!-- TODO Windows Control Buttons -->
    </div>
  </div>
</template>

<script lang="ts" setup>
import { platform } from '@tauri-apps/plugin-os'
const os = platform()
</script>

<style scoped>
.title-box{
  width: 100%;
  height: 40px;
  background-color: transparent;
}
</style>