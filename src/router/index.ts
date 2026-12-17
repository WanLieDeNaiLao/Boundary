import { createRouter, createWebHashHistory } from 'vue-router'  // 创建路由实例
import RecommendView from '../views/RecommendView.vue'
import ScheduleView from '../views/ScheduleView.vue'
import FavoritesView from '../views/FavoritesView.vue'
import SettingsView from '../views/SettingsView.vue'
import SearchView from '../views/SearchView.vue'
import HistoryView from '../views/HistoryView.vue'
import AnimeDetailView from '../views/AnimeDetailView.vue'

const router = createRouter({
    history: createWebHashHistory(),
    routes: [  // 路由表
        { path: '/', redirect: '/recommend' },
        { path: '/recommend', name: 'recommend', component: RecommendView },
        { path: '/schedule', name: 'schedule', component: ScheduleView },
        { path: '/favorites', name: 'favorites', component: FavoritesView },
        { path: '/settings', name: 'settings', component: SettingsView },
        { path: '/search', name: 'search', component: SearchView },
        { path: '/history', name: 'history', component: HistoryView },
        { path: '/anime/:id', name: 'anime-detail', component: AnimeDetailView },
    ],
})

export default router  // 导出给 main.js 用 app.use(router) 挂载
