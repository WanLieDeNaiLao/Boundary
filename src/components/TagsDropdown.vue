<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import type { AnimeTag } from '../types/anime'

const Props = defineProps<{
  modelValue: AnimeTag[]
}>()

const Emit = defineEmits<{
  'update:modelValue': [value: AnimeTag[]]
}>()

const Tag_Options: AnimeTag[] = ['夯', '顶级', 'NPC', '拉']

const Is_Open = ref(false)
const Dropdown_Ref = ref<HTMLElement | null>(null)

function Toggle_Menu() {
  Is_Open.value = !Is_Open.value
}

function Toggle_Tag(tag: AnimeTag) {
  const next = Props.modelValue.includes(tag)
    ? Props.modelValue.filter((item) => item !== tag)
    : [...Props.modelValue, tag]

  Emit('update:modelValue', next)
}

function On_Document_PointerDown(event: PointerEvent) {
  if (!Is_Open.value) return
  if (!Dropdown_Ref.value?.contains(event.target as Node)) {
    Is_Open.value = false
  }
}

onMounted(() => {
  document.addEventListener('pointerdown', On_Document_PointerDown)
})

onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', On_Document_PointerDown)
})
</script>

<template>
  <div ref="Dropdown_Ref" class="tags-dropdown">
    <button
      type="button"
      class="tags-trigger"
      :class="{ open: Is_Open }"
      :aria-expanded="Is_Open"
      @click="Toggle_Menu"
    >
      <span>Tags</span>
      <span class="tags-arrow">▾</span>
    </button>

    <div v-if="Is_Open" class="tags-menu">
      <button
        v-for="tag in Tag_Options"
        :key="tag"
        type="button"
        class="tags-option"
        @click="Toggle_Tag(tag)"
      >
        <span class="tags-check" :class="{ checked: Props.modelValue.includes(tag) }">
          {{ Props.modelValue.includes(tag) ? '✓' : '' }}
        </span>
        <span>{{ tag }}</span>
      </button>
    </div>
  </div>
</template>

<style scoped>
.tags-dropdown {
  position: relative;
}

.tags-trigger {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 100px;
  padding: 8px 12px;
  border: none;
  border-radius: 10px;
  background: transparent;
  color: #d8dcd3;
  font-family: inherit;
  font-size: var(--dropdown-font-size, 20px);
  font-weight: var(--dropdown-font-weight, 400);
  line-height: 1.2;
  cursor: pointer;
}

.tags-arrow {
  font-size: 16px;
  line-height: 1;
  transition: transform 0.2s ease;
}

.tags-trigger.open .tags-arrow {
  transform: rotate(180deg);
}

.tags-menu {
  position: absolute;
  top: calc(100% + 6px);
  left: 0;
  z-index: 20;
  min-width: 130px;
  padding: 6px;
  box-sizing: border-box;
  border-radius: 14px;
  background: #1d211b;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45);
}

.tags-option {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  height: 38px;
  padding: 0 12px;
  box-sizing: border-box;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: #d8dcd3;
  font-family: inherit;
  font-size: 18px;
  text-align: left;
  cursor: pointer;
}

.tags-option:hover {
  background: #2a3a2c;
}

.tags-check {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 18px;
  height: 18px;
  box-sizing: border-box;
  flex-shrink: 0;
  border: 1px solid #6f7c71;
  border-radius: 4px;
  color: #ffffff;
  font-size: 13px;
  line-height: 1;
}

.tags-check.checked {
  background: #3b4b38;
  border-color: #4f6b50;
}
</style>
