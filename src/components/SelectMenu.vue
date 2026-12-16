<template>
  <div ref="root" class="select-menu" @keydown="onKeydown" @focusout="onFocusOut">
    <button ref="trigger" type="button" class="select-trigger" :aria-expanded="open" aria-haspopup="listbox"
      :aria-labelledby="labelledby ? `${labelledby} ${valueId}` : valueId" @click="toggle" @keydown="onTriggerKeydown">
      <span :id="valueId" class="select-value">{{ selected?.label ?? model }}</span>
      <i class="fa-solid fa-chevron-down select-chevron" :class="{ 'is-open': open }" aria-hidden="true"></i>
    </button>
    <Transition name="select-pop">
      <ul v-if="open" :id="listId" ref="list" class="select-list" role="listbox" :aria-labelledby="labelledby"
        :aria-activedescendant="`${listId}-${activeIndex}`" tabindex="-1" @keydown="onListKeydown">
        <li v-for="(option, index) in options" :id="`${listId}-${index}`" :key="option.value" role="option"
          class="select-option" :class="{ selected: option.value === model, active: index === activeIndex }"
          :aria-selected="option.value === model" @click="choose(option)" @mousemove="activeIndex = index">
          <span>{{ option.label }}</span>
          <i v-if="option.value === model" class="fa-solid fa-check select-check" aria-hidden="true"></i>
        </li>
      </ul>
    </Transition>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, useId, watch } from 'vue';

interface Option {
  value: string;
  label: string;
}

const props = defineProps<{ options: readonly Option[]; labelledby?: string }>();
const model = defineModel<string>({ required: true });
const root = ref<HTMLElement>();
const trigger = ref<HTMLButtonElement>();
const list = ref<HTMLElement>();
const open = ref(false);
const activeIndex = ref(0);
const uid = useId();
const valueId = `${uid}-value`;
const listId = `${uid}-list`;
const selected = computed(() => props.options.find(option => option.value === model.value));

function show(index?: number) {
  if (open.value) return;
  const current = props.options.findIndex(option => option.value === model.value);
  activeIndex.value = index ?? Math.max(0, current);
  open.value = true;
  nextTick(() => list.value?.focus());
}
function hide(restoreFocus = false) {
  if (!open.value) return;
  open.value = false;
  if (restoreFocus) trigger.value?.focus();
}
function toggle() { open.value ? hide() : show(); }
function choose(option: Option) {
  model.value = option.value;
  hide(true);
}
function onTriggerKeydown(event: KeyboardEvent) {
  if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
  event.preventDefault();
  const current = Math.max(0, props.options.findIndex(option => option.value === model.value));
  const step = event.key === 'ArrowDown' ? 1 : -1;
  show((current + step + props.options.length) % props.options.length);
}
function onListKeydown(event: KeyboardEvent) {
  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    event.preventDefault();
    const step = event.key === 'ArrowDown' ? 1 : -1;
    activeIndex.value = (activeIndex.value + step + props.options.length) % props.options.length;
  } else if (event.key === 'Home' || event.key === 'End') {
    event.preventDefault();
    activeIndex.value = event.key === 'Home' ? 0 : props.options.length - 1;
  } else if (event.key === 'Enter' || event.key === ' ') {
    event.preventDefault();
    const option = props.options[activeIndex.value];
    if (option) choose(option);
  }
}
let pressedInside = false;
function onKeydown(event: KeyboardEvent) {
  pressedInside = false;
  if (!open.value) return;
  if (event.key === 'Escape') {
    event.preventDefault();
    event.stopPropagation(); // keep the parent dialog open
    hide(true);
  }
}
function onFocusOut(event: FocusEvent) {
  if (pressedInside) return;
  const next = event.relatedTarget as Node | null;
  if (next && root.value?.contains(next)) return;
  hide();
}
function onPointerDown(event: PointerEvent) {
  pressedInside = !!root.value?.contains(event.target as Node);
  if (open.value && !pressedInside) hide();
}
watch(open, value => {
  if (value) document.addEventListener('pointerdown', onPointerDown);
  else document.removeEventListener('pointerdown', onPointerDown);
});
onBeforeUnmount(() => document.removeEventListener('pointerdown', onPointerDown));
</script>

<style scoped>
.select-menu { position: relative; }
.select-trigger {
  display: flex; width: 100%; height: 38px; align-items: center; justify-content: space-between; gap: 8px;
  padding: 0 11px 0 12px; border: 1px solid var(--line); border-radius: 10px;
  background: var(--panel); color: var(--ink); font-size: 12px; text-align: left;
  transition: border-color .15s, box-shadow .15s;
}
.select-trigger:hover { border-color: var(--accent); }
.select-trigger[aria-expanded=true] { border-color: var(--accent); box-shadow: 0 0 0 3px var(--soft); }
.select-value { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.select-chevron { color: var(--muted); font-size: 10px; transition: transform .18s ease; }
.select-chevron.is-open { transform: rotate(180deg); }
.select-list {
  position: absolute; z-index: 5; top: calc(100% + 6px); left: 0; right: 0; max-height: 210px;
  overflow: auto; margin: 0; padding: 5px; list-style: none;
  border: 1px solid var(--line); border-radius: 12px; background: var(--surface);
  box-shadow: 0 14px 32px #10193724; outline: none;
}
.select-option {
  display: flex; min-height: 36px; align-items: center; justify-content: space-between; gap: 8px;
  padding: 0 10px; border-radius: 8px; color: var(--secondary); font-size: 12px;
  cursor: pointer; user-select: none; outline: none;
}
.select-option:hover, .select-option.active { background: var(--soft); }
.select-option.selected { color: var(--accent); font-weight: 600; }
.select-check { color: var(--accent); font-size: 11px; }
.select-pop-enter-active, .select-pop-leave-active { transition: opacity .14s ease, transform .14s ease; }
.select-pop-enter-from, .select-pop-leave-to { opacity: 0; transform: translateY(-4px); }
</style>
