<script setup lang="ts">
import { computed, nextTick, onActivated, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import type { Anime, Anime_Card, AnimeTag } from '../types/anime'
import AppDropdown from '../components/AppDropdown.vue'
import TagsDropdown from '../components/TagsDropdown.vue'
import AnimeCard from '../components/AnimeCard.vue'
import { Opened_Anime, Opening_Anime_Id } from '../stores/openedAnime'

const router = useRouter()

const Anime_List = ref<Anime_Card[]>([])
const Load_Error = ref('')
const Is_Loading = ref(true)
const Search_Keyword = ref('')

// 以后加分类，往这里加字符串即可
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

const Selected_Category = ref(Categories[0])
const All_Tags: AnimeTag[] = ['夯', '顶级', 'NPC', '拉']
const Selected_Tags = ref<AnimeTag[]>([...All_Tags])

const Filtered_Anime_List = computed(() => {
  const Keyword = Search_Keyword.value.trim().toLowerCase()

  return Anime_List.value.filter((anime) => {
    const Match_Category =
      Selected_Category.value === '全部番剧' ||
      anime.category === Selected_Category.value

    const Match_Keyword =
      Keyword === '' ||
      anime.title.toLowerCase().includes(Keyword) ||
      anime.category.toLowerCase().includes(Keyword)

    return (
      Match_Category &&
      Selected_Tags.value.includes(anime.tag) &&
      Match_Keyword
    )
  })
})

const Scroll_Area = ref<HTMLElement | null>(null)
let Saved_Scroll_Top = 0

function On_Scroll() {
  if (!Scroll_Area.value) return
  Saved_Scroll_Top = Scroll_Area.value.scrollTop
}

onActivated(() => {
  if (!Scroll_Area.value) return
  Scroll_Area.value.scrollTop = Saved_Scroll_Top
})

async function Load_Anime_List() {
  const root = localStorage.getItem('anime_root')

  if (!root) {
    Load_Error.value = '请先到设置页选择番剧目录并点击刷新'
    Is_Loading.value = false
    return
  }

  try {
    const Anime_Data = await invoke<Anime[]>('load_anime_list', { root })

    Anime_List.value = Anime_Data.map((anime) => {
      const Covers = anime.covers ?? []
      const Cover_Path =
        Covers.length > 0
          ? Covers[Math.floor(Math.random() * Covers.length)]
          : ''

      return {
        ...anime,
        Cover_URL: Cover_Path ? convertFileSrc(Cover_Path) : '',
      }
    })

    Load_Error.value = ''
  } catch (error) {
    Load_Error.value = '读取 anime.json 失败：' + String(error)
  } finally {
    Is_Loading.value = false
  }
}

onMounted(() => {
  Load_Anime_List()
})

async function On_Card_Open(animeId: number) {
  if (Opening_Anime_Id.value !== null) return

  const Anime = Anime_List.value.find((anime) => anime.id === animeId)
  if (!Anime) return

  Opened_Anime.value = Anime

  if (typeof document.startViewTransition !== 'function') {
    router.push('/anime/' + animeId)
    return
  }

  Opening_Anime_Id.value = animeId
  await nextTick()

  const Transition = document.startViewTransition(async () => {
    await router.push('/anime/' + animeId)
    await nextTick()
    await nextTick()
  })

  try {
    await Transition.finished
  } finally {
    Opening_Anime_Id.value = null
  }
}
</script>

<template>
  <section class="search-page">
    <header class="search-header">
      <div class="search-box">
        <input v-model="Search_Keyword" type="text" class="search-input" placeholder="搜索番剧标题或分类..." />
        <button v-if="Search_Keyword" type="button" class="clear-button" @click="Search_Keyword = ''">
          ×
        </button>
      </div>

      <div class="search-toolbar">
        <div class="filter-group">
          <AppDropdown v-model="Selected_Category" :options="Categories" />
          <TagsDropdown v-model="Selected_Tags" />
        </div>

        <span v-if="!Is_Loading && !Load_Error" class="result-count">
          找到 {{ Filtered_Anime_List.length }} 部
        </span>
      </div>
    </header>

    <div ref="Scroll_Area" class="scroll-area" @scroll="On_Scroll">
      <p v-if="Load_Error" class="load-error">{{ Load_Error }}</p>
      <p v-else-if="Is_Loading" class="empty-text">加载中...</p>
      <p v-else-if="Filtered_Anime_List.length === 0" class="empty-text">
        没有找到匹配的番剧
      </p>

      <div v-else class="anime-grid">
        <AnimeCard v-for="anime in Filtered_Anime_List" :key="anime.id" :anime="anime"
          :opening="Opening_Anime_Id === anime.id" compact @open="On_Card_Open" />
      </div>
    </div>
  </section>
</template>

<style scoped>
/* 搜索页整体布局 */
.search-page {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  color: #d8dcd3;
  background: #10140f;
}

/* 顶部搜索栏和筛选区 */
.search-header {
  flex-shrink: 0;
  padding: 20px 24px 12px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  position: relative;
  z-index: 10;
  background: #10140f;
}

/* 搜索输入框外框 */
.search-box {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 48px;
  padding: 0 14px;
  box-sizing: border-box;
  border: 1px solid #243128;
  border-radius: 14px;
  background: #1d211b;
}

/* 输入框获得焦点时高亮外框 */
.search-box:focus-within {
  border-color: #4f6b50;
}

/* 搜索输入框本体 */
.search-input {
  flex: 1;
  min-width: 0;
  height: 100%;
  border: none;
  outline: none;
  background: transparent;
  color: #d8dcd3;
  font-size: 18px;
}

/* 输入框提示文字 */
.search-input::placeholder {
  color: #7f8c80;
}

/* 清空关键词按钮 */
.clear-button {
  padding: 4px 8px;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: #aab4a7;
  font-size: 22px;
  line-height: 1;
  cursor: pointer;
}

/* 清空按钮悬停效果 */
.clear-button:hover {
  background: #283027;
  color: #ffffff;
}

/* 筛选行：左侧下拉，右侧结果数 */
.search-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

/* 分类和 Tags 下拉并排 */
.filter-group {
  display: flex;
  align-items: center;
  gap: 12px;
}

/* 搜索结果数量 */
.result-count {
  color: #8f9c90;
  font-size: 14px;
  white-space: nowrap;
}

/* 搜索结果滚动区域 */
.scroll-area {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
  padding: 0 24px 24px;
  box-sizing: border-box;
}

/* 搜索结果网格 */
.anime-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(128px, 1fr));
  gap: 12.8px;
}

/* 没有错误、没有结果时的提示 */
.empty-text {
  margin: 24px 0;
}

/* 读取错误提示 */
.load-error {
  margin: 24px 0;
  color: #d8a0a0;
}
/* 搜索页卡片：整体尺寸缩小为原来的 80% */
.anime-card.compact {
  max-width: 192px;
  border-radius: 9.6px;
}

/* 缩小后的封面内边距和占位文字 */
.anime-card.compact .cover {
  padding: 9.6px;
  font-size: 14.4px;
}

/* 有图片时封面不需要内边距 */
.anime-card.compact .cover.has-image {
  padding: 0;
}

/* 缩小后的标题区域间距 */
.anime-card.compact .card-body {
  padding: 8px 9.6px 9.6px;
}

/* 缩小后的标题字号 */
.anime-card.compact .anime-title {
  margin: 0 0 4.8px;
  font-size: 12.8px;
}

/* 缩小后的卡片在转场时保持自己的圆角 */
.anime-card.compact.opening .cover {
  border-radius: 9.6px;
}
</style>
