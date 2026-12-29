<script setup lang="ts">
import { useRoute, useRouter } from 'vue-router'
import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import type { Anime } from '../types/anime'
import { Opened_Anime, Opening_Anime_Id } from '../stores/openedAnime'
import { computed, nextTick, onMounted, ref } from 'vue'

const route = useRoute()
const router = useRouter()

const Current_Anime = ref<Anime | null>(null)
const Load_Error = ref('')
const Is_Loading = ref(true)
const Selected_Episode = ref<number | null>(null)
const Play_Error = ref('')

const Cover_URL = ref('')
const Has_Cover_Error = ref(false)

const Enlarged_URL = ref('')

const Zoom_Scale = ref(1)
const Zoom_Min = 0.5
const Zoom_Max = 5
const Zoom_Step = 0.1

// 当前放大的剧照在原列表里的下标
const Lightbox_Index = ref<number | null>(null)

// 转场开始时给哪张剧照加 view-transition-name（同一时间只能有一个）
const Gallery_Source_Index = ref<number | null>(null)

const Lightbox_Image = ref<HTMLImageElement | null>(null)

const Gallery_URLs = computed(() => {
  if (!Current_Anime.value) return []

  return Current_Anime.value.covers.map((path) => convertFileSrc(path))
})

async function Load_Anime() {
  Play_Error.value = ''
  Selected_Episode.value = null
  const root = localStorage.getItem('anime_root')

  const Cached_Anime = Opened_Anime.value

  if (Cached_Anime && Cached_Anime.id === Number(route.params.id)) {
    Opened_Anime.value = null
    Current_Anime.value = Cached_Anime
    Cover_URL.value = Cached_Anime.Cover_URL
    Load_Error.value = ''
    Is_Loading.value = false
    return
  }

  if (!root) {
    Load_Error.value = '请先在设置页选择番剧目录'
    Is_Loading.value = false
    return
  }

  try {
    const list = await invoke<Anime[]>('load_anime_list', { root })
    const Found_Anime =
      list.find((anime) => anime.id === Number(route.params.id)) ?? null

    Current_Anime.value = Found_Anime

    if (Found_Anime && Found_Anime.covers.length > 0) {
      const Cover_Path =
        Found_Anime.covers[Math.floor(Math.random() * Found_Anime.covers.length)]
      Cover_URL.value = convertFileSrc(Cover_Path)
    }
  } catch (error) {
    Load_Error.value = '读取番剧详情失败：' + String(error)
  } finally {
    Is_Loading.value = false
  }
}

function On_Cover_Error() {
  Has_Cover_Error.value = true
}

async function Play_Episode(episode: number) {
  if (!Current_Anime.value) return

  Selected_Episode.value = episode
  Play_Error.value = ''

  try {
    await invoke('open_episode', {
      address: Current_Anime.value.address,
      episode: episode,
    })
  } catch (error) {
    Play_Error.value = '打开失败：' + String(error)
  }
}

onMounted(() => {
  Load_Anime()
})

async function Open_Lightbox(url: string, index: number) {
  // 不支持 View Transitions 就直接打开
  if (typeof document.startViewTransition !== 'function') {
    Enlarged_URL.value = url
    Lightbox_Index.value = index
    Zoom_Scale.value = 1
    return
  }

  // 旧页面：只给被双击的剧照加转场名字
  Gallery_Source_Index.value = index
  await nextTick()

  const Transition = document.startViewTransition(async () => {
    Enlarged_URL.value = url
    Lightbox_Index.value = index
    Gallery_Source_Index.value = null
    Zoom_Scale.value = 1
    await Wait_For_Lightbox_Image()
  })

  try {
    await Transition.finished
  } finally {
    Gallery_Source_Index.value = null
  }
}

async function Close_Lightbox() {
  if (!Enlarged_URL.value) return

  // 不支持 View Transitions 就直接关闭
  if (typeof document.startViewTransition !== 'function') {
    Enlarged_URL.value = ''
    Lightbox_Index.value = null
    Zoom_Scale.value = 1
    return
  }

  const Return_Index = Lightbox_Index.value

  const Transition = document.startViewTransition(async () => {
    // 新页面：关掉放大层，把转场名字还给原来的缩略图
    Enlarged_URL.value = ''
    Lightbox_Index.value = null
    Zoom_Scale.value = 1
    Gallery_Source_Index.value = Return_Index
    await nextTick()
  })

  try {
    await Transition.finished
  } finally {
    Gallery_Source_Index.value = null
  }
}

function On_Lightbox_Wheel(event: WheelEvent) {
  if (!event.ctrlKey) return

  const Step = event.deltaY < 0 ? Zoom_Step : -Zoom_Step
  Zoom_Scale.value = Math.min(
    Zoom_Max,
    Math.max(Zoom_Min, Zoom_Scale.value + Step)
  )
}

