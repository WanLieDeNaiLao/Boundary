<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { invoke } from '@tauri-apps/api/core'
import type { Anime, AnimeTag } from '../types/anime'
import TagsDropdown from '../components/TagsDropdown.vue'
import History_Icon from '../assets/icons/history.svg'
import AppDropdown from '../components/AppDropdown.vue'

const router = useRouter()
const Anime_List = ref<Anime[]>([])
const Load_Error = ref('')

// 以后加分类，只需要往这个数组里加字符串
const Categories = [
  '全部番剧',
  'ピンクパイナップル-粉菠萝',
  'milky',
  '雷火剑',
  'PoRO',
  'バニラ-雪糕社',
  'QueenBee',
  'メリー・ジェーン-玛丽简',
  '鈴木みら乃',
  '魔人',
  'nur',
  'GREENBUNNY-绿兔子',
  'BOOTLEG',
  'Whitebear-白熊社',
  'Discovery',
  'CollaborationWorks-协作社',
  'PIXY',
  'PashminaA',
  'ちちのや',
  'ショーテン',
  'BOMB!-CUTE!-BOMB!',
  '小社',
  '泡面番',
]
const Selected_Category = ref(Categories[0]) // 默认选择第一个分类
const All_Tags: AnimeTag[] = ['夯', '顶级', 'NPC', '拉']
const Selected_Tags = ref<AnimeTag[]>([...All_Tags])
const Filtered_Anime_List = computed(() => {
  return Anime_List.value.filter((anime) => {
    const matchCategory =
      Selected_Category.value === '全部番剧' ||
      anime.category === Selected_Category.value

    return matchCategory && Selected_Tags.value.includes(anime.tag)
  })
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

async function Load_Anime_List() {
  const root = localStorage.getItem('anime_root')

  if (!root) {
    Load_Error.value = '请先到设置页选择番剧目录并点击刷新'
    return
  }

  try {
    Anime_List.value = await invoke<Anime[]>('load_anime_list', { root })
    Load_Error.value = ''
  } catch (error) {
    Load_Error.value = '读取 anime.json 失败：' + String(error)
  }
}

onMounted(() => {
  Load_Anime_List()
})

// 长按逻辑
const Selected_Card_Id = ref<number | null>(null)
const Long_Press_Delay = 200 // 长按多少毫秒算选中

let Long_Press_Timer: number | undefined
let Is_Long_Press = false

function On_Card_PointerDown(animeId: number) {
  Is_Long_Press = false
  window.clearTimeout(Long_Press_Timer)

  Long_Press_Timer = window.setTimeout(() => {
    Is_Long_Press = true
    Selected_Card_Id.value = animeId
  }, Long_Press_Delay)
}

function Cancel_Long_Press() {
  window.clearTimeout(Long_Press_Timer)
  Selected_Card_Id.value = null
}

function On_Card_Click(animeId: number) {
  if (Is_Long_Press) {
    Is_Long_Press = false
    return
  }
  router.push('/anime/' + animeId)
}
</script>

<template>
  <section class="recommend" :class="{ compact: Is_Compact }" :style="{ '--collapse': Collapse_Progress }">

    <!-- 上半部：分类下拉框 + 历史记录 -->
    <header class="recommend-header">
      <div class="header-content">
        <div class="filter-group">
          <AppDropdown v-model="Selected_Category" :options="Categories" />
          <TagsDropdown v-model="Selected_Tags" />
        </div>

        <button class="history-button" @click="router.push('/history')">
          <img :src="History_Icon" />
        </button>
      </div>
    </header>

    <!-- 下半部：番剧卡片 -->
    <div ref="Scroll_Area" class="scroll-area" @scroll="On_Scroll">
      <p v-if="Load_Error" class="load-error">{{ Load_Error }}</p>
      <div class="anime-grid">
        <article v-for="anime in Filtered_Anime_List" :key="anime.id" class="anime-card"
          :class="{ selected: Selected_Card_Id === anime.id }" @pointerdown="On_Card_PointerDown(anime.id)"
          @pointerup="Cancel_Long_Press" @pointerleave="Cancel_Long_Press" @pointercancel="Cancel_Long_Press"
          @click="On_Card_Click(anime.id)" @contextmenu.prevent @dragstart.prevent>
          <div class="cover">{{ anime.title }}</div>
          <div class="card-body">
            <h2 class="anime-title">{{ anime.title }}</h2>
          </div>
        </article>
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

/* 分类下拉框 + 标签下拉框 */
.filter-group {
  display: flex;
  align-items: center;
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

/* 番剧卡片 */
.anime-card {
  display: block;
  position: relative;
  overflow: hidden;
  max-width: 240px;
  border: 1px solid #243128;
  border-radius: 12px;
  background: #18231a;
  color: inherit;
  cursor: pointer;
  -webkit-user-select: none;
  user-select: none;
  -webkit-touch-callout: none;
  -webkit-tap-highlight-color: transparent;
}

/* 灰色选中蒙层 */
.anime-card::after {
  content: '';
  position: absolute;
  inset: 0;
  z-index: 1;
  border-radius: inherit;
  background: rgba(128, 128, 128, 0.45);
  opacity: 0;
  pointer-events: none;
  transition: opacity 0.15s ease;
}

.anime-card.selected::after {
  opacity: 1;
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

/* 加载错误提示 */
.load-error {
  margin: 8px 0;
  color: #d8a0a0;
}
</style>
