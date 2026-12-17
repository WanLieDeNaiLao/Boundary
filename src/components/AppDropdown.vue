<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
// 定义组件的 props 类型
const Props = defineProps<{
  modelValue: string
  options: string[]
}>()
// 定义组件的 emits 类型
const Emit = defineEmits<{
  'update:modelValue': [value: string]
}>()
// 定义组件的响应式状态
const Is_Open = ref(false)
const Dropdown_Ref = ref<HTMLElement | null>(null)

// 切换下拉框状态
function Toggle_Menu() {
  Is_Open.value = !Is_Open.value
}

// 选择选项
function Choose_Option(option: string) {
  Emit('update:modelValue', option)
  Is_Open.value = false
}

// 点击页面其他地方关闭下拉框
function On_Document_PointerDown(event: PointerEvent) {
  if (!Is_Open.value) return
  if (!Dropdown_Ref.value?.contains(event.target as Node)) {
    Is_Open.value = false
  }
}

// 监听点击事件 
onMounted(() => {
  document.addEventListener('pointerdown', On_Document_PointerDown)
})

// 取消监听点击事件
onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', On_Document_PointerDown)
})
</script>

<template>
  <div ref="Dropdown_Ref" class="app-dropdown">
    <button
      type="button"
      class="dropdown-trigger"
      :class="{ open: Is_Open }"
      :aria-expanded="Is_Open"
      @click="Toggle_Menu"
    >
      <span>{{ Props.modelValue }}</span>
      <span class="dropdown-arrow">▾</span>
    </button>

    <div v-if="Is_Open" class="dropdown-menu">
      <button
        v-for="option in Props.options"
        :key="option"
        type="button"
        class="dropdown-option"
        :class="{ active: option === Props.modelValue }"
        @click="Choose_Option(option)"
      >
        {{ option }}
      </button>
    </div>
  </div>
</template>

<style scoped>
/* 下拉框组件样式 */
.app-dropdown {
  position: relative;
}

/* 下拉框触发按钮样式 */
.dropdown-trigger {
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

/* 鼠标悬停高亮 */
.dropdown-arrow {
  font-size: 16px;
  line-height: 1;
  transition: transform 0.2s ease;
}

/* 下拉框展开时箭头旋转 */
.dropdown-trigger.open .dropdown-arrow {
  transform: rotate(180deg);
}

/* 下拉框菜单样式 */
.dropdown-menu {
  position: absolute;
  top: calc(100% + 6px);
  left: 0;
  z-index: 20;
  min-width: 150px;
  padding: 6px;
  box-sizing: border-box;
  border-radius: 14px;
  background: #1d211b;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45);
  max-height: 278px;
  overflow-y: auto;
  overscroll-behavior: contain;
}

/* 下拉框选项样式 */
.dropdown-option {
  display: block;
  width: 100%;
  box-sizing: border-box;
  height: 38px;
  padding: 0 12px;
  line-height: 38px;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: #d8dcd3;
  font-family: inherit;
  font-size: 18px;
  font-weight: 400;
  text-align: left;
  white-space: nowrap;
  cursor: pointer;
}

/* 鼠标悬停高亮 */
.dropdown-option:hover {
  background: #2a3a2c;
}

/* 选中状态 */
.dropdown-option.active {
  background: #3b4b38;
  color: #ffffff;
}

/* 自定义滚动条样式 */
.dropdown-menu::-webkit-scrollbar {
  width: 6px;
}

/* 隐藏滚动条按钮 */
.dropdown-menu::-webkit-scrollbar-button {
  display: none;
  width: 0;
  height: 0;
}

/* 滚动条轨道 */
.dropdown-menu::-webkit-scrollbar-track {
  background: transparent;
}

/* 滚动条滑块 */
.dropdown-menu::-webkit-scrollbar-thumb {
  background: #3b4b38;
  border-radius: 999px;
}

/* 滚动条滑块悬停 */
.dropdown-menu::-webkit-scrollbar-thumb:hover {
  background: #4f6b50;
}
</style>