async function Go_Back() {
  if (!Current_Anime.value || typeof document.startViewTransition !== 'function') {
    router.back()
    return
  }

  const Detail_Path = '/anime/' + Current_Anime.value.id
  
  // 让推荐页里对应的卡片使用同一个 view-transition-name
  Opening_Anime_Id.value = Current_Anime.value.id
  await nextTick()

  const Transition = document.startViewTransition(async () => {
    router.back()

    // router.back() 返回 void，要等路由真正切回推荐页
    for (let i = 0; i < 30; i++) {
      await new Promise((resolve) => setTimeout(resolve, 10))
      if (router.currentRoute.value.path !== Detail_Path) break
    }

    await nextTick()
    await nextTick()
  })

  try {
    await Transition.finished
  } finally {
    Opening_Anime_Id.value = null
  }
}

async function Wait_For_Lightbox_Image() {
  await nextTick()

  const Image = Lightbox_Image.value
  if (!Image) return

  // 确保图片已加载
  if (!Image.complete) {
    await new Promise<void>((resolve) => {
      Image.addEventListener('load', () => resolve(), { once: true })
      Image.addEventListener('error', () => resolve(), { once: true })
    })
  }

  // 确保图片像素已解码，避免快照是空图
  await Image.decode().catch(() => { })
}
</script>

<template>
  <div v-if="Enlarged_URL" class="lightbox" @click="Close_Lightbox" @wheel.prevent="On_Lightbox_Wheel">
    <img ref="Lightbox_Image" :src="Enlarged_URL" class="lightbox-image" alt="放大的剧照"
      :style="{ transform: 'scale(' + Zoom_Scale + ')' }" @click.stop />

    <span class="lightbox-zoom">{{ Math.round(Zoom_Scale * 100) }}%</span>
  </div>
  <section class="detail-page">
    <button class="back-button" @click="Go_Back">← 返回</button>

    <p v-if="Is_Loading" class="state-text">加载中...</p>
    <p v-else-if="Load_Error" class="state-text">{{ Load_Error }}</p>
    <p v-else-if="!Current_Anime" class="state-text">没有找到这部番剧</p>

    <template v-else>
      <div class="detail-content">
        <!-- 封面先用渐变色块占位 -->
        <div class="cover" :class="{
          'has-image': Cover_URL && !Has_Cover_Error,
          'page-transition-cover': Opening_Anime_Id !== null
        }">
          <img v-if="Cover_URL && !Has_Cover_Error" :src="Cover_URL" :alt="Current_Anime.title" class="cover-image"
            @error="On_Cover_Error" />
          <span v-else>{{ Current_Anime.title }}</span>
        </div>

        <div class="info selectable">
          <h1 class="title">{{ Current_Anime.title }}</h1>

          <div class="meta-row">
            <span class="tag">{{ Current_Anime.tag }}</span>
            <span class="category">{{ Current_Anime.category }}</span>
          </div>

          <p class="address">{{ Current_Anime.address }}</p>
        </div>
      </div>

      <!-- 剧集区域先占位 -->
      <div class="episode-section">
        <h2>剧集</h2>

        <div class="episode-list">
          <button v-for="n in Current_Anime.episodeCount" :key="n" class="episode-button"
            :class="{ active: Selected_Episode === n }" @click="Play_Episode(n)">
            第{{ n }}话
          </button>

          <button v-if="Current_Anime.hasSpecial" class="episode-button" :class="{ active: Selected_Episode === 0 }"
            @click="Play_Episode(0)">
            特典
          </button>
        </div>

        <p v-if="Selected_Episode !== null" class="episode-status">
          当前选择：{{ Selected_Episode === 0 ? '特典' : '第' + Selected_Episode + '话' }}
        </p>
        <p v-if="Play_Error" class="play-error">{{ Play_Error }}</p>
      </div>

      <div v-if="Gallery_URLs.length > 0" class="gallery-section">
        <h2>剧照</h2>

        <div class="gallery-grid">
          <img v-for="(url, index) in Gallery_URLs" :key="url" :src="url"
            :alt="Current_Anime.title + ' 剧照 ' + (index + 1)" class="gallery-image"
            :class="{ 'gallery-transition-source': Gallery_Source_Index === index }" loading="lazy"
            @dblclick="Open_Lightbox(url, index)" />
        </div>
      </div>
    </template>
  </section>
</template>

<style scoped>
/* 番剧详情页面 */
.detail-page {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 24px;
  box-sizing: border-box;
  background: #10140f;
  color: #d8dcd3;
}

