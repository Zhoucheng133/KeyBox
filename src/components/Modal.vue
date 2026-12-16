<template>
  <div class="scrim" @mousedown.self="close">
    <section ref="panel" class="modal-panel" role="dialog" aria-modal="true"
      :aria-labelledby="titleId" tabindex="-1" @keydown="onKey">
      <header class="modal-header">
        <span class="tile"><i :class="icon" aria-hidden="true"></i></span>
        <h2 :id="titleId">{{ title }}</h2>
        <button class="icon-button" type="button" :aria-label="t('common.closeDialog')" :disabled="busy" @click="close">
          <i class="fa-solid fa-xmark"></i>
        </button>
      </header>
      <slot />
    </section>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { onMounted, onBeforeUnmount, ref, useId } from 'vue';

const { t } = useI18n();
const props = defineProps<{ title: string; icon: string; busy?: boolean }>();
const emit = defineEmits<{ close: [] }>();
const panel = ref<HTMLElement>();
const titleId = useId();
let previous: HTMLElement | null;
function close() { if (!props.busy) emit('close'); }
function onKey(event: KeyboardEvent) {
  if (event.key === 'Escape') { event.preventDefault(); close(); }
  if (event.key !== 'Tab') return;
  const tabs = Array.from(panel.value!.querySelectorAll<HTMLElement>('button:not(:disabled), input:not(:disabled), textarea:not(:disabled), [tabindex="0"]'));
  const first = tabs[0], last = tabs[tabs.length - 1];
  if (!first) { event.preventDefault(); return; }
  if (event.shiftKey && (document.activeElement === first || document.activeElement === panel.value)) {
    event.preventDefault(); last.focus();
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault(); first.focus();
  }
}
onMounted(() => {
  previous = document.activeElement as HTMLElement;
  (panel.value?.querySelector<HTMLElement>('[data-focus]') || panel.value)?.focus();
});
onBeforeUnmount(() => { if (previous?.isConnected) previous.focus(); });
</script>
