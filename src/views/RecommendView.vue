<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { getRecommendedAnime } from '../services/animeService'
import History_Icon from '../assets/icons/history.svg'
import AppDropdown from '../components/AppDropdown.vue'

const router = useRouter()
const Anime_List = ref(getRecommendedAnime()) // 获取推荐动画列表

// 以后加分类，只需要往这个数组里加字符串
const Categories = ['热门番组', '日常', '原创', '校园', '奇幻', '冒险', '科幻', '恋爱', '运动', '悬疑', '治愈', '搞笑', '战斗', '音乐', '推理', '魔法', '历史', '战争', '美食']
const Selected_Category = ref('热门番组')
const Filtered_Anime_List = computed(() => {
  return Anime_List.value.filter(
    (anime) => anime.category === Selected_Category.value
  )
})

const Scroll_Area = ref<HTMLElement | null>(null)
const Is_Compact = ref(false)
const Collapse_Progress = ref(0)
const Collapse_Distance = 80 // 滚动多少距离后收缩上半部

function On_Scroll() {
  if (!Scroll_Area.value) return

  const top = Scroll_Area.value.scrollTop
  Collapse_Progress.value = Math.min(1, Math.max(0, top / Collapse_Distance))
  Is_Compact.value = top >= Collapse_Distance
}
</script>

<template>
  <section class="recommend" :class="{ compact: Is_Compact }" :style="{ '--collapse': Collapse_Progress }">

    <!-- 上半部：分类下拉框 + 历史记录 -->
    <header class="recommend-header">
      <div class="header-content">
        <AppDropdown v-model="Selected_Category" :options="Categories" />

        <button class="history-button" @click="router.push('/history')">
          <img :src="History_Icon" />
        </button>
      </div>
    </header>

    <!-- 下半部：番剧卡片 -->
    <div ref="Scroll_Area" class="scroll-area" @scroll="On_Scroll">
      <div class="anime-grid">
        <RouterLink v-for="anime in Filtered_Anime_List" :key="anime.id" :to="'/anime/' + anime.id" class="anime-card">
          <div class="cover">{{ anime.title }}</div>
          <div class="card-body">
            <h2 class="anime-title">{{ anime.title }}</h2>
            <p class="anime-description">{{ anime.description }}</p>
          </div>
        </RouterLink>
      </div>

    </div>

  </section>
</template>

<style scoped>
/* 整体布局：左侧按钮栏 + 右侧内容区 */
.recommend {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  color: #d8dcd3;
  background: #10140f;
  --dropdown-font-size: calc(30px - 6px * var(--collapse));
  --dropdown-font-weight: calc(1000 - 800 * var(--collapse));
}

/* 上半部：分类下拉框 + 历史记录 */
.recommend-header {
  height: calc(100px - 40px * var(--collapse));
  padding: 0 24px;
  box-sizing: border-box;
  overflow: visible;
  flex-shrink: 0;
  display: flex;
  align-items: center;
  background: #10140f;
  transition: background-color 0.25s ease;
  position: relative;
  z-index: 10;
}

/* 上半部内容：分类下拉框 + 历史记录 */
.header-content {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

/* 滚动后：上半部收窄，颜色与左侧栏融合 */
.recommend.compact .recommend-header {
  background: #1d211b;
}

/* 下半部：滚动区域 */
.scroll-area {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
  padding: 0 24px 24px;
  box-sizing: border-box;
}

/* 历史记录按钮样式 */
.history-button {
  padding: 0 10px;
  height: calc(32px - 8px * var(--collapse));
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
  box-sizing: border-box;
  transition: transform 0.25s ease;
}

/* 鼠标悬停高亮 */
.history-button:hover {
  background: #283027;
}

/* 历史记录按钮图标样式 */
.history-button img {
  width: 20px;
  height: 20px;
  object-fit: contain;
  transition: transform 0.25s ease;
}

/* 鼠标悬停图标放大 */
.anime-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
  gap: 16px;
}

/* 番剧卡片容器 */
.anime-card {
  display: block;
  color: inherit;
  text-decoration: none;
  cursor: pointer;
  max-width: 240px;
}

/* 番剧卡片样式 */
.anime-card {
  overflow: hidden;
  border: 1px solid #243128;
  border-radius: 12px;
  background: #18231a;
}

/* 鼠标悬停卡片放大 */
.cover {
  display: flex;
  align-items: center;
  justify-content: center;
  aspect-ratio: 3 / 4;
  padding: 12px;
  box-sizing: border-box;
  background: linear-gradient(135deg, #2c592d, #1d3a25);
  color: #e7eee0;
  font-size: 18px;
  font-weight: bold;
  text-align: center;
}

/* 卡片内容区域 */
.card-body {
  padding: 10px 12px 12px;
}

/* 番剧标题和描述 */
.anime-title {
  margin: 0 0 6px;
  font-size: 16px;
}

/* 番剧描述 */
.anime-description {
  margin: 0;
  color: #9da899;
  font-size: 12px;
  line-height: 1.5;
}
</style>