/* 返回按钮 */
.back-button {
  margin-bottom: 24px;
  padding: 8px 14px;
  border: none;
  border-radius: 10px;
  background: #1d211b;
  color: #d8dcd3;
  font-family: inherit;
  font-size: 15px;
  cursor: pointer;
}

/* 鼠标悬停高亮 */
.back-button:hover {
  background: #283027;
}

/* 状态文本 */
.state-text {
  margin: 24px 0;
}

/* 番剧详情内容区域 */
.detail-content {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 24px;
}

/* 番剧封面区域 */
.cover {
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 220px;
  aspect-ratio: 268 / 394;
  padding: 16px;
  box-sizing: border-box;
  border-radius: 14px;
  background: linear-gradient(135deg, #2c592d, #1d3a25);
  color: #e7eee0;
  font-size: 22px;
  font-weight: 700;
  text-align: center;
  overflow: hidden;
}

/* 番剧封面图片 */
.cover.has-image {
  padding: 0;
}

/* 番剧封面图片样式 */
.cover-image {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center;
}

/* 番剧信息区域 */
.info {
  flex: 1;
  min-width: 240px;
}

/* 番剧标题 */
.title {
  margin: 0 0 16px;
  font-size: 32px;
  line-height: 1.3;
}

/* 番剧元信息行 */
.meta-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
  margin-bottom: 16px;
}

/* 标签样式 */
.tag {
  padding: 4px 12px;
  border-radius: 999px;
  background: #3b4b38;
  color: #ffffff;
  font-size: 15px;
}

/* 分类样式 */
.category {
  padding: 4px 12px;
  border-radius: 999px;
  background: #1d211b;
  color: #d8dcd3;
  font-size: 15px;
}

/* 番剧地址 */
.address {
  margin: 0;
  color: #8f9c90;
  font-size: 13px;
  line-height: 1.6;
  word-break: break-all;
}

/* 剧集区域 */
.episode-section {
  margin-top: 32px;
  padding: 20px;
  border: 1px solid #243128;
  border-radius: 14px;
  background: #151d16;
}

/* 剧集标题 */
.episode-section h2 {
  margin: 0 0 14px;
  font-size: 20px;
}

/* 剧集列表 */
.episode-list {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}

/* 剧集按钮样式 */
.episode-button {
  padding: 8px 14px;
  border: 1px solid #2f4534;
  border-radius: 8px;
  background: #1d2a20;
  color: #d8dcd3;
  font-family: inherit;
  font-size: 15px;
  cursor: pointer;
}

/* 鼠标悬停高亮 */
.episode-button:hover {
  background: #283a2b;
}

/* 选中状态 */
.episode-button.active {
  background: #3b4b38;
  border-color: #5b7e56;
  color: #ffffff;
}

/* 当前选择的剧集状态 */
.episode-status {
  margin: 14px 0 0;
  color: #9da899;
  font-size: 14px;
}

/* 播放错误提示 */
.play-error {
  margin: 12px 0 0;
  color: #d8a0a0;
  font-size: 14px;
}

/* 剧照区域 */
.gallery-section {
  margin-top: 24px;
  padding: 20px;
  border: 1px solid #243128;
  border-radius: 14px;
  background: #151d16;
}

/* 剧照标题 */
.gallery-section h2 {
  margin: 0 0 14px;
  font-size: 20px;
}

/* 剧照网格布局 */
.gallery-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
  gap: 12px;
}

/* 剧照图片样式 */
.gallery-image {
  display: block;
  width: 100%;
  aspect-ratio: 268 / 394;
  object-fit: cover;
  border-radius: 8px;
  background: #10140f;
  cursor: zoom-in;
}

/* 鼠标悬停放大 */
.lightbox {
  position: fixed;
  inset: 0;
  z-index: 1000;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
  box-sizing: border-box;
  background: rgba(0, 0, 0, 0.88);
  cursor: zoom-out;
  overflow: hidden;
}

/* 放大的剧照图片样式 */
.lightbox-image {
  display: block;
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
  border-radius: 8px;
  transform-origin: center center;
  transition: transform 0.08s ease-out;
}

/* 缩放百分比 */
.lightbox-zoom {
  position: absolute;
  top: 16px;
  right: 20px;
  color: #d8dcd3;
  font-size: 14px;
  pointer-events: none;
}

/* 被双击的那张剧照：转场起点使用统一的名字 */
.gallery-transition-source {
  view-transition-name: anime-gallery;
}

/* 放大后的剧照：转场终点使用同一个名字 */
.lightbox-image {
  view-transition-name: anime-gallery;
}

/* 只在页面进入/返回的转场中，让主封面参与共享元素动画 */
.page-transition-cover {
  view-transition-name: anime-cover;
}

</style>
