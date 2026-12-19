export type AnimeTag = '夯' | '顶级' | 'NPC' | '拉'

export interface Anime {
  id: number
  title: string
  tag: AnimeTag
  category: string
  address: string
  episodeCount: number
  hasSpecial: boolean
}
