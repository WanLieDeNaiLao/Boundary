<script setup lang="ts">// 使用ts作为开发语言
const Search_Button = '搜索'
const Interface_Buttons = [
  { name: '推荐', icon: Recommend_Off, selectedIcon: Recommend_On },
  { name: '时间表', icon: Time_Icon, selectedIcon: Time_Icon },
  { name: '追番', icon: Like_Off, selectedIcon: Like_On },
  { name: '我的', icon: Setting_Off, selectedIcon: Setting_On },
]

import { ref } from 'vue'
const Selected_Button = ref('推荐') // 选中的按钮

import Search_Icon from './assets/icons/search.svg'
import Recommend_On from './assets/icons/recommend_on.svg'
import Recommend_Off from './assets/icons/recommend_off.svg'
import Time_Icon from './assets/icons/time.svg'
import Like_On from './assets/icons/like_on.svg'
import Like_Off from './assets/icons/like_off.svg'
import Setting_On from './assets/icons/setting_on.svg'
import Setting_Off from './assets/icons/setting_off.svg'
</script>


<template> <!-- 界面区 -->
  <div class="App">

    <!-- 左侧按钮栏目 -->
    <aside class="sidebar">

      <!-- 搜索按钮 -->
      <button class="search-button">
        <img :src="Search_Icon" :alt="Search_Button" />
      </button>

      <!-- 其他按钮 -->
      <div class="sidebar-buttons">
        <button v-for="btn in Interface_Buttons" :key="btn.name" class="sidebar-button"
          :class="{ selected: btn.name === Selected_Button }" @click="Selected_Button = btn.name">
          <img :src="btn.name === Selected_Button ? btn.selectedIcon : btn.icon" :alt="btn.name" />
          <span class="sidebar-label">{{ btn.name }}</span>
        </button>
      </div>

    </aside>

    <!-- 右侧按钮栏目 -->
    <main class="content">
      <div class="placeholder">番剧</div>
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

.search-button:hover {
  /* 鼠标悬停高亮 */
  background: #2f5d2f;
}

.sidebar-buttons {
  margin-top: auto;
  display: flex;
  flex-direction: column;
  gap: 22px;
  padding-bottom: 16px;
}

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

.sidebar-button.selected {
  /* 选中状态 */
  background: #3b4b38;
  transform: translateY(-12px);
}

.sidebar-button.selected:hover {
  /* 选中状态 + 鼠标悬停高亮 */
  background: #3f503c;
}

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

.sidebar-button.selected .sidebar-label {
  opacity: 1;
  transform: translateY(0);
}

/* 右侧：占满剩余空间，圆角矩形 */
.content {
  flex: 1;
  background: #10140f;
  border-radius: 16px;
  padding: 16px;
  overflow: auto;
  overscroll-behavior: contain;
}
</style>

<!-- 全局样式 -->
<style>
@font-face {
  font-family: "BoundaryFont";
  src: url("./assets/fonts/MiSans-Regular.ttf") format("truetype");
}

body {
  /* 去掉默认边距 */
  margin: 0;
  font-family: "BoundaryFont", sans-serif;
  color: #d8dcd3;
}

button,
input {
  font-family: inherit;
  color: inherit;
  /* 去掉移动端浏览器默认的点击高亮 */
  -webkit-tap-highlight-color: transparent;
}

button:focus {
  outline: none; /* 去掉按钮点击时蓝色边框残留 */
}

/* 让html、body和#app占满整个,解决移动端屏幕白边、下滑露白 */
html,
body,
#app {
  height: 100%;
}

html,
body {
  background: #1d211b;
  overflow: hidden;
  overscroll-behavior: none;
}
</style>
