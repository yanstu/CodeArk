import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'

const routes: RouteRecordRaw[] = [
  {
    path: '/',
    name: 'Home',
    component: () => import('@/views/Home.vue'),
    redirect: '/records/all',
    children: [
      {
        path: '/records/:type',
        name: 'Records',
        component: () => import('@/views/records/RecordList.vue'),
      },
      {
        path: '/record/:id',
        name: 'RecordDetail',
        component: () => import('@/views/records/RecordDetail.vue'),
      },
      {
        path: '/settings',
        name: 'Settings',
        component: () => import('@/views/Settings.vue'),
      },
    ],
  },
]

const router = createRouter({
  history: createWebHistory(),
  routes,
})

export default router
