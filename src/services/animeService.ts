import type { Anime } from '../types/anime'

const mockRecommended: Anime[] = [
  { id: 1, title: '葬送的芙莉莲', description: '魔王讨伐后，精灵魔法使的旅程', category: '热门番组' },
  { id: 2, title: '药屋少女的呢喃', description: '后宫中的药学少女', category: '热门番组' },
  { id: 3, title: '迷宫饭', description: '在迷宫里做饭吃', category: '热门番组' },
  { id: 4, title: '间谍过家家', description: '临时组成的特殊家庭', category: '热门番组' },
  { id: 5, title: '孤独摇滚', description: '社恐少女的乐队生活', category: '热门番组' },
  { id: 6, title: '进击的巨人', description: '高墙内的人类与巨人', category: '热门番组' },
]

for (let i = 7; i <= 50; i++) {
  mockRecommended.push({
    id: i,
    title: '测试番剧 ' + i,
    description: '第 ' + i + ' 部假数据，用于测试滚动和布局',
    category: '热门番组',
  })
}

export function getRecommendedAnime(): Anime[] {
  return mockRecommended
}
