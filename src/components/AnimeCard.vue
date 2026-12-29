<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import type { Anime_Card } from '../types/anime'

const Props = defineProps<{
  anime: Anime_Card
  opening?: boolean
  compact?: boolean
}>()

const Emit = defineEmits<{
  open: [animeId: number]
}>()

const Is_Selected = ref(false)
const Has_Cover_Error = ref(false)
const Long_Press_Delay = 200

let Long_Press_Timer: number | undefined
let Is_Long_Press = false

function On_Pointer_Down() {
  Is_Long_Press = false
  window.clearTimeout(Long_Press_Timer)

  Long_Press_Timer = window.setTimeout(() => {
    Is_Long_Press = true
    Is_Selected.value = true
  }, Long_Press_Delay)
}

function Cancel_Long_Press() {
  window.clearTimeout(Long_Press_Timer)
  Is_Selected.value = false
}

function On_Click() {
  if (Is_Long_Press) {
    Is_Long_Press = false
    return
  }

  Emit('open', Props.anime.id)
}

function On_Cover_Error() {
  Has_Cover_Error.value = true
}

onBeforeUnmount(() => {
  window.clearTimeout(Long_Press_Timer)
})
</script>

<template>
  <article class="anime-card" :class="{ selected: Is_Selected, opening: Props.opening, compact: Props.compact }" @pointerdown="On_Pointer_Down"
    @pointerup="Cancel_Long_Press" @pointerleave="Cancel_Long_Press" @pointercancel="Cancel_Long_Press"
    @click="On_Click" @contextmenu.prevent @dragstart.prevent>
    <div class="cover" :class="{ 'has-image': anime.Cover_URL && !Has_Cover_Error }">
      <img v-if="anime.Cover_URL && !Has_Cover_Error" :src="anime.Cover_URL" :alt="anime.title" class="cover-image"
        @error="On_Cover_Error" />
      <span v-else>{{ anime.title }}</span>
    </div>

    <div class="card-body">
      <h2 class="anime-title">{{ anime.title }}</h2>
    </div>
  </article>
</template>

<style scoped>
/* 番剧卡片 */
.anime-card {
  display: block;
  position: relative;
  overflow: hidden;
  max-width: 240px;
  border: 1px solid #243128;
  border-radius: 12px;
  background: #10140f;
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

/* 选中状态 */
.anime-card.selected::after {
  opacity: 1;
}

/* 鼠标悬停卡片放大 */
.cover {
  display: flex;
  align-items: center;
  justify-content: center;
  aspect-ratio: 268 / 394;
  padding: 12px;
  box-sizing: border-box;
  overflow: hidden;
  background: linear-gradient(135deg, #2c592d, #1d3a25);
  color: #e7eee0;
  font-size: 18px;
  font-weight: bold;
  text-align: center;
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

/* 卡片内容区域 */
.card-body {
  padding: 10px 12px 12px;
}

/* 番剧标题 */
.anime-title {
  margin: 0 0 6px;
  font-size: 16px;
}

/* 参与转场的封面 */
.anime-card.opening .cover {
  view-transition-name: anime-cover;
  border-radius: 12px;
  overflow: hidden;
}

/* 搜索页卡片：整体尺寸缩小为原来的 60% */
.anime-card.compact {
  max-width: 144px;
  border-radius: 7.2px;
}

/* 缩小后的封面内边距和占位文字 */
.anime-card.compact .cover {
  padding: 7.2px;
  font-size: 10.8px;
}

/* 有图片时封面不需要内边距 */
.anime-card.compact .cover.has-image {
  padding: 0;
}

/* 缩小后的标题区域间距 */
.anime-card.compact .card-body {
  padding: 6px 7.2px 7.2px;
}

/* 缩小后的标题字号 */
.anime-card.compact .anime-title {
  margin: 0 0 3.6px;
  font-size: 9.6px;
}

/* 缩小后的卡片在转场时保持自己的圆角 */
.anime-card.compact.opening .cover {
  border-radius: 7.2px;
}
</style>
