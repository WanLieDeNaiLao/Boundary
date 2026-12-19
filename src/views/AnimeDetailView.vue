<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { invoke } from '@tauri-apps/api/core'
import type { Anime } from '../types/anime'

const route = useRoute()
const router = useRouter()

const Current_Anime = ref<Anime | null>(null)
const Load_Error = ref('')
const Is_Loading = ref(true)
const Selected_Episode = ref<number | null>(null)
const Play_Error = ref('')

async function Load_Anime() {
  Play_Error.value = ''
  Selected_Episode.value = null
  const root = localStorage.getItem('anime_root')

  if (!root) {
    Load_Error.value = '请先在设置页选择番剧目录'
    Is_Loading.value = false
    return
  }

  try {
    const list = await invoke<Anime[]>('load_anime_list', { root })
    Current_Anime.value =
      list.find((anime) => anime.id === Number(route.params.id)) ?? null
  } catch (error) {
    Load_Error.value = '读取番剧详情失败：' + String(error)
  } finally {
    Is_Loading.value = false
  }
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
</script>

<template>
  <section class="detail-page">
    <button class="back-button" @click="router.back()">← 返回</button>

    <p v-if="Is_Loading" class="state-text">加载中...</p>
    <p v-else-if="Load_Error" class="state-text">{{ Load_Error }}</p>
    <p v-else-if="!Current_Anime" class="state-text">没有找到这部番剧</p>

    <template v-else>
      <div class="detail-content">
        <!-- 封面先用渐变色块占位 -->
        <div class="cover">{{ Current_Anime.title }}</div>

        <div class="info">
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
    </template>
  </section>
</template>

<style scoped>
.detail-page {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 24px;
  box-sizing: border-box;
  background: #10140f;
  color: #d8dcd3;
}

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

.back-button:hover {
  background: #283027;
}

.state-text {
  margin: 24px 0;
}

.detail-content {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 24px;
}

.cover {
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 220px;
  aspect-ratio: 3 / 4;
  padding: 16px;
  box-sizing: border-box;
  border-radius: 14px;
  background: linear-gradient(135deg, #2c592d, #1d3a25);
  color: #e7eee0;
  font-size: 22px;
  font-weight: 700;
  text-align: center;
}

.info {
  flex: 1;
  min-width: 240px;
}

.title {
  margin: 0 0 16px;
  font-size: 32px;
  line-height: 1.3;
}

.meta-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
  margin-bottom: 16px;
}

.tag {
  padding: 4px 12px;
  border-radius: 999px;
  background: #3b4b38;
  color: #ffffff;
  font-size: 15px;
}

.category {
  padding: 4px 12px;
  border-radius: 999px;
  background: #1d211b;
  color: #d8dcd3;
  font-size: 15px;
}

.address {
  margin: 0;
  color: #8f9c90;
  font-size: 13px;
  line-height: 1.6;
  word-break: break-all;
}

.episode-section {
  margin-top: 32px;
  padding: 20px;
  border: 1px solid #243128;
  border-radius: 14px;
  background: #151d16;
}

.episode-section h2 {
  margin: 0 0 14px;
  font-size: 20px;
}

.episode-list {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}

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

.episode-button:hover {
  background: #283a2b;
}

.episode-button.active {
  background: #3b4b38;
  border-color: #5b7e56;
  color: #ffffff;
}

.episode-status {
  margin: 14px 0 0;
  color: #9da899;
  font-size: 14px;
}

.play-error {
  margin: 12px 0 0;
  color: #d8a0a0;
  font-size: 14px;
}
</style>
