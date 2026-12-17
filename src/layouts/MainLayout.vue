<script setup lang="ts">// 使用ts作为开发语言
const Search_Button = '搜索'
const Interface_Buttons = [
  { name: '推荐', icon: Recommend_Off, selectedIcon: Recommend_On, path: '/recommend' },
  { name: '时间表', icon: Time_Icon, selectedIcon: Time_Icon, path: '/schedule' },
  { name: '追番', icon: Like_Off, selectedIcon: Like_On, path: '/favorites' },
  { name: '我的', icon: Setting_Off, selectedIcon: Setting_On, path: '/settings' },
]

const route = useRoute()
const router = useRouter()

import Search_Icon from '../assets/icons/search.svg'
import Recommend_On from '../assets/icons/recommend_on.svg'
import Recommend_Off from '../assets/icons/recommend_off.svg'
import Time_Icon from '../assets/icons/time.svg'
import Like_On from '../assets/icons/like_on.svg'
import Like_Off from '../assets/icons/like_off.svg'
import Setting_On from '../assets/icons/setting_on.svg'
import Setting_Off from '../assets/icons/setting_off.svg'

import { useRoute, useRouter } from 'vue-router'
</script>


<template> <!-- 界面区 -->
  <div class="App">

    <!-- 左侧按钮栏目 -->
    <aside class="sidebar">

      <!-- 搜索按钮 -->
      <button class="search-button" @click="router.push('/search')">
        <img :src="Search_Icon" :alt="Search_Button" />
      </button>


      <!-- 其他按钮 -->
      <div class="sidebar-buttons">
        <button v-for="btn in Interface_Buttons" :key="btn.name" class="sidebar-button"
          :class="{ selected: route.path === btn.path }" @click="router.push(btn.path)">
          <img :src="route.path === btn.path ? btn.selectedIcon : btn.icon" :alt="btn.name" />
          <span class="sidebar-label">{{ btn.name }}</span>
        </button>
      </div>

    </aside>

    <!-- 右侧按钮栏目 -->
    <main class="content">
      <RouterView />
    </main>

  </div>
</template>

<style scoped>
/* 样式区 */

/* 整体：黑底 + 横向排列 */
.App {
  display: flex;
  height: 100%;
  padding: 12px;
  gap: 12px;
  background: #1d211b;
  box-sizing: border-box;
}

/* 左侧栏 */
.sidebar {
  width: 60px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

/* 左侧栏按钮 */
/* 搜索按钮 */
.search-button {
  width: 55px;
  height: 55px;
  margin-top: 20px;
  padding: 0;
  border: none;
  border-radius: 15px;
  background: #2c592d;
  font-size: 15px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
}

/* 鼠标悬停高亮 */
.search-button:hover {
  background: #2f5d2f;
}

/* 左侧栏按钮容器 */
.sidebar-buttons {
  margin-top: auto;
  display: flex;
  flex-direction: column;
  gap: 22px;
  padding-bottom: 16px;
}

/* 搜索按钮图标样式 */
.search-button img {
  width: 24px;
  height: 24px;
  object-fit: contain;
}

/* 其他按钮 */
.sidebar-button {
  padding: 8px 10px;
  border: none;
  border-radius: 45px;
  background: #1d211b;
  font-size: 15px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  position: relative;
  overflow: visible;
  height: 32px;
  box-sizing: border-box;
  transition: transform 0.25s ease;
}

.sidebar-button:hover {
  /* 鼠标悬停高亮 */
  background: #222820;
}

/* 选中状态 */
.sidebar-button.selected {
  background: #3b4b38;
  transform: translateY(-12px);
}

/* 选中状态 + 鼠标悬停高亮 */
.sidebar-button.selected:hover {
  background: #3f503c;
}

/* 鼠标悬停图标放大 */
.sidebar-button img {
  width: 20px;
  height: 20px;
  object-fit: contain;
  transition: transform 0.25s ease;
}

/* 文字：平时透明、靠下，选中后淡入并上移 */
.sidebar-label {
  position: absolute;
  left: 0;
  width: 100%;
  text-align: center;
  font-size: 14px;
  line-height: 1;
  opacity: 0;
  transform: translateY(8px);
  transition: opacity 0.25s ease, transform 0.25s ease;
  pointer-events: none;
  top: calc(100% + 8px);
}

/* 选中状态：文字淡入并上移 */
.sidebar-button.selected .sidebar-label {
  opacity: 1;
  transform: translateY(0);
}

/* 右侧：占满剩余空间，圆角矩形 */
.content {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  background: #1b231a;
  border-radius: 16px;
  overflow: hidden;
  overscroll-behavior: contain;
}
</style>

