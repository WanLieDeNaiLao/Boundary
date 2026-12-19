<script setup lang="ts">
import { ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { invoke } from '@tauri-apps/api/core'

const Address = ref(localStorage.getItem('anime_root') ?? '')

const Is_Scanning = ref(false)
const Message = ref('')

async function Refresh_Library() {
  const root = Address.value.trim()

  if (!root) {
    Message.value = '请先选择或输入地址'
    return
  }

  Is_Scanning.value = true
  Message.value = '正在扫描...'

  try {
    const count = await invoke<number>('scan_anime', { root })
    Message.value = `已生成 anime.json，共 ${count} 条`
    localStorage.setItem('anime_root', root)
  } catch (error) {
    Message.value = '扫描失败：' + String(error)
  } finally {
    Is_Scanning.value = false
  }
}

async function Choose_Folder() {
  const selected = await open({
    directory: true,
    multiple: false,
    title: '选择文件夹',
  })

  if (typeof selected === 'string') {
    Address.value = selected
    localStorage.setItem('anime_root', selected)
  }
}
</script>

<template>
  <section class="settings-page">
    <h1 class="page-title">设置</h1>

    <div class="address-row">
      <input v-model="Address" class="address-input" type="text" placeholder="请输入地址" />
      <button class="change-button" @click="Choose_Folder">更改</button>
      <button class="change-button" :disabled="Is_Scanning" @click="Refresh_Library">
        {{ Is_Scanning ? '扫描中...' : '刷新' }}
      </button>
    </div>
    <p v-if="Message" class="scan-message">{{ Message }}</p>
  </section>
</template>

<style scoped>
/* 设置页面样式 */
.settings-page {
  flex: 1;
  min-height: 0;
  padding: 24px;
  box-sizing: border-box;
  overflow-y: auto;
  color: #d8dcd3;
  background: #10140f;
}

/* 页面标题样式 */
.page-title {
  margin: 0 0 24px;
  font-size: 36px;
}

/* 地址输入行样式 */
.address-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px;
  width: 100%;
  max-width: 720px;
}

/* 地址输入框样式 */
.address-input {
  flex: 1 1 240px;
  min-width: 0;
  height: 44px;
  padding: 0 14px;
  box-sizing: border-box;
  border: 1px solid #2f4534;
  border-radius: 10px;
  background: #1d211b;
  color: #d8dcd3;
  font-family: inherit;
  font-size: 16px;
  outline: none;
}

/* 输入框占位符样式 */
.address-input::placeholder {
  color: #6f7c71;
}

/* 输入框聚焦时边框颜色变化 */
.address-input:focus {
  border-color: #4f6b50;
}

/* 更改按钮样式 */
.change-button {
  height: 44px;
  padding: 0 22px;
  border: none;
  border-radius: 10px;
  background: #3b4b38;
  color: #d8dcd3;
  font-family: inherit;
  font-size: 16px;
  cursor: pointer;
}

/* 鼠标悬停高亮 */
.change-button:hover {
  background: #4a5d46;
}

/* 扫描消息样式 */
.scan-message {
  margin: 16px 0 0;
  color: #d8dcd3;
}

/* 扫描按钮禁用状态样式 */
.change-button:disabled {
  opacity: 0.6;
  cursor: wait;
}

</style>
