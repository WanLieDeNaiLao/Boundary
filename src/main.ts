import { createApp } from "vue";
import App from "./App.vue";
import router from "./router/index"; // 导入路由实例
import "./styles/global.css"; // 导入全局样式

//.use(router) 把路由功能装进 Vue 应用
createApp(App).use(router).mount("#app");
