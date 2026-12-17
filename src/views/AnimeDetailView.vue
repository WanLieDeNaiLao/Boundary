<script setup lang="ts">
import { useRoute } from 'vue-router'

const route = useRoute()
</script>

<template>
  <div class="detail-page">番剧详情：{{ route.params.id }}</div>
</template>

<style scoped>
.detail-page {
  padding: 24px;
  color: #d8dcd3;
}
</style>
