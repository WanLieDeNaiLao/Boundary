export type AnimeTag = '夯' | '顶级' | 'NPC' | '拉'

export interface Anime {
  id: number
  title: string
  tag: AnimeTag
  category: string
  address: string
  episodeCount: number
  hasSpecial: boolean
  covers: string[]
}

export interface Anime_Card extends Anime {
  Cover_URL: string
}
